//! APPSTACK-UX-02 (01A): the search field read as one intent, and the
//! modes proposed on `@`.
//!
//! Operator decision (2026-11-12): the search modes are hidden and proposed
//! when the user types `@`. The field is read in one place: browsing (empty),
//! proposing (`@` and a token, no space yet), searching (a query, with or
//! without a recognised prefix), or an unknown mode (`@` and a token that
//! names no mode, then a space). An unknown mode searches nothing: no guess.
//!
//! Pure: no field, no painting.

use crate::product_application_search::{ApplicationSearchMode, ApplicationSearchQuery};

/// The modes' names as the proposal shows them, in U02's order.
#[rustfmt::skip]
pub const MODE_LABELS: [(ApplicationSearchMode, &str); 9] = [
    (ApplicationSearchMode::Name, "Name"), // i18n
    (ApplicationSearchMode::Categories, "Category"), // i18n
    (ApplicationSearchMode::Keywords, "Keywords"), // i18n
    (ApplicationSearchMode::Description, "Description"), // i18n
    (ApplicationSearchMode::Exec, "Command"), // i18n
    (ApplicationSearchMode::TerminalOnly, "Terminal"), // i18n
    (ApplicationSearchMode::StartupClass, "Window class"), // i18n
    (ApplicationSearchMode::GenericName, "Generic name"), // i18n
    (ApplicationSearchMode::Id, "Identifier"), // i18n
];

/// A mode's label, translated.
pub fn mode_label(mode: ApplicationSearchMode) -> &'static str {
    MODE_LABELS
        .iter()
        .find(|(m, _)| *m == mode)
        .map_or("", |(_, label)| gnos_i18n::t(label))
}

/// The shortcut shown at the right of a proposed mode, if any: the
/// default mode (Name) has none, the others show `@` and their letter.
pub fn mode_shortcut(mode: ApplicationSearchMode) -> Option<String> {
    (mode != ApplicationSearchMode::Name).then(|| format!("@{}", mode.letter()))
}

/// What the field holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldIntent {
    /// Nothing typed.
    Browse,
    /// `@` and a token being typed: the modes are proposed.
    Proposing { token: String },
    /// A query, in a mode.
    Search(ApplicationSearchQuery),
    /// `@` and a token that names no mode, then a space.
    UnknownMode,
}

impl FieldIntent {
    pub fn of(text: &str) -> Self {
        let trimmed = text.trim_start();
        if trimmed.trim().is_empty() {
            return Self::Browse;
        }
        if let Some(after) = trimmed.strip_prefix('@') {
            return match after.split_once(' ') {
                None => Self::Proposing {
                    token: after.to_owned(),
                },
                Some((token, _)) => {
                    let mut letters = token.chars();
                    match (letters.next(), letters.next()) {
                        (Some(letter), None)
                            if ApplicationSearchMode::from_letter(letter).is_some() =>
                        {
                            Self::Search(ApplicationSearchQuery::parse(text))
                        }
                        _ => Self::UnknownMode,
                    }
                }
            };
        }
        Self::Search(ApplicationSearchQuery::parse(text))
    }

    /// The query to run: the empty query while browsing or proposing
    /// (nothing new is searched), none for an unknown mode.
    pub fn search(&self) -> Option<ApplicationSearchQuery> {
        match self {
            Self::Browse | Self::Proposing { .. } => Some(ApplicationSearchQuery::parse("")),
            Self::Search(query) => Some(query.clone()),
            Self::UnknownMode => None,
        }
    }

    /// Whether the field holds a query (the AppStack shows results).
    pub fn is_query(&self) -> bool {
        matches!(self, Self::Search(_) | Self::UnknownMode)
    }
}

/// The modes proposed for a token: the mode its letter names first, then
/// those whose label begins with it, in U02's order.
pub fn propose(token: &str) -> Vec<ApplicationSearchMode> {
    let token = token.to_lowercase();
    if token.is_empty() {
        return ApplicationSearchMode::ALL.to_vec();
    }
    let mut chars = token.chars();
    let mut out = Vec::new();
    if let (Some(letter), None) = (chars.next(), chars.next())
        && let Some(mode) = ApplicationSearchMode::from_letter(letter)
    {
        out.push(mode);
    }
    for mode in ApplicationSearchMode::ALL {
        if !out.contains(&mode) && mode_label(mode).to_lowercase().starts_with(&token) {
            out.push(mode);
        }
    }
    out
}

/// An edit of the field from the proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldEdit {
    /// A mode chosen: its prefix written.
    Mode(ApplicationSearchMode),
    /// Escape while proposing: the `@…` token removed.
    DropToken,
}

/// The field's text after an edit.
pub fn apply(text: &str, edit: FieldEdit) -> String {
    let proposing = matches!(FieldIntent::of(text), FieldIntent::Proposing { .. });
    match edit {
        FieldEdit::Mode(mode) if proposing => mode.prefix().unwrap_or("").to_owned(),
        FieldEdit::Mode(mode) => ApplicationSearchQuery::with_mode(text, mode),
        FieldEdit::DropToken if proposing => String::new(),
        FieldEdit::DropToken => text.to_owned(),
    }
}

/// How a mode was chosen, or the token dropped (receipts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeVia {
    Enter,
    Tab,
    Pointer,
    Escape,
}

impl ModeVia {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Enter => "enter",
            Self::Tab => "tab",
            Self::Pointer => "pointer",
            Self::Escape => "escape",
        }
    }
}

/// Why a choice was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeRefusal {
    /// The token names no mode: nothing to write, nothing searched.
    UnknownMode,
}

impl ModeRefusal {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::UnknownMode => "unknown_mode",
        }
    }
}

impl FieldIntent {
    /// The receipt's spelling.
    pub const fn slug(&self) -> &'static str {
        match self {
            Self::Browse => "browse",
            Self::Proposing { .. } => "proposing",
            Self::Search(_) => "search",
            Self::UnknownMode => "unknown_mode",
        }
    }
}

pub use crate::product_application_search::{FieldRun, field_runs};

#[cfg(test)]
mod tests {
    use super::*;
    use ApplicationSearchMode::*;

    #[test]
    fn the_field_says_what_it_holds() {
        for text in ["", "   "] {
            assert_eq!(FieldIntent::of(text), FieldIntent::Browse);
        }
        for (text, token) in [("@", ""), ("@c", "c"), ("@cat", "cat"), ("  @c", "c")] {
            assert_eq!(
                FieldIntent::of(text),
                FieldIntent::Proposing {
                    token: token.to_owned()
                },
                "{text}"
            );
        }
        let search = |text: &str| match FieldIntent::of(text) {
            FieldIntent::Search(q) => Some((q.mode, q.text)),
            _ => None,
        };
        assert_eq!(search("@c "), Some((Categories, String::new())));
        assert_eq!(search("@c gimp"), Some((Categories, "gimp".to_owned())));
        assert_eq!(search("gimp"), Some((Name, "gimp".to_owned())));
        assert_eq!(search("gi@mp"), Some((Name, "gi@mp".to_owned())));
        for text in ["@z gimp", "@ x"] {
            assert_eq!(FieldIntent::of(text), FieldIntent::UnknownMode, "{text}");
        }
    }

    #[test]
    fn proposing_searches_nothing_new_and_an_unknown_mode_searches_nothing() {
        let empty = Some(ApplicationSearchQuery::parse(""));
        assert_eq!(FieldIntent::of("").search(), empty);
        assert_eq!(FieldIntent::of("@c").search(), empty);
        assert_eq!(
            FieldIntent::of("gimp").search(),
            Some(ApplicationSearchQuery::parse("gimp"))
        );
        assert_eq!(FieldIntent::of("@z gimp").search(), None);
        assert!(!FieldIntent::of("").is_query());
        assert!(!FieldIntent::of("@c").is_query());
        for text in ["@t ", "gimp", "@z gimp"] {
            assert!(FieldIntent::of(text).is_query(), "{text}");
        }
    }

    #[test]
    fn only_non_default_modes_show_their_at_shortcut() {
        assert_eq!(mode_shortcut(Name), None);
        assert_eq!(mode_shortcut(Categories).as_deref(), Some("@c"));
        assert_eq!(mode_shortcut(StartupClass).as_deref(), Some("@w"));
        assert!(
            ApplicationSearchMode::ALL
                .iter()
                .all(|m| *m != Name || mode_shortcut(*m).is_none())
        );
    }

    #[test]
    fn a_bare_at_proposes_the_nine_modes_name_first() {
        assert_eq!(propose(""), ApplicationSearchMode::ALL.to_vec());
        assert_eq!(propose("")[0], Name);
    }

    #[test]
    fn a_token_puts_its_letter_first_then_the_labels_it_begins() {
        assert_eq!(propose("c"), vec![Categories, Exec]);
        assert_eq!(propose("k"), vec![Keywords]);
        assert_eq!(propose("ter"), vec![TerminalOnly]);
        assert_eq!(propose("WIN"), vec![StartupClass]);
        assert!(propose("zz").is_empty());
    }

    #[test]
    fn a_choice_rewrites_the_token_and_escape_drops_it() {
        assert_eq!(apply("@", FieldEdit::Mode(Categories)), "@c ");
        assert_eq!(apply("@ca", FieldEdit::Mode(Categories)), "@c ");
        assert_eq!(apply("@k", FieldEdit::Mode(Name)), "");
        assert_eq!(apply("@c gimp", FieldEdit::Mode(Keywords)), "@k gimp");
        assert_eq!(apply("@zz", FieldEdit::DropToken), "");
        assert_eq!(apply("gimp", FieldEdit::DropToken), "gimp");
    }

    #[test]
    fn the_field_colours_only_a_recognised_prefix() {
        assert_eq!(
            field_runs("@c gimp", "Search"),
            vec![(0..3, FieldRun::Prefix), (3..7, FieldRun::Text)]
        );
        assert_eq!(field_runs("@zz", "Search"), vec![(0..3, FieldRun::Text)]);
        assert_eq!(
            field_runs("", "Search"),
            vec![(0..6, FieldRun::Placeholder)]
        );
    }
}
