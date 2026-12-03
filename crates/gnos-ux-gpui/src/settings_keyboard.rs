//! GNOSIX-INPUT-02 (Settings): the keyboard layout, as Settings shows and
//! picks it. Pure: the scene reads the `xkb` rules list and talks to the
//! profile authority; this module only holds the picker and its words.
//!
//! The list is every layout and variant `xkb` describes, filtered as the
//! user types. A pick is not validated here: the profile authority checks
//! that it compiles before it keeps it, and its answer is what Settings shows.

use in_gnu_os_desktop_profiles::KeyboardPreference;
use in_gnu_os_settings_core::{KeyboardLayoutChoice, filter_keyboard_choices};

/// The most choices the open picker lists at once.
pub const SHOWN_CHOICES: usize = 12;

/// The most characters a search holds.
const MAX_QUERY: usize = 48;

/// What the Language & input page shows of the keyboard layout.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardFacts {
    /// This build can write the profile (the profile client is compiled in).
    pub writable: bool,
    /// The durable preference is being read, or a write is in flight.
    pub busy: bool,
    /// What the profile holds: `None` while it is unknown (unread, or the
    /// authority is unavailable); `Some(None)` when it holds no layout.
    pub current: Option<Option<String>>,
    /// The last write's outcome, in the user's words.
    pub status: Option<String>,
    pub picker: Option<KeyboardPickerFacts>,
}

impl KeyboardFacts {
    /// Nothing known and nothing writable (a `static`'s initial value).
    pub const NONE: Self = Self {
        writable: false,
        busy: false,
        current: None,
        status: None,
        picker: None,
    };
}

/// The open picker: the search as typed, the choices it shows (label, and
/// whether it is exactly the profile's layout), how many more match, and why
/// the list could not be read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardPickerFacts {
    pub query: String,
    pub shown: Vec<(String, bool)>,
    pub more: usize,
    pub error: Option<String>,
}

/// The picker while it is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardPicker {
    pub query: String,
    /// Every choice `xkb` describes, or why its list could not be read.
    choices: Result<Vec<KeyboardLayoutChoice>, String>,
}

impl KeyboardPicker {
    /// Open on the rules list's text, or the reason it could not be read.
    /// A list that cannot be read is said; no other list stands in for it.
    pub fn open(rules: Result<String, String>) -> Self {
        let choices = rules.and_then(|text| {
            let choices = in_gnu_os_settings_core::parse_xkb_rules_list(&text);
            if choices.is_empty() {
                Err("no layout in the xkb rules list".into())
            } else {
                Ok(choices)
            }
        });
        Self {
            query: String::new(),
            choices,
        }
    }

    /// Add typed text to the search. Control characters are not text.
    pub fn type_text(&mut self, text: &str) {
        for ch in text.chars().filter(|c| !c.is_control()) {
            if self.query.chars().count() >= MAX_QUERY {
                break;
            }
            self.query.push(ch);
        }
    }

    pub fn backspace(&mut self) {
        self.query.pop();
    }

    /// The choices the search matches, in the list's order.
    fn matching(&self) -> Vec<&KeyboardLayoutChoice> {
        match &self.choices {
            Ok(choices) => filter_keyboard_choices(choices, &self.query),
            Err(_) => Vec::new(),
        }
    }

    /// The choice shown at `index`, if one is.
    pub fn shown(&self, index: usize) -> Option<&KeyboardLayoutChoice> {
        self.matching().into_iter().take(SHOWN_CHOICES).nth(index)
    }

    /// The catalogue's words for a preference, when it lists exactly it.
    pub fn describe(&self, preference: &KeyboardPreference) -> Option<&str> {
        self.choices
            .as_ref()
            .ok()?
            .iter()
            .find(|choice| choice.is(preference))
            .map(|choice| choice.description.as_str())
    }

    pub fn facts(&self, current: Option<&KeyboardPreference>) -> KeyboardPickerFacts {
        let matching = self.matching();
        KeyboardPickerFacts {
            query: self.query.clone(),
            shown: matching
                .iter()
                .take(SHOWN_CHOICES)
                .map(|choice| {
                    (
                        choice_label(choice),
                        current.is_some_and(|current| choice.is(current)),
                    )
                })
                .collect(),
            more: matching.len().saturating_sub(SHOWN_CHOICES),
            error: self.choices.as_ref().err().cloned(),
        }
    }
}

/// `French (Canada, legacy) · ca fr-legacy`.
pub fn choice_label(choice: &KeyboardLayoutChoice) -> String {
    match &choice.variant {
        Some(variant) => format!("{} · {} {variant}", choice.description, choice.layout),
        None => format!("{} · {}", choice.description, choice.layout),
    }
}

/// A preference in the user's words: the catalogue's description when it
/// lists exactly this layout and variant, else its codes (`ca fr`, which
/// `xkb` compiles as the layout's default section but does not list), then
/// its options.
pub fn preference_label(preference: &KeyboardPreference, description: Option<&str>) -> String {
    let codes = match &preference.variant {
        Some(variant) => format!("{} {}", preference.layout.as_str(), variant.as_str()),
        None => preference.layout.as_str().to_owned(),
    };
    let mut label = match description {
        Some(description) => format!("{description} · {codes}"),
        None => codes,
    };
    if !preference.options.is_empty() {
        label.push_str(&format!(" + {}", preference.options.join(", ")));
    }
    label
}

/// The words for one write's outcome, from the authority's receipt.
#[cfg(feature = "r12-production-client")]
pub fn status_text(result: &gnos_ux_profile_client::KeyboardApplyResult) -> String {
    use gnos_i18n::{t, tf};
    use gnos_ux_profile_client::{BarApplyState, KeyboardProjectionOutcome as Outcome};
    let compositor = result.receipt.as_ref().and_then(|r| r.compositor.as_ref());
    match (result.state, compositor) {
        (BarApplyState::Applied, Some(Outcome::Applied { .. })) => {
            t("Saved and applied to the keyboard.").into()
        }
        (BarApplyState::Applied, Some(Outcome::Unchanged { .. })) => {
            t("Saved; the keyboard already used it.").into()
        }
        (BarApplyState::Applied, Some(Outcome::NoPreference)) => {
            t("Cleared; the compositor keeps the layout it has.").into()
        }
        (BarApplyState::Applied, Some(Outcome::Refused { reason })) => tf(
            "Saved, but not applied now: {reason}. It applies at the next start.",
            &[("reason", reason)],
        ),
        (BarApplyState::Applied, None) => t("Saved.").into(),
        (BarApplyState::Failed, Some(Outcome::Refused { reason })) => tf(
            "Refused: {reason}. Nothing was saved.",
            &[("reason", reason)],
        ),
        (BarApplyState::Failed, _) => t("The profile authority refused the change.").into(),
        (BarApplyState::Conflict, _) => {
            t("The profile changed meanwhile; it has been read again.").into()
        }
        (BarApplyState::Unavailable, _) => t("The profile authority is not available.").into(),
        (BarApplyState::CommittedUnconfirmed, _) => {
            t("Saved, but reading it back did not confirm it.").into()
        }
        (BarApplyState::OutcomeUnknown, _) => {
            t("The outcome is unknown; read the profile again before trying again.").into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = "\
! layout
  us              English (US)
  ca              French (Canada)

! variant
  fr-legacy       ca: French (Canada, legacy)
  eng             ca: English (Canada)
";

    fn picker() -> KeyboardPicker {
        KeyboardPicker::open(Ok(RULES.into()))
    }
    fn pref(layout: &str, variant: Option<&str>) -> KeyboardPreference {
        KeyboardPreference::parse(layout, variant, Vec::<String>::new()).unwrap()
    }

    #[test]
    fn the_search_narrows_the_list_and_marks_only_the_exact_current_layout() {
        let mut picker = picker();
        let current = pref("ca", Some("fr-legacy"));
        let all = picker.facts(Some(&current));
        assert_eq!(all.shown.len(), 4);
        assert_eq!(all.shown.iter().filter(|(_, current)| *current).count(), 1);
        picker.type_text("Canada leg");
        let facts = picker.facts(Some(&current));
        assert_eq!(
            facts.shown,
            vec![("French (Canada, legacy) · ca fr-legacy".to_owned(), true)]
        );
        assert_eq!(
            picker.shown(0).unwrap().variant.as_deref(),
            Some("fr-legacy")
        );
        assert!(picker.shown(1).is_none());
        picker.backspace();
        picker.backspace();
        picker.backspace();
        assert_eq!(picker.query, "Canada ");
        assert_eq!(picker.facts(None).shown.len(), 3);
    }

    #[test]
    fn a_long_list_shows_a_bounded_page_and_says_how_many_more_match() {
        let rules: String = std::iter::once("! layout\n".to_owned())
            .chain((0..20).map(|i| format!("  l{i}   Layout {i}\n")))
            .collect();
        let picker = KeyboardPicker::open(Ok(rules));
        let facts = picker.facts(None);
        assert_eq!(facts.shown.len(), SHOWN_CHOICES);
        assert_eq!(facts.more, 20 - SHOWN_CHOICES);
        assert!(picker.shown(SHOWN_CHOICES).is_none());
    }

    #[test]
    fn an_unreadable_or_empty_list_is_said_and_nothing_stands_in_for_it() {
        for picker in [
            KeyboardPicker::open(Err("No such file".into())),
            KeyboardPicker::open(Ok(String::new())),
        ] {
            let facts = picker.facts(None);
            assert!(facts.shown.is_empty());
            assert!(facts.error.is_some());
            assert!(picker.shown(0).is_none());
        }
    }

    #[test]
    fn typing_keeps_text_only_and_is_bounded() {
        let mut picker = picker();
        picker.type_text("ca\u{7}\n");
        assert_eq!(picker.query, "ca");
        picker.type_text(&"x".repeat(200));
        assert_eq!(picker.query.chars().count(), MAX_QUERY);
    }

    #[test]
    fn a_preference_reads_as_the_catalogue_says_or_as_its_codes() {
        let picker = picker();
        let legacy = pref("ca", Some("fr-legacy"));
        assert_eq!(
            preference_label(&legacy, picker.describe(&legacy)),
            "French (Canada, legacy) · ca fr-legacy"
        );
        // `ca fr` is xkb's default section of `ca`: compiled, never listed.
        let ca_fr = KeyboardPreference::parse("ca", Some("fr"), ["caps:escape"]).unwrap();
        assert_eq!(picker.describe(&ca_fr), None);
        assert_eq!(preference_label(&ca_fr, None), "ca fr + caps:escape");
    }
}

#[cfg(all(test, feature = "r12-production-client"))]
mod status_tests {
    use super::status_text;
    use gnos_ux_profile_client::{
        BarApplyState, BarWriteCode, BarWriteReceipt, KeyboardApplyResult,
        KeyboardProjectionOutcome as Outcome, KeyboardWriteReceipt,
    };

    fn result(state: BarApplyState, compositor: Option<Outcome>) -> KeyboardApplyResult {
        KeyboardApplyResult {
            state,
            receipt: Some(KeyboardWriteReceipt {
                write: BarWriteReceipt {
                    request_id: [1; 16],
                    code: BarWriteCode::Applied,
                    version: None,
                },
                compositor,
            }),
            projection: None,
        }
    }

    #[test]
    fn only_a_compositor_that_applied_or_held_it_reads_as_in_use() {
        let applied = Outcome::Applied {
            layout: "ca".into(),
            variant: "fr".into(),
            options: String::new(),
            prior_layout: "us".into(),
            prior_variant: String::new(),
            prior_options: String::new(),
        };
        assert_eq!(
            status_text(&result(BarApplyState::Applied, Some(applied))),
            "Saved and applied to the keyboard."
        );
        let not_now = status_text(&result(
            BarApplyState::Applied,
            Some(Outcome::Refused {
                reason: "no HYPRLAND_INSTANCE_SIGNATURE".into(),
            }),
        ));
        assert!(
            not_now.starts_with("Saved, but not applied now"),
            "{not_now}"
        );
        assert!(not_now.contains("HYPRLAND_INSTANCE_SIGNATURE"));
    }

    #[test]
    fn a_layout_xkb_refuses_says_nothing_was_saved_and_why() {
        let text = status_text(&result(
            BarApplyState::Failed,
            Some(Outcome::Refused {
                reason: "zz does not compile".into(),
            }),
        ));
        assert_eq!(text, "Refused: zz does not compile. Nothing was saved.");
    }

    #[test]
    fn unconfirmed_and_unknown_outcomes_never_read_as_success() {
        for state in [
            BarApplyState::CommittedUnconfirmed,
            BarApplyState::OutcomeUnknown,
            BarApplyState::Conflict,
            BarApplyState::Unavailable,
        ] {
            let text = status_text(&result(state, None));
            assert!(!text.contains("applied to the keyboard"), "{text}");
            assert_ne!(text, "Saved.");
        }
    }
}
