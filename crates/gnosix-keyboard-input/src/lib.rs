//! GNOSIX-INPUT-02 (C): absorbed keyboard-input-settings executor.
//!
//! This module is the gnosix-owned counterpart of the previously external
//! `input_settings` executor: it projects a durable
//! [`in_gnu_os_desktop_profiles::KeyboardPreference`] onto exactly three
//! compositor options, `input:kb_layout`, `input:kb_variant`, `input:kb_options`.
//!
//! ## Bounded operation set
//!
//! Only those three string options. No generic `hyprctl`, no shell, no
//! `hl.config` passthrough, no other compositor key. The Lua expression is
//! constructed here from validated tokens, never taken from a caller.
//!
//! ## Validation before application
//!
//! A layout is applied only after a `xkb` name check says it compiles
//! ([`KeyboardNameValidator`]). Validation that cannot run fails closed; a
//! malformed preference cannot be constructed upstream, and nothing silently
//! substitutes `us`.
//!
//! ## Fail closed and verified
//!
//! `apply` reads current live values, applies, then reads back and confirms
//! the three options match. If any step cannot be observed it returns an
//! error; it never reports success on a silent no-op. `restore` reissues the
//! snapshot captured before applying. Snapshots are in memory; this module
//! creates no persistent store, no daemon, no IPC surface.
//!
//! ## Idempotence
//!
//! [`KeyboardInputSettingsExecutor::reconcile`] validates, observes, and
//! applies only when the live values differ from the durable ones. A session
//! start with a valid persisted layout writes nothing.
//!
//! ## Caller boundary
//!
//! There is no ambient authority here: the caller must already hold mutation
//! authority and supply an already-constructed preference. This type does not
//! authenticate callers. Its one live caller is the profile authority
//! (`in-gnu-os-profiled`), which owns the durable preference and reconciles it
//! when it starts.
//!
//! ## Why a crate of its own
//!
//! The profile authority is a repository-hermetic package; `gnosix-hyprland`
//! needs the host's Wayland libraries. This crate depends only on the profile
//! types and spawns nothing but `hyprctl` (`getoption`, `eval`) and `xkbcli`.

use in_gnu_os_desktop_profiles::KeyboardPreference;

/// Compositor options this executor owns. Nothing else is touched.
pub const KEYBOARD_INPUT_OPTIONS: [&str; 3] =
    ["input:kb_layout", "input:kb_variant", "input:kb_options"];

/// Bare `hl.config` field names matching [`KEYBOARD_INPUT_OPTIONS`].
const KEYBOARD_INPUT_FIELDS: [&str; 3] = ["kb_layout", "kb_variant", "kb_options"];

/// A keyboard preference cannot be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardInputSettingsError {
    /// The `xkb` name check did not confirm the layout/variant compiles.
    NameNotValidated(String),
    /// The `xkb` name check itself could not run.
    ValidationUnavailable(String),
    /// The compositor transport failed or its reply could not be observed.
    Transport(String),
    /// Application returned but read-back did not match the requested values.
    AppliedButNotVerified {
        option: String,
        requested: String,
        observed: Option<String>,
    },
}

impl core::fmt::Display for KeyboardInputSettingsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NameNotValidated(m) => write!(f, "keyboard name not validated: {m}"),
            Self::ValidationUnavailable(m) => {
                write!(f, "keyboard name validation unavailable: {m}")
            }
            Self::Transport(m) => write!(f, "compositor transport failed: {m}"),
            Self::AppliedButNotVerified {
                option,
                requested,
                observed,
            } => write!(
                f,
                "applied but not verified: {option} requested {requested:?}, observed {observed:?}"
            ),
        }
    }
}

impl std::error::Error for KeyboardInputSettingsError {}

/// Checks that a keyboard layout/variant actually compiles against real `xkb` data.
pub trait KeyboardNameValidator {
    /// `Ok(())` only if the keymap compiles. Any other outcome fails closed.
    fn validate(
        &self,
        layout: &str,
        variant: Option<&str>,
        options: &[String],
    ) -> Result<(), KeyboardInputSettingsError>;
}

/// `xkbcli compile-keymap --test` backed validation.
///
/// `xkbcli` is invoked with a bounded argument list, never a shell.
pub struct XkbCliValidator;

impl KeyboardNameValidator for XkbCliValidator {
    fn validate(
        &self,
        layout: &str,
        variant: Option<&str>,
        options: &[String],
    ) -> Result<(), KeyboardInputSettingsError> {
        let mut cmd = std::process::Command::new("xkbcli");
        cmd.arg("compile-keymap")
            .arg("--test")
            .arg("--layout")
            .arg(layout);
        if let Some(variant) = variant.filter(|variant| !variant.is_empty()) {
            cmd.arg("--variant").arg(variant);
        }
        if !options.is_empty() {
            cmd.arg("--options").arg(options.join(","));
        }
        match cmd.output() {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(KeyboardInputSettingsError::NameNotValidated(
                String::from_utf8_lossy(&output.stderr)
                    .trim()
                    .lines()
                    .next()
                    .unwrap_or("xkbcli rejected the keymap")
                    .to_string(),
            )),
            Err(e) => Err(KeyboardInputSettingsError::ValidationUnavailable(
                e.to_string(),
            )),
        }
    }
}

/// Reads and writes the three compositor options. Implemented over the
/// compositor transport; test doubles keep this hermetic.
pub trait KeyboardInputIo {
    /// Live value, or `None` if it cannot be observed. `None` is not "empty".
    fn get_live_option(&self, option: &str) -> Option<String>;
    /// Apply one atomic `hl.config({input = {...}})`. `Ok` only on a confirmed `ok`.
    fn apply_live(
        &self,
        fields: &[(&'static str, String)],
    ) -> Result<(), KeyboardInputSettingsError>;
}

/// Compositor-backed IO: `hyprctl -i <instance> getoption|eval`, nothing else.
pub struct HyprlandKeyboardInputIo {
    instance_signature: String,
}

impl HyprlandKeyboardInputIo {
    /// The compositor of this session, from `HYPRLAND_INSTANCE_SIGNATURE`.
    pub fn from_env() -> Result<Self, KeyboardInputSettingsError> {
        let signature = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").map_err(|_| {
            KeyboardInputSettingsError::Transport("no HYPRLAND_INSTANCE_SIGNATURE".into())
        })?;
        if signature.trim().is_empty() {
            return Err(KeyboardInputSettingsError::Transport(
                "empty HYPRLAND_INSTANCE_SIGNATURE".into(),
            ));
        }
        Ok(Self {
            instance_signature: signature,
        })
    }

    fn run(&self, mode: &'static str, argument: &str) -> Result<String, ()> {
        let output = std::process::Command::new("hyprctl")
            .args(["-i", &self.instance_signature, mode, argument])
            .output()
            .map_err(|_| ())?;
        if !output.status.success() {
            return Err(());
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }
}

impl KeyboardInputIo for HyprlandKeyboardInputIo {
    fn get_live_option(&self, option: &str) -> Option<String> {
        // `hyprctl getoption <opt>` prints `kind: value`. `[[EMPTY]]` is
        // Hyprland's placeholder for an unset string; it means empty, not missing.
        let out = self.run("getoption", option).ok()?;
        let line = out.trim().lines().next()?.trim();
        let value = line.split_once(':')?.1.trim();
        Some(if value == "[[EMPTY]]" {
            String::new()
        } else {
            value.to_string()
        })
    }

    fn apply_live(
        &self,
        fields: &[(&'static str, String)],
    ) -> Result<(), KeyboardInputSettingsError> {
        let lua = build_eval_lua(fields);
        let reply = self
            .run("eval", &lua)
            .map_err(|_| KeyboardInputSettingsError::Transport("hyprctl eval failed".into()))?;
        if reply.trim() != "ok" {
            return Err(KeyboardInputSettingsError::Transport(format!(
                "hyprctl eval did not confirm: {}",
                reply.trim()
            )));
        }
        Ok(())
    }
}

/// Exact three-field `hl.config({input = {...}})`, strings Lua-quoted.
pub fn build_eval_lua(fields: &[(&'static str, String)]) -> String {
    let body = fields
        .iter()
        .map(|(name, value)| format!("{} = {}", name, lua_quote(value)))
        .collect::<Vec<_>>()
        .join(", ");
    format!("hl.config({{input = {{{body}}}}})")
}

/// Lua string literal: escape `\` and `"`. Validated inputs cannot contain them;
/// this is defence in depth.
pub fn lua_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The three compositor values implied by a preference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardInputSettings {
    pub kb_layout: String,
    pub kb_variant: String,
    pub kb_options: String,
}

impl From<&KeyboardPreference> for KeyboardInputSettings {
    fn from(pref: &KeyboardPreference) -> Self {
        Self {
            kb_layout: pref.layout.as_str().to_string(),
            kb_variant: pref
                .variant
                .as_ref()
                .map(|v| v.as_str().to_string())
                .unwrap_or_default(),
            kb_options: pref.options.join(","),
        }
    }
}

impl KeyboardInputSettings {
    /// The exact `hl.config` fields applied. Order matches [`KEYBOARD_INPUT_OPTIONS`].
    pub fn fields(&self) -> [(&'static str, String); 3] {
        [
            (KEYBOARD_INPUT_FIELDS[0], self.kb_layout.clone()),
            (KEYBOARD_INPUT_FIELDS[1], self.kb_variant.clone()),
            (KEYBOARD_INPUT_FIELDS[2], self.kb_options.clone()),
        ]
    }

    /// The exact three compositor values, keyed by option name.
    pub fn pairs(&self) -> [(&'static str, String); 3] {
        [
            (KEYBOARD_INPUT_OPTIONS[0], self.kb_layout.clone()),
            (KEYBOARD_INPUT_OPTIONS[1], self.kb_variant.clone()),
            (KEYBOARD_INPUT_OPTIONS[2], self.kb_options.clone()),
        ]
    }
}

/// In-memory snapshot of the three options, taken before applying. No persistent store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardInputSnapshot {
    prior: [(String, Option<String>); 3],
}

impl KeyboardInputSnapshot {
    pub fn prior(&self, option: &str) -> Option<&Option<String>> {
        self.prior
            .iter()
            .find(|(name, _)| name == option)
            .map(|(_, v)| v)
    }
}

/// What happened, for an audit trace. Not a claim beyond what was verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardApplicationReceipt {
    pub applied: KeyboardInputSettings,
    pub snapshot: KeyboardInputSnapshot,
    pub verified: bool,
}

/// What [`KeyboardInputSettingsExecutor::reconcile`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardReconcileOutcome {
    /// The compositor already held the durable values; nothing was written.
    Unchanged(KeyboardInputSettings),
    /// The durable values were applied and read back.
    Applied(KeyboardApplicationReceipt),
}

/// Absorbed `input_settings` executor, restricted to keyboard layout.
pub struct KeyboardInputSettingsExecutor<
    'a,
    IO: KeyboardInputIo + ?Sized,
    V: KeyboardNameValidator + ?Sized,
> {
    io: &'a IO,
    validator: &'a V,
}

impl<'a, IO: KeyboardInputIo + ?Sized, V: KeyboardNameValidator + ?Sized>
    KeyboardInputSettingsExecutor<'a, IO, V>
{
    pub fn new(io: &'a IO, validator: &'a V) -> Self {
        Self { io, validator }
    }

    /// Validate, then apply only if the compositor differs from the durable
    /// preference. An unobservable value is an error, never "assume equal".
    pub fn reconcile(
        &self,
        pref: &KeyboardPreference,
    ) -> Result<KeyboardReconcileOutcome, KeyboardInputSettingsError> {
        let settings = KeyboardInputSettings::from(pref);
        self.validate(pref, &settings)?;
        let mut unchanged = true;
        for (option, requested) in settings.pairs() {
            let observed = self.io.get_live_option(option).ok_or_else(|| {
                KeyboardInputSettingsError::Transport(format!("cannot observe {option}"))
            })?;
            unchanged &= observed == requested;
        }
        if unchanged {
            return Ok(KeyboardReconcileOutcome::Unchanged(settings));
        }
        self.apply_validated(settings)
            .map(KeyboardReconcileOutcome::Applied)
    }

    /// Validate against `xkb`, snapshot prior live values, apply atomically,
    /// then read back and verify. Fail closed at every step.
    pub fn apply(
        &self,
        pref: &KeyboardPreference,
    ) -> Result<KeyboardApplicationReceipt, KeyboardInputSettingsError> {
        let settings = KeyboardInputSettings::from(pref);
        self.validate(pref, &settings)?;
        self.apply_validated(settings)
    }

    /// The name must actually compile; a name check that cannot run fails closed.
    fn validate(
        &self,
        pref: &KeyboardPreference,
        settings: &KeyboardInputSettings,
    ) -> Result<(), KeyboardInputSettingsError> {
        self.validator.validate(
            &settings.kb_layout,
            non_empty(&settings.kb_variant),
            &pref.options,
        )
    }

    fn apply_validated(
        &self,
        settings: KeyboardInputSettings,
    ) -> Result<KeyboardApplicationReceipt, KeyboardInputSettingsError> {
        // 2. Snapshot current live values BEFORE applying, in memory.
        let mut prior = [
            (KEYBOARD_INPUT_OPTIONS[0].to_string(), None),
            (KEYBOARD_INPUT_OPTIONS[1].to_string(), None),
            (KEYBOARD_INPUT_OPTIONS[2].to_string(), None),
        ];
        for (i, (option, _)) in settings.pairs().iter().enumerate() {
            let observed = self.io.get_live_option(option).ok_or_else(|| {
                KeyboardInputSettingsError::Transport(format!("cannot observe {option}"))
            })?;
            prior[i].1 = Some(observed);
        }
        let snapshot = KeyboardInputSnapshot { prior };

        // 3. One atomic apply of exactly three string fields.
        let fields = settings.fields();
        self.io.apply_live(&fields)?;

        // 4. Read back and verify. A silent no-op is not success.
        for (option, requested) in settings.pairs() {
            let observed = self.io.get_live_option(option);
            if observed.as_deref() != Some(requested.as_str()) {
                return Err(KeyboardInputSettingsError::AppliedButNotVerified {
                    option: option.to_string(),
                    requested,
                    observed,
                });
            }
        }

        Ok(KeyboardApplicationReceipt {
            applied: settings,
            snapshot,
            verified: true,
        })
    }

    /// Reissue the values captured before a previous `apply`. Unobservable
    /// prior values are an error, not silently skipped.
    pub fn restore(
        &self,
        snapshot: &KeyboardInputSnapshot,
    ) -> Result<(), KeyboardInputSettingsError> {
        let mut fields: Vec<(&'static str, String)> = Vec::new();
        for (option, prior) in &snapshot.prior {
            let value = prior.clone().ok_or_else(|| {
                KeyboardInputSettingsError::Transport(format!(
                    "no prior value recorded for {option}"
                ))
            })?;
            // A keyboard option name maps to its `hl.config` field.
            let field = match option.as_str() {
                "input:kb_layout" => KEYBOARD_INPUT_FIELDS[0],
                "input:kb_variant" => KEYBOARD_INPUT_FIELDS[1],
                "input:kb_options" => KEYBOARD_INPUT_FIELDS[2],
                _ => continue,
            };
            // Hyprland's `[[EMPTY]]` normalization already yielded ""; reissue as "".
            let _ = option;
            fields.push((field, value));
        }
        if fields.is_empty() {
            return Err(KeyboardInputSettingsError::Transport(
                "empty snapshot".into(),
            ));
        }
        self.io.apply_live(&fields)
    }
}

fn non_empty(value: &str) -> Option<&str> {
    if value.is_empty() { None } else { Some(value) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Hermetic IO double. Never touches a real compositor.
    struct FakeIo {
        live: RefCell<Vec<(String, String)>>,
        applied: RefCell<Vec<Vec<(String, String)>>>,
        applied_ok: bool,
        unobservable: Vec<String>,
    }

    impl FakeIo {
        fn new(live: Vec<(&str, &str)>) -> Self {
            Self {
                live: RefCell::new(
                    live.iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                ),
                applied: RefCell::new(Vec::new()),
                applied_ok: true,
                unobservable: Vec::new(),
            }
        }

        fn get(&self, k: &str) -> Option<String> {
            self.live
                .borrow()
                .iter()
                .find(|(name, _)| name == k)
                .map(|(_, v)| v.clone())
        }
    }

    impl KeyboardInputIo for FakeIo {
        fn get_live_option(&self, option: &str) -> Option<String> {
            if self.unobservable.iter().any(|o| o == option) {
                return None;
            }
            self.get(option)
        }

        fn apply_live(
            &self,
            fields: &[(&'static str, String)],
        ) -> Result<(), KeyboardInputSettingsError> {
            if !self.applied_ok {
                return Err(KeyboardInputSettingsError::Transport("apply failed".into()));
            }
            // model a real compositor: applying changes live values
            let mut live = self.live.borrow_mut();
            for (field, value) in fields {
                let option = match *field {
                    "kb_layout" => "input:kb_layout",
                    "kb_variant" => "input:kb_variant",
                    "kb_options" => "input:kb_options",
                    _ => continue,
                };
                if let Some(entry) = live.iter_mut().find(|(name, _)| name == option) {
                    entry.1 = value.clone();
                } else {
                    live.push((option.to_string(), value.clone()));
                }
            }
            self.applied.borrow_mut().push(
                fields
                    .iter()
                    .map(|(n, v)| (n.to_string(), v.clone()))
                    .collect(),
            );
            Ok(())
        }
    }

    struct OkValidator;
    impl KeyboardNameValidator for OkValidator {
        fn validate(
            &self,
            _l: &str,
            _v: Option<&str>,
            _o: &[String],
        ) -> Result<(), KeyboardInputSettingsError> {
            Ok(())
        }
    }

    struct RejectValidator;
    impl KeyboardNameValidator for RejectValidator {
        fn validate(
            &self,
            l: &str,
            _v: Option<&str>,
            _o: &[String],
        ) -> Result<(), KeyboardInputSettingsError> {
            Err(KeyboardInputSettingsError::NameNotValidated(format!(
                "unknown layout {l}"
            )))
        }
    }

    struct UnavailableValidator;
    impl KeyboardNameValidator for UnavailableValidator {
        fn validate(
            &self,
            _l: &str,
            _v: Option<&str>,
            _o: &[String],
        ) -> Result<(), KeyboardInputSettingsError> {
            Err(KeyboardInputSettingsError::ValidationUnavailable(
                "xkbcli missing".into(),
            ))
        }
    }

    fn ca_fr() -> KeyboardPreference {
        KeyboardPreference::parse("ca", Some("fr"), ["caps:escape"]).unwrap()
    }

    fn us() -> KeyboardPreference {
        KeyboardPreference::parse("us", None::<&str>, Vec::<String>::new()).unwrap()
    }

    fn live_ca() -> FakeIo {
        FakeIo::new(vec![
            ("input:kb_layout", "ca"),
            ("input:kb_variant", "fr"),
            ("input:kb_options", "caps:escape"),
        ])
    }

    #[test]
    fn applies_exactly_three_string_fields_and_verifies_readback() {
        let io = FakeIo::new(vec![
            ("input:kb_layout", "us"),
            ("input:kb_variant", ""),
            ("input:kb_options", ""),
        ]);
        let ex = KeyboardInputSettingsExecutor::new(&io, &OkValidator);
        let receipt = ex.apply(&ca_fr()).expect("apply");
        assert!(receipt.verified);
        assert_eq!(receipt.applied.kb_layout, "ca");
        assert_eq!(receipt.applied.kb_variant, "fr");
        assert_eq!(receipt.applied.kb_options, "caps:escape");

        let calls = io.applied.borrow();
        assert_eq!(calls.len(), 1, "one atomic apply");
        assert_eq!(
            calls[0],
            vec![
                ("kb_layout".to_string(), "ca".to_string()),
                ("kb_variant".to_string(), "fr".to_string()),
                ("kb_options".to_string(), "caps:escape".to_string()),
            ]
        );
        // snapshot recorded BEFORE applying, in memory
        assert_eq!(
            receipt.snapshot.prior("input:kb_layout"),
            Some(&Some("us".to_string()))
        );
        assert_eq!(
            receipt.snapshot.prior("input:kb_variant"),
            Some(&Some(String::new()))
        );
    }

    #[test]
    fn invalid_name_fails_closed_before_any_apply() {
        let io = FakeIo::new(vec![
            ("input:kb_layout", "us"),
            ("input:kb_variant", ""),
            ("input:kb_options", ""),
        ]);
        let ex = KeyboardInputSettingsExecutor::new(&io, &RejectValidator);
        assert!(matches!(
            ex.apply(&ca_fr()),
            Err(KeyboardInputSettingsError::NameNotValidated(_))
        ));
        assert!(
            io.applied.borrow().is_empty(),
            "nothing applied when validation fails"
        );
    }

    #[test]
    fn validation_unavailable_fails_closed() {
        let io = live_ca();
        let ex = KeyboardInputSettingsExecutor::new(&io, &UnavailableValidator);
        assert!(matches!(
            ex.apply(&ca_fr()),
            Err(KeyboardInputSettingsError::ValidationUnavailable(_))
        ));
        assert!(io.applied.borrow().is_empty());
    }

    #[test]
    fn unobservable_prior_fails_closed() {
        let mut io = live_ca();
        io.unobservable = vec!["input:kb_variant".to_string()];
        let ex = KeyboardInputSettingsExecutor::new(&io, &OkValidator);
        assert!(matches!(
            ex.apply(&ca_fr()),
            Err(KeyboardInputSettingsError::Transport(_))
        ));
        assert!(
            io.applied.borrow().is_empty(),
            "no apply without a complete snapshot"
        );
    }

    #[test]
    fn silent_noop_is_not_success() {
        // compositor "applies" but live value doesn't change -> verified must fail
        struct NoopIo;
        impl KeyboardInputIo for NoopIo {
            fn get_live_option(&self, option: &str) -> Option<String> {
                Some(match option {
                    "input:kb_layout" => "us".into(),
                    _ => String::new(),
                })
            }
            fn apply_live(
                &self,
                _f: &[(&'static str, String)],
            ) -> Result<(), KeyboardInputSettingsError> {
                Ok(())
            }
        }
        let ex = KeyboardInputSettingsExecutor::new(&NoopIo, &OkValidator);
        match ex.apply(&ca_fr()) {
            Err(KeyboardInputSettingsError::AppliedButNotVerified {
                option,
                requested,
                observed,
            }) => {
                assert_eq!(option, "input:kb_layout");
                assert_eq!(requested, "ca");
                assert_eq!(observed.as_deref(), Some("us"));
            }
            other => panic!("expected AppliedButNotVerified, got {other:?}"),
        }
    }

    #[test]
    fn apply_transport_failure_is_an_error() {
        let mut io = live_ca();
        io.applied_ok = false;
        let ex = KeyboardInputSettingsExecutor::new(&io, &OkValidator);
        assert!(matches!(
            ex.apply(&us()),
            Err(KeyboardInputSettingsError::Transport(_))
        ));
    }

    #[test]
    fn restore_reissues_prior_values() {
        let io = FakeIo::new(vec![
            ("input:kb_layout", "us"),
            ("input:kb_variant", ""),
            ("input:kb_options", ""),
        ]);
        let ex = KeyboardInputSettingsExecutor::new(&io, &OkValidator);
        let receipt = ex.apply(&ca_fr()).unwrap();
        assert_eq!(io.get("input:kb_layout").as_deref(), Some("ca"));
        ex.restore(&receipt.snapshot).unwrap();
        assert_eq!(io.get("input:kb_layout").as_deref(), Some("us"));
        assert_eq!(io.get("input:kb_variant").as_deref(), Some(""));
        assert_eq!(io.get("input:kb_options").as_deref(), Some(""));
    }

    #[test]
    fn lua_is_exactly_three_string_fields() {
        let lua = build_eval_lua(&[
            ("kb_layout", "ca".to_string()),
            ("kb_variant", "fr".to_string()),
            ("kb_options", "grp:alt_shift_toggle,caps:escape".to_string()),
        ]);
        assert_eq!(
            lua,
            r#"hl.config({input = {kb_layout = "ca", kb_variant = "fr", kb_options = "grp:alt_shift_toggle,caps:escape"}})"#
        );
    }

    #[test]
    fn lua_quoting_escapes_backslash_and_quote() {
        assert_eq!(lua_quote(r#"a"b"#), r#""a\"b""#);
        assert_eq!(lua_quote(r"a\b"), r#""a\\b""#);
    }

    #[test]
    fn only_the_three_keyboard_options_are_owned() {
        assert_eq!(
            KEYBOARD_INPUT_OPTIONS,
            ["input:kb_layout", "input:kb_variant", "input:kb_options"]
        );
    }

    #[test]
    fn options_are_joined_with_commas_and_variant_absence_is_empty() {
        let pref = KeyboardPreference::parse("ca", None::<&str>, ["a:b", "c:d"]).unwrap();
        let settings = KeyboardInputSettings::from(&pref);
        assert_eq!(settings.kb_variant, "");
        assert_eq!(settings.kb_options, "a:b,c:d");
    }

    #[test]
    fn no_mutation_without_a_validated_preference() {
        // KeyboardPreference cannot be constructed invalid upstream, and the
        // executor itself never invents a layout.
        assert!(KeyboardPreference::parse("", None::<&str>, Vec::<String>::new()).is_err());
    }

    #[test]
    fn a_session_start_with_the_persisted_layout_writes_nothing() {
        // Non-regression of 2026-12-02: a login must not rewrite a valid layout.
        let io = live_ca();
        let outcome = KeyboardInputSettingsExecutor::new(&io, &OkValidator)
            .reconcile(&ca_fr())
            .unwrap();
        assert!(matches!(outcome, KeyboardReconcileOutcome::Unchanged(_)));
        assert!(io.applied.borrow().is_empty());
    }

    #[test]
    fn a_differing_compositor_is_reconciled_to_the_durable_layout() {
        let io = FakeIo::new(vec![
            ("input:kb_layout", "us"),
            ("input:kb_variant", ""),
            ("input:kb_options", ""),
        ]);
        let outcome = KeyboardInputSettingsExecutor::new(&io, &OkValidator)
            .reconcile(&ca_fr())
            .unwrap();
        let KeyboardReconcileOutcome::Applied(receipt) = outcome else {
            panic!("a differing compositor must be applied");
        };
        assert!(receipt.verified);
        assert_eq!(
            receipt.snapshot.prior("input:kb_layout"),
            Some(&Some("us".into()))
        );
        assert_eq!(io.applied.borrow().len(), 1);
        assert_eq!(io.get("input:kb_layout").as_deref(), Some("ca"));
    }

    #[test]
    fn reconcile_refuses_an_invalid_layout_even_when_the_compositor_matches() {
        let io = live_ca();
        let err = KeyboardInputSettingsExecutor::new(&io, &RejectValidator)
            .reconcile(&ca_fr())
            .unwrap_err();
        assert!(matches!(
            err,
            KeyboardInputSettingsError::NameNotValidated(_)
        ));
        assert!(io.applied.borrow().is_empty());
    }

    #[test]
    fn reconcile_never_assumes_an_unobservable_value_is_equal() {
        let mut io = live_ca();
        io.unobservable = vec!["input:kb_variant".into()];
        let err = KeyboardInputSettingsExecutor::new(&io, &OkValidator)
            .reconcile(&ca_fr())
            .unwrap_err();
        assert!(matches!(err, KeyboardInputSettingsError::Transport(_)));
        assert!(io.applied.borrow().is_empty());
    }
}
