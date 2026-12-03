//! Durable keyboard-layout preference.
//!
//! `None` on `DesktopPreferences::keyboard` always means "no durable override":
//! the product keeps whatever the session already has, and in particular a
//! missing preference is **not** a request for a fallback layout. There is no
//! `Default` for any keyboard type in this module; nothing here invents `us`.
//!
//! ## What this type proves, and what it does not
//!
//! `KeyboardLayout` / `KeyboardVariant` validate **syntax**: a bounded,
//! lowercase, XKB-name-shaped token. They deliberately do not check that a
//! name exists in the session's `xkb` data, because that is not knowable in a
//! pure contract crate. Name validity against real `xkb` data (for example
//! `xkbcli compile-keymap --test`), projection to the compositor, and
//! mutation authority are separate work; nothing in this module applies a
//! layout.
//!
//! A malformed name, an unknown field, or an invalid `options` entry fails
//! closed: construction and decoding return an error, never a repaired value.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum length of an XKB layout or variant name.
pub const MAX_KEYBOARD_NAME_LEN: usize = 64;

/// Maximum length of a single XKB option token such as `grp:alt_shift_toggle`.
pub const MAX_KEYBOARD_OPTION_LEN: usize = 128;

/// Maximum number of XKB options kept in one preference.
pub const MAX_KEYBOARD_OPTIONS: usize = 32;

/// A keyboard preference is invalid.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid keyboard preference: {0}")]
pub struct KeyboardPreferenceError(pub String);

/// Bounded XKB layout name (for example `ca`, `us`, `fr`, `latam`).
///
/// Syntax only: `[a-z0-9][a-z0-9_-]*`, at most [`MAX_KEYBOARD_NAME_LEN`]
/// bytes. Existence in `xkb` data is not checked here.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct KeyboardLayout(String);

impl KeyboardLayout {
    /// Validate and construct. Never falls back to another layout.
    pub fn parse(value: impl Into<String>) -> Result<Self, KeyboardPreferenceError> {
        let value = value.into();
        validate_xkb_name("keyboard layout", &value, MAX_KEYBOARD_NAME_LEN)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for KeyboardLayout {
    type Error = KeyboardPreferenceError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl From<KeyboardLayout> for String {
    fn from(value: KeyboardLayout) -> Self {
        value.0
    }
}

/// Bounded XKB variant name (for example `fr`, `multix`, `dvorak`).
///
/// Syntax only, like [`KeyboardLayout`]. Absence of a variant is represented
/// by `Option::None`, never by an empty string.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct KeyboardVariant(String);

impl KeyboardVariant {
    /// Validate and construct. Never falls back to another variant.
    pub fn parse(value: impl Into<String>) -> Result<Self, KeyboardPreferenceError> {
        let value = value.into();
        validate_xkb_name("keyboard variant", &value, MAX_KEYBOARD_NAME_LEN)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for KeyboardVariant {
    type Error = KeyboardPreferenceError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl From<KeyboardVariant> for String {
    fn from(value: KeyboardVariant) -> Self {
        value.0
    }
}

/// A durable keyboard-layout preference.
///
/// `layout` is required. `variant` is `None` when no variant is selected.
/// `options` holds XKB option tokens (for example `grp:alt_shift_toggle`,
/// `caps:escape`); each is validated, and the list is bounded.
///
/// Carrying this preference does not claim that anything applies it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawKeyboardPreference")]
pub struct KeyboardPreference {
    pub layout: KeyboardLayout,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<KeyboardVariant>,
    pub options: Vec<String>,
}

impl KeyboardPreference {
    /// Validate layout, variant and every option; fail closed on any invalid part.
    pub fn parse(
        layout: impl Into<String>,
        variant: Option<impl Into<String>>,
        options: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, KeyboardPreferenceError> {
        let layout = KeyboardLayout::parse(layout)?;
        let variant = match variant {
            None => None,
            Some(variant) => {
                let variant = variant.into();
                if variant.is_empty() {
                    return Err(KeyboardPreferenceError(
                        "keyboard variant must not be empty; use `None` for no variant".into(),
                    ));
                }
                Some(KeyboardVariant::parse(variant)?)
            }
        };
        let options = validate_options(options)?;
        Ok(Self {
            layout,
            variant,
            options,
        })
    }
}

/// Wire shape for [`KeyboardPreference`]. Unknown fields are rejected.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKeyboardPreference {
    layout: String,
    #[serde(default)]
    variant: Option<String>,
    #[serde(default)]
    options: Vec<String>,
}

impl TryFrom<RawKeyboardPreference> for KeyboardPreference {
    type Error = KeyboardPreferenceError;

    fn try_from(raw: RawKeyboardPreference) -> Result<Self, Self::Error> {
        Self::parse(raw.layout, raw.variant, raw.options)
    }
}

fn validate_options(
    options: impl IntoIterator<Item = impl Into<String>>,
) -> Result<Vec<String>, KeyboardPreferenceError> {
    let mut validated = Vec::new();
    for option in options {
        let option = option.into();
        if option.is_empty() {
            return Err(KeyboardPreferenceError(
                "keyboard option must not be empty".into(),
            ));
        }
        if option.len() > MAX_KEYBOARD_OPTION_LEN {
            return Err(KeyboardPreferenceError(format!(
                "keyboard option is longer than {MAX_KEYBOARD_OPTION_LEN} bytes"
            )));
        }
        if !option.split(':').all(is_valid_option_part) {
            return Err(KeyboardPreferenceError(format!(
                "invalid keyboard option token: {option}"
            )));
        }
        validated.push(option);
    }
    if validated.len() > MAX_KEYBOARD_OPTIONS {
        return Err(KeyboardPreferenceError(format!(
            "more than {MAX_KEYBOARD_OPTIONS} keyboard options"
        )));
    }
    Ok(validated)
}

fn is_valid_option_part(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn validate_xkb_name(
    kind: &str,
    value: &str,
    max_len: usize,
) -> Result<(), KeyboardPreferenceError> {
    if value.is_empty() {
        return Err(KeyboardPreferenceError(format!("{kind} must not be empty")));
    }
    if value.len() > max_len {
        return Err(KeyboardPreferenceError(format!(
            "{kind} is longer than {max_len} bytes"
        )));
    }
    let mut chars = value.chars();
    let first = chars.next().unwrap_or(' ');
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err(KeyboardPreferenceError(format!(
            "{kind} must start with a lowercase letter or digit: {value}"
        )));
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(KeyboardPreferenceError(format!(
            "{kind} contains invalid characters: {value}"
        )));
    }
    if value.ends_with('-') || value.ends_with('_') || value.contains("--") {
        return Err(KeyboardPreferenceError(format!(
            "{kind} has malformed separators: {value}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> KeyboardPreference {
        KeyboardPreference::parse("ca", Some("fr"), ["grp:alt_shift_toggle"]).unwrap()
    }

    #[test]
    fn canadian_french_preference_round_trips() {
        let pref = sample();
        assert_eq!(pref.layout.as_str(), "ca");
        assert_eq!(
            pref.variant.as_ref().map(KeyboardVariant::as_str),
            Some("fr")
        );
        assert_eq!(pref.options, vec!["grp:alt_shift_toggle".to_string()]);

        let json = serde_json::to_string(&pref).unwrap();
        assert_eq!(
            json,
            r#"{"layout":"ca","variant":"fr","options":["grp:alt_shift_toggle"]}"#
        );
        let decoded: KeyboardPreference = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, pref);
    }

    #[test]
    fn malformed_layout_fails_closed() {
        let invalid = [
            "",
            " ",
            "ca ",
            " ca",
            "ca/fr",
            "CA",
            "Ca",
            "ca.fr",
            ".ca",
            "ca.",
            "ca/fr/extra",
            "..",
            "../ca",
            "ca\\fr",
            "ca\0",
            "café",
            "ca fr",
            "ca;ls",
            "ca$x",
            "cafr!",
            "-ca",
            "_ca",
            "ca-",
            "ca--",
            &"a".repeat(MAX_KEYBOARD_NAME_LEN + 1),
        ];
        for value in invalid {
            assert!(
                KeyboardLayout::parse(value).is_err(),
                "layout must fail closed: {value:?}"
            );
            let json = serde_json::to_string(value).unwrap();
            assert!(
                serde_json::from_str::<KeyboardLayout>(&json).is_err(),
                "decoding a malformed layout must fail closed: {value:?}"
            );
        }
    }

    #[test]
    fn malformed_variant_fails_closed() {
        let invalid = ["", "FR", "fr ", "f r", "fr/x", ".fr", "fr!", "café"];
        for value in invalid {
            assert!(
                KeyboardVariant::parse(value).is_err(),
                "variant must fail closed: {value:?}"
            );
        }
    }

    #[test]
    fn malformed_options_fail_closed() {
        let invalid = [
            vec!["".to_string()],
            vec![" ".to_string()],
            vec!["grp:alt shift".to_string()],
            vec!["GRP:ALT_SHIFT_TOGGLE".to_string()],
            vec!["grp::alt".to_string()],
            vec![":alt".to_string()],
            vec!["grp:".to_string()],
            vec!["grp;alt".to_string()],
            vec!["a".repeat(MAX_KEYBOARD_OPTION_LEN + 1)],
            vec!["a".to_string(); MAX_KEYBOARD_OPTIONS + 1],
        ];
        for options in invalid {
            assert!(
                KeyboardPreference::parse("ca", None::<&str>, options.clone()).is_err(),
                "options must fail closed: {options:?}"
            );
        }
    }

    #[test]
    fn absent_variant_is_none_not_empty_string() {
        let pref = KeyboardPreference::parse("ca", None::<&str>, Vec::<String>::new()).unwrap();
        assert_eq!(pref.variant, None);
        let json = serde_json::to_string(&pref).unwrap();
        assert_eq!(json, r#"{"layout":"ca","options":[]}"#);
        // An explicitly empty variant on the wire is not accepted either.
        assert!(
            serde_json::from_str::<KeyboardPreference>(r#"{"layout":"ca","variant":""}"#).is_err()
        );
    }

    #[test]
    fn unknown_xkb_name_is_never_silently_replaced_with_us() {
        // Syntactically valid but not a known layout: this pure crate does not
        // know `xkb` data, so it does not claim the name exists... and it
        // certainly does not quietly turn it into `us`.
        let pref = KeyboardLayout::parse("zz-not-a-real-layout").unwrap();
        assert_eq!(pref.as_str(), "zz-not-a-real-layout");
        assert_ne!(pref.as_str(), "us");
    }

    #[test]
    fn no_default_layout_and_no_us_fallback() {
        // There is no `Default`; a preference cannot be built without naming a layout.
        assert!(KeyboardPreference::parse("", None::<&str>, Vec::<String>::new()).is_err());
    }

    #[test]
    fn unknown_wire_fields_are_rejected() {
        let json = r#"{"layout":"ca","variant":"fr","options":[],"extra":1}"#;
        assert!(serde_json::from_str::<KeyboardPreference>(json).is_err());
    }

    #[test]
    fn malformed_keyboard_inside_a_profile_fails_closed() {
        let json = r#"{"visual":{},"motion":{},"accessibility":{},"bar":{},"keyboard":{"layout":"","variant":"fr"}}"#;
        assert!(serde_json::from_str::<crate::DesktopPreferences>(json).is_err());
    }

    #[test]
    fn keyboard_preference_is_optional_and_additive() {
        let json = r#"{"visual":{},"motion":{},"accessibility":{},"bar":{}}"#;
        let prefs: crate::DesktopPreferences = serde_json::from_str(json).unwrap();
        assert_eq!(prefs.keyboard, None);
        assert_eq!(serde_json::to_string(&prefs).unwrap(), json);

        let with_keyboard = r#"{"visual":{},"motion":{},"accessibility":{},"bar":{},"keyboard":{"layout":"ca","variant":"fr","options":["caps:escape"]}}"#;
        let prefs: crate::DesktopPreferences = serde_json::from_str(with_keyboard).unwrap();
        assert_eq!(
            prefs.keyboard.as_ref().map(|k| k.layout.as_str()),
            Some("ca")
        );
        assert_eq!(serde_json::to_string(&prefs).unwrap(), with_keyboard);
    }
}
