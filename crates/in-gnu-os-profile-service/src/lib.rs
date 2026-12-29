//! R12-only service. Transport authentication precedes every store access.
use in_gnu_os_caller_auth::DbusCallerAuthenticator;
use in_gnu_os_desktop_profiles::{bar_writer::BarProfileWriter, *};
use std::sync::{Arc, Mutex};
use zbus::{
    blocking::{Connection, connection::Builder},
    fdo, interface,
    message::Header,
};

pub use in_gnu_os_desktop_profiles::{
    BAR_PROFILE_BUS_NAME as BUS_NAME, BAR_PROFILE_OBJECT_PATH as OBJECT_PATH,
};

fn exact<const N: usize>(v: Vec<u8>) -> fdo::Result<[u8; N]> {
    v.try_into()
        .map_err(|_| fdo::Error::InvalidArgs(format!("expected {N} bytes")))
}
fn decode_request(
    request_id: Vec<u8>,
    epoch: Vec<u8>,
    profile_id: Vec<u8>,
    revision: u64,
    digest: Vec<u8>,
    edge: &str,
) -> fdo::Result<SetBarEdge> {
    let edge = match edge {
        "top" => BarEdgePreference::Top,
        "right" => BarEdgePreference::Right,
        "bottom" => BarEdgePreference::Bottom,
        "left" => BarEdgePreference::Left,
        _ => return Err(fdo::Error::InvalidArgs("unsupported Bar edge".into())),
    };
    Ok(SetBarEdge {
        request_id: exact(request_id)?,
        epoch: exact(epoch)?,
        profile_id: DesktopProfileId::from_bytes(exact(profile_id)?),
        expected: ProfileVersion::Current {
            revision,
            etag: exact(digest)?,
        },
        edge,
    })
}

fn decode_preferences_request(
    request_id: Vec<u8>,
    epoch: Vec<u8>,
    profile_id: Vec<u8>,
    revision: u64,
    digest: Vec<u8>,
    preferences_json: &str,
) -> fdo::Result<SetBarPreferenceOverrides> {
    let preferences: BarPreferenceOverrides = serde_json::from_str(preferences_json)
        .map_err(|_| fdo::Error::InvalidArgs("invalid bounded Bar preferences".into()))?;
    Ok(SetBarPreferenceOverrides {
        request_id: exact(request_id)?,
        epoch: exact(epoch)?,
        profile_id: DesktopProfileId::from_bytes(exact(profile_id)?),
        expected: ProfileVersion::Current {
            revision,
            etag: exact(digest)?,
        },
        preferences,
    })
}
/// Keyboard-layout requests carry one bounded preference, or `null`.
const MAX_KEYBOARD_JSON: usize = 8192;

fn decode_keyboard_request(
    request_id: Vec<u8>,
    epoch: Vec<u8>,
    profile_id: Vec<u8>,
    revision: u64,
    digest: Vec<u8>,
    keyboard_json: &str,
) -> fdo::Result<SetKeyboardPreference> {
    if keyboard_json.len() > MAX_KEYBOARD_JSON {
        return Err(fdo::Error::InvalidArgs(
            "oversized keyboard preference".into(),
        ));
    }
    let keyboard: Option<KeyboardPreference> = serde_json::from_str(keyboard_json)
        .map_err(|_| fdo::Error::InvalidArgs("invalid keyboard preference".into()))?;
    Ok(SetKeyboardPreference {
        request_id: exact(request_id)?,
        epoch: exact(epoch)?,
        profile_id: DesktopProfileId::from_bytes(exact(profile_id)?),
        expected: ProfileVersion::Current {
            revision,
            etag: exact(digest)?,
        },
        keyboard,
    })
}

/// Reduced-motion requests carry one bounded preference, or `null`.
const MAX_REDUCED_MOTION_JSON: usize = 256;

fn decode_reduced_motion_request(
    request_id: Vec<u8>,
    epoch: Vec<u8>,
    profile_id: Vec<u8>,
    revision: u64,
    digest: Vec<u8>,
    reduced_motion_json: &str,
) -> fdo::Result<SetReducedMotionPreference> {
    if reduced_motion_json.len() > MAX_REDUCED_MOTION_JSON {
        return Err(fdo::Error::InvalidArgs(
            "oversized reduced-motion preference".into(),
        ));
    }
    let reduced_motion: Option<ReducedMotionPreference> = serde_json::from_str(reduced_motion_json)
        .map_err(|_| fdo::Error::InvalidArgs("invalid reduced-motion preference".into()))?;
    Ok(SetReducedMotionPreference {
        request_id: exact(request_id)?,
        epoch: exact(epoch)?,
        profile_id: DesktopProfileId::from_bytes(exact(profile_id)?),
        expected: ProfileVersion::Current {
            revision,
            etag: exact(digest)?,
        },
        reduced_motion,
    })
}

/// How the authority checks and projects the durable keyboard layout. The
/// host implements it over the compositor; tests over a double.
pub trait KeyboardProjection: Send + Sync + 'static {
    /// Whether the preference compiles against real `xkb` data. `Err` keeps
    /// it from becoming durable; an unavailable check is an `Err` too.
    fn validate(&self, preference: &KeyboardPreference) -> Result<(), String>;
    /// Bring the compositor to the durable preference, writing only if it
    /// differs. `None` writes nothing.
    fn reconcile(&self, preference: Option<&KeyboardPreference>) -> KeyboardProjectionOutcome;
}

/// The writer and the keyboard projection, behind one lock: a durable write
/// and its projection are never interleaved with another's.
struct Shared {
    writer: Mutex<BarProfileWriter>,
    keyboard: Box<dyn KeyboardProjection>,
}

impl Shared {
    fn set_keyboard(&self, request: SetKeyboardPreference) -> KeyboardWriteReceipt {
        let request_id = request.request_id;
        let refused = |code, compositor| KeyboardWriteReceipt {
            write: BarWriteReceipt {
                request_id,
                code,
                version: None,
            },
            compositor,
        };
        // A name that does not compile never becomes durable.
        if let Some(preference) = &request.keyboard
            && let Err(reason) = self.keyboard.validate(preference)
        {
            return refused(
                BarWriteCode::Invalid,
                Some(KeyboardProjectionOutcome::Refused { reason }),
            );
        }
        let Ok(mut writer) = self.writer.lock() else {
            return refused(BarWriteCode::AuthorityUnavailable, None);
        };
        let write = writer.apply_keyboard(request.clone());
        let compositor = match write.code {
            BarWriteCode::Applied | BarWriteCode::AlreadySatisfied => {
                Some(self.keyboard.reconcile(request.keyboard.as_ref()))
            }
            _ => None,
        };
        drop(writer);
        KeyboardWriteReceipt { write, compositor }
    }

    fn set_reduced_motion(&self, request: SetReducedMotionPreference) -> BarWriteReceipt {
        let request_id = request.request_id;
        let refused = |code| BarWriteReceipt {
            request_id,
            code,
            version: None,
        };
        let Ok(mut writer) = self.writer.lock() else {
            return refused(BarWriteCode::AuthorityUnavailable);
        };
        writer.apply_reduced_motion(request)
    }

    fn reconcile_durable(&self) -> KeyboardProjectionOutcome {
        let Ok(writer) = self.writer.lock() else {
            return KeyboardProjectionOutcome::Refused {
                reason: "authority unavailable".into(),
            };
        };
        match writer.read_keyboard() {
            Ok(snapshot) => self.keyboard.reconcile(snapshot.keyboard.as_ref()),
            Err(error) => KeyboardProjectionOutcome::Refused {
                reason: error.to_string(),
            },
        }
    }
}

/// The authority's own handle on the keyboard projection. It is not on the bus.
pub struct KeyboardAuthority(Arc<Shared>);

impl KeyboardAuthority {
    /// Reconcile the compositor with the durable preference as it is now,
    /// read under the writer's lock, so it cannot undo a write that landed
    /// since the authority started.
    pub fn reconcile_durable(&self) -> KeyboardProjectionOutcome {
        self.0.reconcile_durable()
    }
}

struct ProfileBoundary {
    auth: DbusCallerAuthenticator,
    shared: Arc<Shared>,
}
impl ProfileBoundary {
    fn authenticate(&self, header: &Header<'_>) -> fdo::Result<()> {
        self.auth
            .authenticate(header)
            .map(|_| ())
            .map_err(|error| fdo::Error::AccessDenied(format!("caller refused: {error:?}")))
    }
}
#[interface(name = "in.gnu.os.DesktopProfiles1")]
impl ProfileBoundary {
    fn read_bar_edge(&self, #[zbus(header)] header: Header<'_>) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let snapshot = self
            .shared
            .writer
            .lock()
            .map_err(|_| fdo::Error::Failed("authority unavailable".into()))?
            .read()
            .map_err(|_| fdo::Error::Failed("profile unavailable or recovery required".into()))?;
        serde_json::to_string(&snapshot).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
    #[allow(clippy::too_many_arguments)]
    fn set_bar_edge(
        &self,
        request_id: Vec<u8>,
        epoch: Vec<u8>,
        profile_id: Vec<u8>,
        revision: u64,
        digest: Vec<u8>,
        edge: &str,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let request = decode_request(request_id, epoch, profile_id, revision, digest, edge)?;
        let receipt = self
            .shared
            .writer
            .lock()
            .map_err(|_| fdo::Error::Failed("authority unavailable".into()))?
            .apply(request);
        serde_json::to_string(&receipt).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
    #[allow(clippy::too_many_arguments)]
    fn set_bar_preferences(
        &self,
        request_id: Vec<u8>,
        epoch: Vec<u8>,
        profile_id: Vec<u8>,
        revision: u64,
        digest: Vec<u8>,
        preferences_json: &str,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let request = decode_preferences_request(
            request_id,
            epoch,
            profile_id,
            revision,
            digest,
            preferences_json,
        )?;
        let receipt = self
            .shared
            .writer
            .lock()
            .map_err(|_| fdo::Error::Failed("authority unavailable".into()))?
            .apply_overrides(request);
        serde_json::to_string(&receipt).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
    fn read_keyboard(&self, #[zbus(header)] header: Header<'_>) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let snapshot = self
            .shared
            .writer
            .lock()
            .map_err(|_| fdo::Error::Failed("authority unavailable".into()))?
            .read_keyboard()
            .map_err(|_| fdo::Error::Failed("profile unavailable or recovery required".into()))?;
        serde_json::to_string(&snapshot).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
    /// GNOSIX-INPUT-02: the durable keyboard layout's one write path. The
    /// name must compile against `xkb` before it is committed; the commit is
    /// CAS on the profile; the compositor is then reconciled, and the outcome
    /// is journalled and returned.
    #[allow(clippy::too_many_arguments)]
    fn set_keyboard(
        &self,
        request_id: Vec<u8>,
        epoch: Vec<u8>,
        profile_id: Vec<u8>,
        revision: u64,
        digest: Vec<u8>,
        keyboard_json: &str,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let request = decode_keyboard_request(
            request_id,
            epoch,
            profile_id,
            revision,
            digest,
            keyboard_json,
        )?;
        let receipt = self.shared.set_keyboard(request);
        if let Some(outcome) = &receipt.compositor {
            println!("{outcome} trigger=settings");
        }
        serde_json::to_string(&receipt).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
    /// The durable reduced-motion preference, at the version a write must name.
    fn read_reduced_motion(&self, #[zbus(header)] header: Header<'_>) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let snapshot = self
            .shared
            .writer
            .lock()
            .map_err(|_| fdo::Error::Failed("authority unavailable".into()))?
            .read_reduced_motion()
            .map_err(|_| fdo::Error::Failed("profile unavailable or recovery required".into()))?;
        serde_json::to_string(&snapshot).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
    /// The durable reduced-motion preference's one write path (ADR-003): CAS
    /// on the profile, then the shell reads it back.
    #[allow(clippy::too_many_arguments)]
    fn set_reduced_motion(
        &self,
        request_id: Vec<u8>,
        epoch: Vec<u8>,
        profile_id: Vec<u8>,
        revision: u64,
        digest: Vec<u8>,
        reduced_motion_json: &str,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<String> {
        self.authenticate(&header)?;
        let request = decode_reduced_motion_request(
            request_id,
            epoch,
            profile_id,
            revision,
            digest,
            reduced_motion_json,
        )?;
        let receipt = self.shared.set_reduced_motion(request);
        serde_json::to_string(&receipt).map_err(|_| fdo::Error::Failed("encoding failed".into()))
    }
}
/// Start only in the designated authority process. No consumer receives the
/// writer; the returned handle only reconciles the durable keyboard layout.
pub fn serve(
    writer: BarProfileWriter,
    keyboard: impl KeyboardProjection,
) -> Result<(Connection, KeyboardAuthority), zbus::Error> {
    let auth = DbusCallerAuthenticator::session()?;
    let shared = Arc::new(Shared {
        writer: Mutex::new(writer),
        keyboard: Box::new(keyboard),
    });
    let connection = Builder::session()?
        .max_queued(32)
        .serve_at(
            OBJECT_PATH,
            ProfileBoundary {
                auth,
                shared: shared.clone(),
            },
        )?
        .name(BUS_NAME)?
        .build()?;
    Ok((connection, KeyboardAuthority(shared)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_edge_and_ids_are_refused_before_dispatch() {
        assert!(
            decode_request(
                vec![1; 16],
                vec![2; 16],
                vec![3; 16],
                1,
                vec![4; 32],
                "diagonal"
            )
            .is_err()
        );
        assert!(
            decode_request(vec![1; 15], vec![2; 16], vec![3; 16], 1, vec![4; 32], "top").is_err()
        );
        assert!(
            decode_request(vec![1; 16], vec![2; 16], vec![3; 16], 1, vec![4; 31], "top").is_err()
        );
    }
    #[test]
    fn all_four_edges_decode_to_only_the_bounded_operation() {
        for (wire, edge) in [
            ("top", BarEdgePreference::Top),
            ("right", BarEdgePreference::Right),
            ("bottom", BarEdgePreference::Bottom),
            ("left", BarEdgePreference::Left),
        ] {
            let request =
                decode_request(vec![1; 16], vec![2; 16], vec![3; 16], 4, vec![5; 32], wire)
                    .unwrap();
            assert_eq!(request.edge, edge);
            assert_eq!(
                request.expected,
                ProfileVersion::Current {
                    revision: 4,
                    etag: [5; 32]
                }
            );
        }
        for wire in ["Top", "", "bar.compact", "set", "exec"] {
            assert!(
                decode_request(vec![1; 16], vec![2; 16], vec![3; 16], 4, vec![5; 32], wire)
                    .is_err()
            );
        }
    }
}

#[cfg(test)]
mod donor11_tests {
    use super::*;

    fn decode(raw: &str) -> fdo::Result<SetBarPreferenceOverrides> {
        decode_preferences_request(vec![1; 16], vec![2; 16], vec![3; 16], 4, vec![5; 32], raw)
    }

    #[test]
    fn donor_preferences_wire_decodes_only_the_five_bounded_fields() {
        let request = decode(r#"{"persistent":false,"show_on_hover":true,"workspace_count":20,"workspace_display":"icons","tray_compact":false}"#).unwrap();
        assert_eq!(request.request_id, [1; 16]);
        assert_eq!(request.epoch, [2; 16]);
        assert_eq!(request.profile_id, DesktopProfileId::from_bytes([3; 16]));
        assert_eq!(request.preferences.persistent, Some(false));
        assert_eq!(request.preferences.show_on_hover, Some(true));
        assert_eq!(request.preferences.workspace_count.unwrap().get(), 20);
        assert_eq!(
            request.preferences.workspace_display,
            Some(WorkspaceDisplayMode::Icons)
        );
        assert_eq!(request.preferences.tray_compact, Some(false));
    }

    #[test]
    fn donor_preferences_wire_refuses_unknown_enum_ordinal_and_out_of_range_count() {
        for raw in [
            r#"{"exec":"oops"}"#,
            r#"{"workspace_display":"ordinal-2"}"#,
            r#"{"workspace_display":2}"#,
            r#"{"workspace_count":0}"#,
            r#"{"workspace_count":21}"#,
        ] {
            assert!(decode(raw).is_err(), "accepted {raw}");
        }
        assert!(decode("{}").is_ok());
    }
}

#[cfg(test)]
mod keyboard_tests {
    use super::*;
    use in_gnu_os_output_identity::FilesystemOutputIdentityStore;
    use std::path::PathBuf;

    struct TestDir(PathBuf);
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const PROFILE: [u8; 16] = [7; 16];

    /// A store provisioned from the shipped seed, as the authority's first
    /// boot leaves it.
    fn provisioned() -> (TestDir, impl Fn() -> BarProfileWriter) {
        let root = std::env::temp_dir().join(format!(
            "gnosix-profile-keyboard-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("identities")).unwrap();
        let identities = FilesystemOutputIdentityStore::new(root.join("identities"));
        in_gnu_os_output_identity::authority::initialize_empty_registry(
            identities.clone(),
            "keyboard test",
        )
        .unwrap();
        let store = DesktopProfileStore::new(root.join("profiles"), identities.clone());
        let mut seed = DesktopProfileSeed::from_json_str(include_str!(
            "../../../share/gnosix/profiles/default-profile-seed.json"
        ))
        .unwrap();
        seed.profile.id = DesktopProfileId::from_bytes(PROFILE);
        provision_initial_profile(&store, &seed.into_provision_plan(Vec::new())).unwrap();
        let open = {
            let root = root.clone();
            move || {
                BarProfileWriter::new(
                    DesktopProfileStore::new(
                        root.join("profiles"),
                        FilesystemOutputIdentityStore::new(root.join("identities")),
                    ),
                    DesktopProfileId::from_bytes(PROFILE),
                    [3; 16],
                )
            }
        };
        (TestDir(root), open)
    }

    /// A projection double: records what it validated and reconciled.
    #[derive(Default)]
    struct Recorder {
        compiles: bool,
        validated: Mutex<Vec<String>>,
        reconciled: Mutex<Vec<Option<String>>>,
    }
    impl KeyboardProjection for Arc<Recorder> {
        fn validate(&self, preference: &KeyboardPreference) -> Result<(), String> {
            self.validated
                .lock()
                .unwrap()
                .push(preference.layout.as_str().into());
            if self.compiles {
                Ok(())
            } else {
                Err(format!("{} does not compile", preference.layout.as_str()))
            }
        }
        fn reconcile(&self, preference: Option<&KeyboardPreference>) -> KeyboardProjectionOutcome {
            self.reconciled
                .lock()
                .unwrap()
                .push(preference.map(|p| p.layout.as_str().into()));
            match preference {
                None => KeyboardProjectionOutcome::NoPreference,
                Some(p) => KeyboardProjectionOutcome::Unchanged {
                    layout: p.layout.as_str().into(),
                    variant: String::new(),
                    options: String::new(),
                },
            }
        }
    }

    fn shared(writer: BarProfileWriter, compiles: bool) -> (Shared, Arc<Recorder>) {
        let recorder = Arc::new(Recorder {
            compiles,
            ..Recorder::default()
        });
        (
            Shared {
                writer: Mutex::new(writer),
                keyboard: Box::new(recorder.clone()),
            },
            recorder,
        )
    }

    fn request(shared: &Shared, id: u8, layout: Option<&str>) -> SetKeyboardPreference {
        let snapshot = shared.writer.lock().unwrap().read_keyboard().unwrap();
        SetKeyboardPreference {
            request_id: [id; 16],
            epoch: snapshot.epoch,
            profile_id: snapshot.profile_id,
            expected: snapshot.version,
            keyboard: layout
                .map(|l| KeyboardPreference::parse(l, None::<&str>, Vec::<String>::new()).unwrap()),
        }
    }

    #[test]
    fn a_layout_that_compiles_is_committed_then_projected_once() {
        let (_dir, open) = provisioned();
        let (shared, recorder) = shared(open(), true);
        let receipt = shared.set_keyboard(request(&shared, 1, Some("ca")));
        assert_eq!(receipt.write.code, BarWriteCode::Applied);
        assert!(matches!(
            receipt.compositor,
            Some(KeyboardProjectionOutcome::Unchanged { ref layout, .. }) if layout == "ca"
        ));
        assert_eq!(
            *recorder.reconciled.lock().unwrap(),
            vec![Some("ca".into())]
        );
        // A restarted authority projects what was committed.
        let (restarted, recorder) = self::shared(open(), true);
        restarted.reconcile_durable();
        assert_eq!(
            *recorder.reconciled.lock().unwrap(),
            vec![Some("ca".into())]
        );
    }

    #[test]
    fn a_layout_that_does_not_compile_is_never_committed_nor_projected() {
        let (_dir, open) = provisioned();
        let (shared, recorder) = shared(open(), false);
        let before = shared.writer.lock().unwrap().read_keyboard().unwrap();
        let receipt = shared.set_keyboard(request(&shared, 2, Some("zz")));
        assert_eq!(receipt.write.code, BarWriteCode::Invalid);
        assert_eq!(receipt.write.version, None);
        assert_eq!(
            receipt.compositor,
            Some(KeyboardProjectionOutcome::Refused {
                reason: "zz does not compile".into()
            })
        );
        assert!(recorder.reconciled.lock().unwrap().is_empty());
        assert_eq!(
            shared.writer.lock().unwrap().read_keyboard().unwrap(),
            before
        );
    }

    #[test]
    fn a_stale_write_is_refused_and_the_compositor_is_left_alone() {
        let (_dir, open) = provisioned();
        let (shared, recorder) = shared(open(), true);
        let stale = request(&shared, 3, Some("ca"));
        assert_eq!(
            shared
                .set_keyboard(request(&shared, 4, Some("fr")))
                .write
                .code,
            BarWriteCode::Applied
        );
        let receipt = shared.set_keyboard(stale);
        assert_eq!(receipt.write.code, BarWriteCode::Conflict);
        assert_eq!(receipt.compositor, None);
        assert_eq!(
            *recorder.reconciled.lock().unwrap(),
            vec![Some("fr".into())]
        );
    }

    #[test]
    fn clearing_validates_nothing_and_writes_nothing_to_the_compositor() {
        let (_dir, open) = provisioned();
        let (shared, recorder) = shared(open(), true);
        assert_eq!(
            shared
                .set_keyboard(request(&shared, 5, Some("ca")))
                .write
                .code,
            BarWriteCode::Applied
        );
        let receipt = shared.set_keyboard(request(&shared, 6, None));
        assert_eq!(receipt.write.code, BarWriteCode::Applied);
        assert_eq!(
            receipt.compositor,
            Some(KeyboardProjectionOutcome::NoPreference)
        );
        assert_eq!(*recorder.validated.lock().unwrap(), vec!["ca".to_string()]);
        assert_eq!(
            *recorder.reconciled.lock().unwrap(),
            vec![Some("ca".into()), None]
        );
    }

    #[test]
    fn resubmitting_the_durable_layout_re_projects_it_without_a_commit() {
        // Settings can bring a drifted compositor back without a new revision.
        let (_dir, open) = provisioned();
        let (shared, recorder) = shared(open(), true);
        let first = shared.set_keyboard(request(&shared, 7, Some("ca")));
        let again = shared.set_keyboard(request(&shared, 8, Some("ca")));
        assert_eq!(again.write.code, BarWriteCode::AlreadySatisfied);
        assert_eq!(again.write.version, first.write.version);
        assert_eq!(recorder.reconciled.lock().unwrap().len(), 2);
    }

    #[test]
    fn the_keyboard_wire_accepts_one_bounded_preference_or_null() {
        let decode = |raw: &str| {
            decode_keyboard_request(vec![1; 16], vec![2; 16], vec![3; 16], 4, vec![5; 32], raw)
        };
        let set = decode(r#"{"layout":"ca","variant":"fr","options":["caps:escape"]}"#).unwrap();
        assert_eq!(
            set.keyboard,
            Some(KeyboardPreference::parse("ca", Some("fr"), ["caps:escape"]).unwrap())
        );
        assert_eq!(decode("null").unwrap().keyboard, None);
        for raw in [
            "",
            "{}",
            r#"{"layout":"US"}"#,
            r#"{"layout":"ca","variant":""}"#,
            r#"{"layout":"ca","repeat_rate":25}"#,
            r#""ca""#,
        ] {
            assert!(decode(raw).is_err(), "accepted {raw}");
        }
        let oversized = format!(r#"{{"layout":"ca","options":["{}"]}}"#, "a".repeat(9000));
        assert!(decode(&oversized).is_err());
        assert!(
            decode_keyboard_request(
                vec![1; 15],
                vec![2; 16],
                vec![3; 16],
                4,
                vec![5; 32],
                "null"
            )
            .is_err()
        );
    }

    #[test]
    fn reduced_motion_writes_through_the_authority_and_reads_back() {
        let (_dir, open) = provisioned();
        let (shared, _recorder) = shared(open(), true);
        let snapshot = shared.writer.lock().unwrap().read_reduced_motion().unwrap();
        assert_eq!(snapshot.reduced_motion, None);
        let request = SetReducedMotionPreference {
            request_id: [1; 16],
            epoch: snapshot.epoch,
            profile_id: snapshot.profile_id,
            expected: snapshot.version.clone(),
            reduced_motion: Some(ReducedMotionPreference::Reduce),
        };
        let receipt = shared.set_reduced_motion(request);
        assert_eq!(receipt.code, BarWriteCode::Applied);
        let after = shared.writer.lock().unwrap().read_reduced_motion().unwrap();
        assert_eq!(after.reduced_motion, Some(ReducedMotionPreference::Reduce));

        let decode = |raw: &str| {
            decode_reduced_motion_request(
                vec![1; 16],
                vec![2; 16],
                vec![3; 16],
                4,
                vec![5; 32],
                raw,
            )
        };
        assert_eq!(
            decode("\"reduce\"").unwrap().reduced_motion,
            Some(ReducedMotionPreference::Reduce)
        );
        assert_eq!(
            decode("\"follow_system\"").unwrap().reduced_motion,
            Some(ReducedMotionPreference::FollowSystem)
        );
        assert_eq!(decode("null").unwrap().reduced_motion, None);
        for raw in ["", "true", "1", "unknown", "\"always\""] {
            assert!(decode(raw).is_err(), "accepted {raw}");
        }
        let oversized = format!("\"{}\"", "a".repeat(300));
        assert!(decode(&oversized).is_err());
    }
}
