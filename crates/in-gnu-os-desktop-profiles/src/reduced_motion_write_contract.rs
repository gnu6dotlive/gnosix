//! Fixed reduced-motion protocol data for the profile authority. No store
//! paths, no writer capabilities, no renderer access: the shell reads the
//! profile and decides how motion follows it.
use crate::{BarWriteReceipt, DesktopProfileId, ProfileVersion, ReducedMotionPreference};
use serde::{Deserialize, Serialize};

/// The selected profile's durable reduced-motion preference, at an exact version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReducedMotionProfileSnapshot {
    pub epoch: [u8; 16],
    pub profile_id: DesktopProfileId,
    pub version: ProfileVersion,
    /// `None`: no durable override; the system's and the command line's keep
    /// their say.
    pub reduced_motion: Option<ReducedMotionPreference>,
}

/// The only reduced-motion mutation input: `None` clears the durable override.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetReducedMotionPreference {
    pub request_id: [u8; 16],
    pub epoch: [u8; 16],
    pub profile_id: DesktopProfileId,
    pub expected: ProfileVersion,
    pub reduced_motion: Option<ReducedMotionPreference>,
}

/// The receipt of one reduced-motion write: the durable write, with the same
/// codes and CAS semantics as the Bar.
pub type ReducedMotionWriteReceipt = BarWriteReceipt;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reduced_motion_wire_is_closed_and_explicit() {
        let request = SetReducedMotionPreference {
            request_id: [1; 16],
            epoch: [2; 16],
            profile_id: DesktopProfileId::from_bytes([3; 16]),
            expected: ProfileVersion::Current {
                revision: 1,
                etag: [4; 32],
            },
            reduced_motion: Some(ReducedMotionPreference::Reduce),
        };
        let wire = serde_json::to_value(&request).unwrap();
        assert_eq!(wire["reduced_motion"], "reduce");
        assert_eq!(
            serde_json::from_value::<SetReducedMotionPreference>(wire.clone()).unwrap(),
            request
        );
        let cleared = SetReducedMotionPreference {
            reduced_motion: None,
            ..request
        };
        let cleared_wire = serde_json::to_value(&cleared).unwrap();
        assert!(cleared_wire["reduced_motion"].is_null());
        let mut unknown = wire;
        unknown["colour_scheme"] = serde_json::json!("dark");
        assert!(serde_json::from_value::<SetReducedMotionPreference>(unknown).is_err());
    }
}
