use gnosix_keyboard_input::{
    HyprlandKeyboardInputIo, KeyboardInputIo, KeyboardInputSettingsError,
    KeyboardInputSettingsExecutor, KeyboardNameValidator, KeyboardReconcileOutcome,
    XkbCliValidator,
};
use in_gnu_os_desktop_profiles::{
    DesktopProfileId, DesktopProfileSeed, DesktopProfileStore, KeyboardPreference,
    KeyboardProjectionOutcome, bar_writer::BarProfileWriter,
};
use in_gnu_os_output_identity::{FilesystemOutputIdentityStore, OutputIdentityStore};
use in_gnu_os_profile_service::KeyboardProjection;
use std::path::PathBuf;

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (profiles, identities, profile_id) = deployment_config(&args)?;
    let identity_store = FilesystemOutputIdentityStore::new(identities);
    let store = DesktopProfileStore::new(profiles, identity_store.clone());

    first_boot(&store, &identity_store, profile_id)?;

    let writer = BarProfileWriter::new(store, profile_id, *uuid::Uuid::new_v4().as_bytes());
    writer
        .read()
        .map_err(|e| format!("authority cannot start: {e}"))?;
    let mut signals = signal_hook::iterator::Signals::new([
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGINT,
    ])
    .map_err(|e| e.to_string())?;
    let (_connection, keyboard) = in_gnu_os_profile_service::serve(
        writer,
        HostKeyboard {
            io: HyprlandKeyboardInputIo::from_env(),
        },
    )
    .map_err(|e| e.to_string())?;
    // The Bar is served first; the keyboard is reconciled once, after, from
    // the durable preference as it is then (a Settings write may already
    // have landed).
    println!("{} trigger=start", keyboard.reconcile_durable());
    // Blocking signal iterator; no perpetual polling loop or compositor dependency.
    let _ = signals.forever().next();
    Ok(())
}

/// The session's compositor and `xkb` data, as the authority's keyboard
/// projection.
struct HostKeyboard {
    io: Result<HyprlandKeyboardInputIo, KeyboardInputSettingsError>,
}

impl KeyboardProjection for HostKeyboard {
    fn validate(&self, preference: &KeyboardPreference) -> Result<(), String> {
        XkbCliValidator
            .validate(
                preference.layout.as_str(),
                preference.variant.as_ref().map(|v| v.as_str()),
                &preference.options,
            )
            .map_err(|e| e.to_string())
    }
    fn reconcile(&self, preference: Option<&KeyboardPreference>) -> KeyboardProjectionOutcome {
        reconcile_keyboard(
            preference,
            self.io.as_ref().map(|io| io as &dyn KeyboardInputIo),
            &XkbCliValidator,
        )
    }
}

/// GNOSIX-INPUT-02: this authority owns the durable keyboard layout and is
/// its one mutation path to the compositor. Every start, and every Settings
/// write, reconciles once and leaves exactly one `IN_GNU_OS_KEYBOARD` line in
/// the journal, whatever the outcome.
///
/// - **No preference:** nothing is written; the compositor keeps its own
///   configuration.
/// - **Compositor already holds the layout:** nothing is written.
/// - **It differs:** the layout is applied and read back.
/// - **Failure** (invalid layout, no compositor, unobservable value): nothing
///   is written and nothing falls back to a default. The authority keeps
///   serving profiles; a keyboard failure is not a profile failure.
fn reconcile_keyboard(
    preference: Option<&KeyboardPreference>,
    io: Result<&dyn KeyboardInputIo, &KeyboardInputSettingsError>,
    validator: &dyn KeyboardNameValidator,
) -> KeyboardProjectionOutcome {
    let Some(preference) = preference else {
        return KeyboardProjectionOutcome::NoPreference;
    };
    let io = match io {
        Ok(io) => io,
        Err(reason) => {
            return KeyboardProjectionOutcome::Refused {
                reason: reason.to_string(),
            };
        }
    };
    match KeyboardInputSettingsExecutor::new(io, validator).reconcile(preference) {
        Ok(KeyboardReconcileOutcome::Unchanged(s)) => KeyboardProjectionOutcome::Unchanged {
            layout: s.kb_layout,
            variant: s.kb_variant,
            options: s.kb_options,
        },
        Ok(KeyboardReconcileOutcome::Applied(receipt)) => {
            let prior = |option| {
                receipt
                    .snapshot
                    .prior(option)
                    .cloned()
                    .flatten()
                    .unwrap_or_default()
            };
            KeyboardProjectionOutcome::Applied {
                prior_layout: prior("input:kb_layout"),
                prior_variant: prior("input:kb_variant"),
                prior_options: prior("input:kb_options"),
                layout: receipt.applied.kb_layout,
                variant: receipt.applied.kb_variant,
                options: receipt.applied.kb_options,
            }
        }
        Err(reason) => KeyboardProjectionOutcome::Refused {
            reason: reason.to_string(),
        },
    }
}

/// The ratified default profile, compiled in from the one shipped file.
///
/// It used to be looked up at `/usr/share/gnosix/profiles/` and then relative
/// to the working directory. Nothing installs the first path, and the second
/// is only valid from the source tree. So the deployed authority silently
/// provisioned empty preferences instead of the seed (observed live
/// 2026-12-02: the first-booted profile reported `edge=Top`, not the seed's
/// `left`). Compiling the seed in leaves one source and no path to miss.
const SHIPPED_SEED: &str = include_str!("../../../share/gnosix/profiles/default-profile-seed.json");

fn shipped_seed() -> Result<DesktopProfileSeed, String> {
    DesktopProfileSeed::from_json_str(SHIPPED_SEED)
        .map_err(|e| format!("shipped default profile seed is invalid: {e}"))
}

/// Every start: whatever store is absent is initialized, in order; whatever
/// exists is left as it is; a damaged store stops the authority.
fn first_boot(
    store: &DesktopProfileStore,
    identity_store: &FilesystemOutputIdentityStore,
    profile_id: DesktopProfileId,
) -> Result<(), String> {
    // The profile store reads identities under lock, so an absent identity
    // registry is initialized (empty, audited) before the profile is.
    in_gnu_os_output_identity::authority::initialize_empty_registry(
        identity_store.clone(),
        "in-gnu-os-profiled first boot",
    )
    .map_err(|e| format!("identity registry bootstrap failed: {e}"))?;
    bootstrap_if_absent(store, identity_store, profile_id)
}

fn bootstrap_if_absent(
    store: &DesktopProfileStore,
    identity_store: &FilesystemOutputIdentityStore,
    profile_id: DesktopProfileId,
) -> Result<(), String> {
    match store
        .load()
        .map_err(|e| format!("cannot inspect profile store state: {e}"))?
    {
        in_gnu_os_desktop_profiles::ProfileLoadOutcome::Current { .. } => Ok(()),
        in_gnu_os_desktop_profiles::ProfileLoadOutcome::Absent => {
            let output_hubs: Vec<_> = match identity_store.load() {
                Ok(in_gnu_os_output_identity::LoadOutcome::Current(doc)) => {
                    doc.output_hubs.into_iter().collect()
                }
                _ => Vec::new(),
            };
            let mut seed = shipped_seed()?;
            seed.profile.id = profile_id;
            let plan = seed.into_provision_plan(output_hubs);
            in_gnu_os_desktop_profiles::provision_initial_profile(store, &plan)
                .map_err(|e| format!("initial profile bootstrap failed: {e}"))?;
            Ok(())
        }
        in_gnu_os_desktop_profiles::ProfileLoadOutcome::Recoverable { issue, .. }
        | in_gnu_os_desktop_profiles::ProfileLoadOutcome::Unrecoverable { issue } => Err(format!(
            "store requires recovery before bootstrap: {issue:?}"
        )),
    }
}
fn deployment_config(args: &[String]) -> Result<(PathBuf, PathBuf, DesktopProfileId), String> {
    if args.len() != 6
        || args[0] != "--profile-directory"
        || args[2] != "--identity-directory"
        || args[4] != "--profile-id"
    {
        return Err("required deployment configuration: --profile-directory ABSOLUTE --identity-directory ABSOLUTE --profile-id HEX32".into());
    }
    let profiles = PathBuf::from(&args[1]);
    let identities = PathBuf::from(&args[3]);
    if !profiles.is_absolute() || !identities.is_absolute() || profiles == identities {
        return Err("distinct absolute authority store directories required".into());
    }
    let id = &args[5];
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid profile id".into());
    }
    let mut bytes = [0; 16];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&id[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?;
    }
    Ok((profiles, identities, DesktopProfileId::from_bytes(bytes)))
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("in.gnu.os profile authority: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args() -> Vec<String> {
        [
            "--profile-directory",
            "/isolated/profiles",
            "--identity-directory",
            "/isolated/identities",
            "--profile-id",
            "01010101010101010101010101010101",
        ]
        .map(str::to_owned)
        .to_vec()
    }
    #[test]
    fn deployment_has_no_implicit_paths_profile_or_bootstrap() {
        assert!(deployment_config(&[]).is_err());
        let config = deployment_config(&args()).unwrap();
        assert_eq!(config.2, DesktopProfileId::from_bytes([1; 16]));
        for (index, value) in [
            (1, "relative"),
            (3, "relative"),
            (5, "not_a_profile_id"),
            (0, "--command"),
            (3, "/isolated/profiles"),
        ] {
            let mut invalid = args();
            invalid[index] = value.into();
            assert!(deployment_config(&invalid).is_err());
        }
    }

    struct TestDir(PathBuf);
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn an_empty_machine_boots_to_a_served_and_writable_default_profile() {
        let root = std::env::temp_dir().join(format!(
            "gnosix-profiled-empty-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _guard = TestDir(root.clone());
        let identity_store = FilesystemOutputIdentityStore::new(root.join("identities"));
        std::fs::create_dir_all(root.join("identities")).unwrap();
        let store = DesktopProfileStore::new(root.join("profiles"), identity_store.clone());
        let profile_id = DesktopProfileId::from_bytes([7; 16]);

        first_boot(&store, &identity_store, profile_id).unwrap();
        // A second start changes nothing.
        let before = store.load().unwrap();
        first_boot(&store, &identity_store, profile_id).unwrap();
        assert_eq!(store.load().unwrap(), before);

        // No output is identified yet: the deployed profile is the default.
        let mut writer = BarProfileWriter::new(store, profile_id, [3; 16]);
        let snapshot = writer.read().expect("the default profile is served");
        assert_eq!(snapshot.profile_id, profile_id);
        assert_eq!(snapshot.identity_revision, 1);
        // The shipped seed is what was provisioned, wherever the binary runs
        // from: its Bar is on the left, where empty preferences mean Top.
        assert_eq!(
            snapshot.edge,
            Some(in_gnu_os_desktop_profiles::BarEdgePreference::Left)
        );
        let receipt = writer.apply(in_gnu_os_desktop_profiles::SetBarEdge {
            request_id: [4; 16],
            epoch: snapshot.epoch,
            profile_id,
            expected: snapshot.version,
            edge: in_gnu_os_desktop_profiles::BarEdgePreference::Right,
        });
        assert_eq!(
            receipt.code,
            in_gnu_os_desktop_profiles::BarWriteCode::Applied
        );
    }

    #[test]
    fn bootstrap_initializes_absent_store_with_identities_and_is_idempotent() {
        let unique = format!(
            "gnosix-profiled-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let root = std::env::temp_dir().join(unique);
        let _guard = TestDir(root.clone());
        let profiles_dir = root.join("profiles");
        let identities_dir = root.join("identities");
        std::fs::create_dir_all(&profiles_dir).unwrap();
        std::fs::create_dir_all(&identities_dir).unwrap();

        let hub = in_gnu_os_output_identity::DurableOutputHubId::from_bytes([5; 16]);
        let reg_doc = serde_json::json!({
            "schema_version": 1,
            "revision": 1,
            "next_record_id": 1,
            "output_hubs": [hub],
            "bindings": [],
            "audit": [
                {
                    "kind": "hub_created",
                    "revision": 1,
                    "output_hub_id": hub,
                    "authority_reference": "fixture-0"
                }
            ]
        });
        std::fs::write(
            identities_dir.join("output-identities-v1.json"),
            serde_json::to_vec_pretty(&reg_doc).unwrap(),
        )
        .unwrap();
        std::fs::write(
            identities_dir.join("output-identities-v1.initialized"),
            b"gnosix-output-identity-document-v1\n",
        )
        .unwrap();
        std::fs::write(
            identities_dir.join("output-identities-v1.issued"),
            serde_json::to_vec_pretty(&[hub]).unwrap(),
        )
        .unwrap();

        let identity_store = FilesystemOutputIdentityStore::new(&identities_dir);
        let store = DesktopProfileStore::new(&profiles_dir, identity_store.clone());
        let profile_id = DesktopProfileId::from_bytes([42; 16]);

        assert!(matches!(
            store.load().unwrap(),
            in_gnu_os_desktop_profiles::ProfileLoadOutcome::Absent
        ));

        bootstrap_if_absent(&store, &identity_store, profile_id).unwrap();

        let outcome = store.load().unwrap();
        let in_gnu_os_desktop_profiles::ProfileLoadOutcome::Current { document, version } = outcome
        else {
            panic!("expected current profile after bootstrap, got {outcome:?}");
        };
        assert_eq!(document.revision, 1);
        assert_eq!(document.profiles.len(), 1);
        assert_eq!(document.profiles[0].id, profile_id);
        assert_eq!(document.profiles[0].name, "Personal");
        assert_eq!(document.output_profile_selections.len(), 1);
        assert_eq!(document.output_profile_selections[0].output_hub_id, hub);
        assert_eq!(document.output_profile_selections[0].profile_id, profile_id);

        // BarProfileWriter can now read the initialized snapshot
        let writer = BarProfileWriter::new(
            DesktopProfileStore::new(&profiles_dir, identity_store.clone()),
            profile_id,
            *uuid::Uuid::new_v4().as_bytes(),
        );
        assert!(writer.read().is_ok());

        // Idempotency: second run does not error or modify
        bootstrap_if_absent(&store, &identity_store, profile_id).unwrap();
        let second_outcome = store.load().unwrap();
        let in_gnu_os_desktop_profiles::ProfileLoadOutcome::Current {
            document: doc2,
            version: ver2,
        } = second_outcome
        else {
            panic!("expected current profile on second call");
        };
        assert_eq!(doc2, document);
        assert_eq!(ver2, version);
    }

    /// A compositor double: records every write, observes what it holds.
    struct Compositor {
        live: std::cell::RefCell<[(&'static str, String); 3]>,
        writes: std::cell::Cell<usize>,
    }
    impl Compositor {
        fn holding(layout: &str, variant: &str, options: &str) -> Self {
            Self {
                live: std::cell::RefCell::new([
                    ("input:kb_layout", layout.into()),
                    ("input:kb_variant", variant.into()),
                    ("input:kb_options", options.into()),
                ]),
                writes: std::cell::Cell::new(0),
            }
        }
    }
    impl KeyboardInputIo for Compositor {
        fn get_live_option(&self, option: &str) -> Option<String> {
            let live = self.live.borrow();
            live.iter()
                .find(|(o, _)| *o == option)
                .map(|(_, v)| v.clone())
        }
        fn apply_live(
            &self,
            fields: &[(&'static str, String)],
        ) -> Result<(), gnosix_keyboard_input::KeyboardInputSettingsError> {
            self.writes.set(self.writes.get() + 1);
            let mut live = self.live.borrow_mut();
            for (field, value) in fields {
                let option = format!("input:{field}");
                if let Some(slot) = live.iter_mut().find(|(o, _)| *o == option) {
                    slot.1 = value.clone();
                }
            }
            Ok(())
        }
    }
    struct Compiles(bool);
    impl KeyboardNameValidator for Compiles {
        fn validate(
            &self,
            layout: &str,
            _variant: Option<&str>,
            _options: &[String],
        ) -> Result<(), gnosix_keyboard_input::KeyboardInputSettingsError> {
            if self.0 {
                Ok(())
            } else {
                Err(
                    gnosix_keyboard_input::KeyboardInputSettingsError::NameNotValidated(format!(
                        "{layout} does not compile"
                    )),
                )
            }
        }
    }
    fn ca_fr() -> KeyboardPreference {
        KeyboardPreference::parse("ca", Some("fr"), Vec::<String>::new()).unwrap()
    }

    #[test]
    fn a_login_with_the_persisted_layout_already_live_writes_nothing() {
        // Non-regression of 2026-12-02: a session start must not rewrite a
        // valid layout.
        let compositor = Compositor::holding("ca", "fr", "");
        let line = reconcile_keyboard(Some(&ca_fr()), Ok(&compositor), &Compiles(true)).to_string();
        assert_eq!(
            line,
            "IN_GNU_OS_KEYBOARD outcome=unchanged layout=ca variant=fr options="
        );
        assert_eq!(compositor.writes.get(), 0);
    }

    #[test]
    fn a_compositor_reset_to_us_is_brought_back_to_the_durable_layout() {
        let compositor = Compositor::holding("us", "", "");
        let line = reconcile_keyboard(Some(&ca_fr()), Ok(&compositor), &Compiles(true)).to_string();
        assert_eq!(
            line,
            "IN_GNU_OS_KEYBOARD outcome=applied layout=ca variant=fr options= prior_layout=us prior_variant= prior_options="
        );
        assert_eq!(compositor.writes.get(), 1);
    }

    #[test]
    fn an_invalid_durable_layout_is_refused_with_no_fallback_write() {
        let compositor = Compositor::holding("us", "", "");
        let line =
            reconcile_keyboard(Some(&ca_fr()), Ok(&compositor), &Compiles(false)).to_string();
        assert!(
            line.starts_with("IN_GNU_OS_KEYBOARD outcome=refused"),
            "{line}"
        );
        assert_eq!(compositor.writes.get(), 0);
        assert_eq!(
            compositor.get_live_option("input:kb_layout").as_deref(),
            Some("us")
        );
    }

    #[test]
    fn no_preference_and_no_compositor_write_nothing_and_say_so() {
        let compositor = Compositor::holding("us", "", "");
        let none = reconcile_keyboard(None, Ok(&compositor), &Compiles(true)).to_string();
        assert_eq!(none, "IN_GNU_OS_KEYBOARD outcome=no_preference");
        let missing = gnosix_keyboard_input::KeyboardInputSettingsError::Transport(
            "no HYPRLAND_INSTANCE_SIGNATURE".into(),
        );
        let absent = reconcile_keyboard(Some(&ca_fr()), Err(&missing), &Compiles(true)).to_string();
        assert!(
            absent.starts_with("IN_GNU_OS_KEYBOARD outcome=refused"),
            "{absent}"
        );
        assert_eq!(compositor.writes.get(), 0);
    }

    #[test]
    fn the_durable_keyboard_is_read_from_the_deployed_profile() {
        let root = std::env::temp_dir().join(format!(
            "gnosix-profiled-keyboard-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _guard = TestDir(root.clone());
        let identity_store = FilesystemOutputIdentityStore::new(root.join("identities"));
        std::fs::create_dir_all(root.join("identities")).unwrap();
        let store = DesktopProfileStore::new(root.join("profiles"), identity_store.clone());
        let profile_id = DesktopProfileId::from_bytes([7; 16]);
        // The shipped seed carries no keyboard override.
        first_boot(&store, &identity_store, profile_id).unwrap();
        let writer = BarProfileWriter::new(store, profile_id, [3; 16]);
        assert_eq!(writer.read_keyboard().unwrap().keyboard, None);
    }
}
