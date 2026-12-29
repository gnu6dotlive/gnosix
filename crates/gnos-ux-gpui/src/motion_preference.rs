#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MotionPreference {
    #[default]
    NoPreference,
    Reduce,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct MotionPreferenceState {
    cli_override: bool,
    system: MotionPreference,
    durable: MotionPreference,
}

impl MotionPreference {
    pub(super) fn from_portal_setting(version: Option<u32>, value: Option<u32>) -> Self {
        if !version.is_some_and(|version| version >= 2) {
            return Self::NoPreference;
        }
        match value {
            Some(1) => Self::Reduce,
            _ => Self::NoPreference,
        }
    }

    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::NoPreference => "no_preference",
            Self::Reduce => "reduce",
        }
    }

    pub(super) const fn as_system_observation(self) -> Option<bool> {
        match self {
            Self::NoPreference => None,
            Self::Reduce => Some(true),
        }
    }

    /// ADR-003: the profile's durable choice. No override follows the system.
    #[cfg(feature = "r12-production-client")]
    pub(super) fn from_durable(
        preference: Option<in_gnu_os_desktop_profiles::ReducedMotionPreference>,
    ) -> Self {
        match preference {
            Some(in_gnu_os_desktop_profiles::ReducedMotionPreference::Reduce) => Self::Reduce,
            _ => Self::NoPreference,
        }
    }
}

impl MotionPreferenceState {
    pub(super) fn new(cli_override: bool) -> Self {
        Self {
            cli_override,
            system: MotionPreference::NoPreference,
            durable: MotionPreference::NoPreference,
        }
    }

    pub(super) fn effective_reduced_motion(self) -> bool {
        self.cli_override
            || match self.durable {
                MotionPreference::Reduce => true,
                MotionPreference::NoPreference => self.system == MotionPreference::Reduce,
            }
    }

    pub(super) fn update_system(&mut self, preference: MotionPreference) -> bool {
        let was_reduced = self.effective_reduced_motion();
        self.system = preference;
        was_reduced != self.effective_reduced_motion()
    }

    /// ADR-003: the profile's durable choice. Returns whether the effective
    /// state changed. A durable `Reduce` overrides the system; clearing it
    /// hands the decision back to the system reading.
    #[cfg(feature = "r12-production-client")]
    pub(super) fn update_durable(&mut self, preference: MotionPreference) -> bool {
        let was_reduced = self.effective_reduced_motion();
        self.durable = preference;
        was_reduced != self.effective_reduced_motion()
    }

    #[cfg(feature = "r12-production-client")]
    pub(super) fn durable(self) -> MotionPreference {
        self.durable
    }

    pub(super) fn cli_override_enabled(self) -> bool {
        self.cli_override
    }
}

#[cfg(test)]
mod tests {
    use super::{MotionPreference, MotionPreferenceState};
    use crate::product_scene::reactive_motion_needs_frame;

    #[test]
    fn portal_values_follow_reduced_motion_setting_contract() {
        assert_eq!(
            MotionPreference::from_portal_setting(None, Some(1)),
            MotionPreference::NoPreference
        );
        assert_eq!(
            MotionPreference::from_portal_setting(Some(1), Some(1)),
            MotionPreference::NoPreference
        );
        assert_eq!(
            MotionPreference::from_portal_setting(Some(2), None),
            MotionPreference::NoPreference
        );
        assert_eq!(
            MotionPreference::from_portal_setting(Some(2), Some(0)),
            MotionPreference::NoPreference
        );
        assert_eq!(
            MotionPreference::from_portal_setting(Some(2), Some(1)),
            MotionPreference::Reduce
        );
        assert_eq!(
            MotionPreference::from_portal_setting(Some(2), Some(7)),
            MotionPreference::NoPreference
        );
    }

    #[test]
    fn command_line_override_wins_over_live_system_changes() {
        let mut state = MotionPreferenceState::new(true);
        assert!(state.effective_reduced_motion());
        state.update_system(MotionPreference::NoPreference);
        assert!(state.effective_reduced_motion());
        state.update_system(MotionPreference::Reduce);
        assert!(state.effective_reduced_motion());
    }

    #[test]
    fn live_system_preference_changes_effective_state_only_when_needed() {
        let mut state = MotionPreferenceState::new(false);
        assert!(!state.effective_reduced_motion());
        assert!(state.update_system(MotionPreference::Reduce));
        assert!(state.effective_reduced_motion());
        assert!(!state.update_system(MotionPreference::Reduce));
        assert!(state.update_system(MotionPreference::NoPreference));
        assert!(!state.effective_reduced_motion());
    }

    #[cfg(feature = "r12-production-client")]
    #[test]
    fn a_durable_reduce_overrides_the_system_and_clearing_returns_to_it() {
        let mut state = MotionPreferenceState::new(false);
        state.update_system(MotionPreference::NoPreference);
        assert!(!state.effective_reduced_motion());
        assert!(state.update_durable(MotionPreference::Reduce));
        assert!(state.effective_reduced_motion());
        state.update_system(MotionPreference::Reduce);
        assert!(!state.update_durable(MotionPreference::Reduce));
        assert!(state.effective_reduced_motion());
        state.update_system(MotionPreference::NoPreference);
        assert!(state.effective_reduced_motion());
        assert!(state.update_durable(MotionPreference::NoPreference));
        assert!(!state.effective_reduced_motion());
        let mut cli = MotionPreferenceState::new(true);
        assert!(!cli.update_durable(MotionPreference::Reduce));
        assert!(cli.effective_reduced_motion());
        assert!(!cli.update_durable(MotionPreference::NoPreference));
        assert!(cli.effective_reduced_motion());
    }

    #[cfg(feature = "r12-production-client")]
    #[test]
    fn durable_preferences_map_reduce_and_follow_system() {
        use in_gnu_os_desktop_profiles::ReducedMotionPreference as Durable;
        assert_eq!(
            MotionPreference::from_durable(None),
            MotionPreference::NoPreference
        );
        assert_eq!(
            MotionPreference::from_durable(Some(Durable::FollowSystem)),
            MotionPreference::NoPreference
        );
        assert_eq!(
            MotionPreference::from_durable(Some(Durable::Reduce)),
            MotionPreference::Reduce
        );
    }

    #[test]
    fn system_reduced_motion_resolves_endpoint_without_arming_motion_frames() {
        let mut state = MotionPreferenceState::new(false);
        assert!(state.update_system(MotionPreference::Reduce));
        assert!(state.effective_reduced_motion());
        assert!(!reactive_motion_needs_frame(
            None,
            true,
            state.effective_reduced_motion()
        ));
    }
}
