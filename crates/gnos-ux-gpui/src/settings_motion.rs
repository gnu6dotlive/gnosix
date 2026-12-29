//! ADR-003 (Settings): reduced motion, as the profile holds it. Pure: the
//! profile authority owns the durable preference and the shell decides how
//! motion follows it; this module holds the facts and the words.

use in_gnu_os_desktop_profiles::ReducedMotionPreference;

/// What the Appearance page shows of the reduced-motion preference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MotionFacts {
    /// This build can write the profile (the profile client is compiled in).
    pub writable: bool,
    /// The durable preference is being read, or a write is in flight.
    pub busy: bool,
    /// What the profile holds: `None` while unknown (unread, or the
    /// authority is unavailable); `FollowSystem` is the absence of a durable
    /// override.
    pub current: Option<ReducedMotionPreference>,
    /// The last write's outcome, in the user's words.
    pub status: Option<String>,
}

impl MotionFacts {
    /// Nothing known and nothing writable (a `static`'s initial value).
    pub const NONE: Self = Self {
        writable: false,
        busy: false,
        current: None,
        status: None,
    };
}

/// The words for one write's outcome, from the authority's receipt.
#[cfg(feature = "r12-production-client")]
pub fn status_text(result: &gnos_ux_profile_client::ReducedMotionApplyResult) -> String {
    use gnos_i18n::t;
    use gnos_ux_profile_client::BarApplyState;
    match result.state {
        BarApplyState::Applied => t("Saved.").into(),
        BarApplyState::Conflict => {
            t("The profile changed meanwhile; it has been read again.").into()
        }
        BarApplyState::Unavailable => t("The profile authority is not available.").into(),
        BarApplyState::Failed => t("The profile authority refused the change.").into(),
        BarApplyState::CommittedUnconfirmed => {
            t("Saved, but reading it back did not confirm it.").into()
        }
        BarApplyState::OutcomeUnknown => {
            t("The outcome is unknown; read the profile again before trying again.").into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MotionFacts;

    #[test]
    fn nothing_known_is_neither_writable_nor_busy() {
        let none = MotionFacts::NONE;
        assert!(!none.writable);
        assert!(!none.busy);
        assert_eq!(none.current, None);
        assert_eq!(none.status, None);
        assert_eq!(none, MotionFacts::default());
    }
}
