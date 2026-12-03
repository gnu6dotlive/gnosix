//! Fixed keyboard-layout protocol data for the profile authority. No store
//! paths, no writer capabilities, no compositor access.
use crate::{BarWriteReceipt, DesktopProfileId, KeyboardPreference, ProfileVersion};
use serde::{Deserialize, Serialize};

/// The selected profile's durable keyboard preference, at an exact version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyboardProfileSnapshot {
    pub epoch: [u8; 16],
    pub profile_id: DesktopProfileId,
    pub version: ProfileVersion,
    /// `None`: no durable override; the compositor keeps its own configuration.
    pub keyboard: Option<KeyboardPreference>,
}

/// The only keyboard mutation input.
/// ```compile_fail
/// use in_gnu_os_desktop_profiles::SetKeyboardPreference;
/// fn unbounded(request: SetKeyboardPreference) {
///     let other = SetKeyboardPreference { repeat_rate: 25, ..request };
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetKeyboardPreference {
    pub request_id: [u8; 16],
    pub epoch: [u8; 16],
    pub profile_id: DesktopProfileId,
    pub expected: ProfileVersion,
    /// `None` clears the durable override. It is never a request for a
    /// fallback layout: the compositor keeps whatever it holds.
    pub keyboard: Option<KeyboardPreference>,
}

/// What projecting the durable keyboard preference to the compositor did.
///
/// Its `Display` is the authority's journal line, one per projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case", tag = "outcome")]
pub enum KeyboardProjectionOutcome {
    /// No durable preference: nothing was written.
    NoPreference,
    /// The compositor already held these values: nothing was written.
    Unchanged {
        layout: String,
        variant: String,
        options: String,
    },
    /// These values were written and read back; the prior ones are kept for audit.
    Applied {
        layout: String,
        variant: String,
        options: String,
        prior_layout: String,
        prior_variant: String,
        prior_options: String,
    },
    /// Nothing was written and nothing fell back to a default.
    Refused { reason: String },
}

impl core::fmt::Display for KeyboardProjectionOutcome {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoPreference => f.write_str("IN_GNU_OS_KEYBOARD outcome=no_preference"),
            Self::Unchanged {
                layout,
                variant,
                options,
            } => write!(
                f,
                "IN_GNU_OS_KEYBOARD outcome=unchanged layout={layout} variant={variant} options={options}"
            ),
            Self::Applied {
                layout,
                variant,
                options,
                prior_layout,
                prior_variant,
                prior_options,
            } => write!(
                f,
                "IN_GNU_OS_KEYBOARD outcome=applied layout={layout} variant={variant} options={options} prior_layout={prior_layout} prior_variant={prior_variant} prior_options={prior_options}"
            ),
            Self::Refused { reason } => {
                write!(f, "IN_GNU_OS_KEYBOARD outcome=refused reason=\"{reason}\"")
            }
        }
    }
}

/// The receipt of one keyboard write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyboardWriteReceipt {
    /// The durable write, with the same codes and CAS semantics as the Bar.
    pub write: BarWriteReceipt,
    /// What the compositor projection said. `Refused` with code `Invalid`:
    /// the name did not compile and nothing was committed. `None`: the write
    /// was refused before projection (conflict, unavailable, failed).
    pub compositor: Option<KeyboardProjectionOutcome>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_lines_keep_the_published_format() {
        assert_eq!(
            KeyboardProjectionOutcome::NoPreference.to_string(),
            "IN_GNU_OS_KEYBOARD outcome=no_preference"
        );
        assert_eq!(
            KeyboardProjectionOutcome::Refused {
                reason: "no HYPRLAND_INSTANCE_SIGNATURE".into()
            }
            .to_string(),
            "IN_GNU_OS_KEYBOARD outcome=refused reason=\"no HYPRLAND_INSTANCE_SIGNATURE\""
        );
    }

    #[test]
    fn outcome_wire_is_tagged_and_closed() {
        let outcome = KeyboardProjectionOutcome::Unchanged {
            layout: "ca".into(),
            variant: "fr".into(),
            options: String::new(),
        };
        let wire = serde_json::to_string(&outcome).unwrap();
        assert_eq!(
            wire,
            r#"{"outcome":"unchanged","layout":"ca","variant":"fr","options":""}"#
        );
        assert_eq!(
            serde_json::from_str::<KeyboardProjectionOutcome>(&wire).unwrap(),
            outcome
        );
        for raw in [
            r#"{"outcome":"exec"}"#,
            r#"{"outcome":"refused"}"#,
            r#"{"outcome":"unchanged","layout":"ca","variant":"fr","options":"","exec":"x"}"#,
        ] {
            assert!(
                serde_json::from_str::<KeyboardProjectionOutcome>(raw).is_err(),
                "accepted {raw}"
            );
        }
    }

    #[test]
    fn a_cleared_preference_is_explicit_on_the_wire() {
        let request = SetKeyboardPreference {
            request_id: [1; 16],
            epoch: [2; 16],
            profile_id: DesktopProfileId::from_bytes([3; 16]),
            expected: ProfileVersion::Current {
                revision: 1,
                etag: [4; 32],
            },
            keyboard: None,
        };
        let wire = serde_json::to_value(&request).unwrap();
        assert!(wire["keyboard"].is_null());
        assert_eq!(
            serde_json::from_value::<SetKeyboardPreference>(wire.clone()).unwrap(),
            request
        );
        let mut unknown = wire;
        unknown["repeat_rate"] = serde_json::json!(25);
        assert!(serde_json::from_value::<SetKeyboardPreference>(unknown).is_err());
    }
}
