//! Pure application-search index for AppStack.
//!
//! This module may inspect presentation metadata from the XDG catalogue, but it
//! returns only catalog identity, generation, visible name and preference
//! state. It cannot launch anything and the AppStack view never receives a
//! command-shaped value.

use std::collections::BTreeSet;

use gnosix_application_catalog::{CatalogGeneration, DesktopEntryId};

use crate::product_runtime::ProductInstalledApplicationContent;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplicationSearchMode {
    Name,
    Id,
    Categories,
    Description,
    Exec,
    StartupClass,
    GenericName,
    Keywords,
    TerminalOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationSearchQuery {
    pub mode: ApplicationSearchMode,
    pub text: String,
}

/// APPSTACK-UX-02 (01A): the nine search modes as one table, in the order
/// the operator's AppStack proposes them (U02): the letter that selects each
/// after `@`, a fixed ASCII slug for receipts, and the prefix written in the
/// field (Name, the default, has `@n ` as well but writes none).
impl ApplicationSearchMode {
    pub const ALL: [Self; 9] = [
        Self::Name,
        Self::Categories,
        Self::Keywords,
        Self::Description,
        Self::Exec,
        Self::TerminalOnly,
        Self::StartupClass,
        Self::GenericName,
        Self::Id,
    ];

    pub const fn letter(self) -> char {
        match self {
            Self::Name => 'n',
            Self::Categories => 'c',
            Self::Keywords => 'k',
            Self::Description => 'd',
            Self::Exec => 'e',
            Self::TerminalOnly => 't',
            Self::StartupClass => 'w',
            Self::GenericName => 'g',
            Self::Id => 'i',
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Categories => "categories",
            Self::Keywords => "keywords",
            Self::Description => "description",
            Self::Exec => "exec",
            Self::TerminalOnly => "terminal",
            Self::StartupClass => "window",
            Self::GenericName => "generic",
            Self::Id => "id",
        }
    }

    /// The prefix a choice of this mode writes in the field; none for Name.
    pub const fn prefix(self) -> Option<&'static str> {
        match self {
            Self::Name => None,
            Self::Categories => Some("@c "),
            Self::Keywords => Some("@k "),
            Self::Description => Some("@d "),
            Self::Exec => Some("@e "),
            Self::TerminalOnly => Some("@t "),
            Self::StartupClass => Some("@w "),
            Self::GenericName => Some("@g "),
            Self::Id => Some("@i "),
        }
    }

    pub fn from_letter(letter: char) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.letter() == letter)
    }
}

impl ApplicationSearchQuery {
    pub fn parse(input: &str) -> Self {
        let normalized = input.split_whitespace().collect::<Vec<_>>().join(" ");
        let (mode, text) = ApplicationSearchMode::ALL
            .into_iter()
            .find_map(|mode| {
                let prefix = format!("@{} ", mode.letter());
                // A mode prefix alone (a mode just chosen) is that mode with
                // nothing typed yet.
                if normalized == prefix.trim_end() {
                    return Some((mode, String::new()));
                }
                normalized
                    .strip_prefix(prefix.as_str())
                    .map(|text| (mode, text.to_owned()))
            })
            .unwrap_or((ApplicationSearchMode::Name, normalized.clone()));
        Self { mode, text }
    }

    /// The bytes of a recognised prefix (`@` and a mode's letter, then a
    /// space) in the raw field, leading spaces skipped: what the field
    /// colours.
    pub fn prefix_range(raw: &str) -> Option<std::ops::Range<usize>> {
        let start = raw.len() - raw.trim_start().len();
        let rest = &raw[start..];
        let mut chars = rest.chars();
        if chars.next() != Some('@') {
            return None;
        }
        let letter = chars.next()?;
        ApplicationSearchMode::from_letter(letter)?;
        if chars.next() != Some(' ') {
            return None;
        }
        // `@`, the letter, the space.
        Some(start..start + 1 + letter.len_utf8() + 1)
    }

    /// The field's text with this mode: any former prefix removed, the
    /// mode's own written (none for Name), the rest kept.
    pub fn with_mode(input: &str, mode: ApplicationSearchMode) -> String {
        let trimmed = input.trim_start();
        let bare = match Self::prefix_range(trimmed) {
            Some(range) => &trimmed[range.end..],
            None => trimmed,
        };
        match mode.prefix() {
            Some(prefix) => format!("{prefix}{bare}"),
            None => bare.to_owned(),
        }
    }
}

/// APPSTACK-UX-02 (01C): the field's text as coloured runs: a recognised
/// prefix, the text, or the placeholder when the field is empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldRun {
    Prefix,
    Text,
    Placeholder,
}

/// The runs of `text` (byte ranges); an empty field is one placeholder run
/// over `placeholder`.
pub fn field_runs(text: &str, placeholder: &str) -> Vec<(std::ops::Range<usize>, FieldRun)> {
    if text.is_empty() {
        return vec![(0..placeholder.len(), FieldRun::Placeholder)];
    }
    match ApplicationSearchQuery::prefix_range(text) {
        Some(range) => {
            let mut runs = Vec::new();
            if range.start > 0 {
                runs.push((0..range.start, FieldRun::Text));
            }
            runs.push((range.clone(), FieldRun::Prefix));
            if range.end < text.len() {
                runs.push((range.end..text.len(), FieldRun::Text));
            }
            runs
        }
        None => vec![(0..text.len(), FieldRun::Text)],
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationSearchPreferences {
    pub favourites: BTreeSet<DesktopEntryId>,
    pub hidden: BTreeSet<DesktopEntryId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationSearchHit {
    pub entry: DesktopEntryId,
    pub name: String,
    pub generation: CatalogGeneration,
    pub favourite: bool,
}

pub fn search_installed_applications(
    content: Vec<ProductInstalledApplicationContent>,
    query: &ApplicationSearchQuery,
    preferences: &ApplicationSearchPreferences,
) -> Vec<ApplicationSearchHit> {
    let mut ranked = content
        .into_iter()
        .filter(|item| !preferences.hidden.contains(item.reference.entry()))
        .filter_map(|item| {
            let score = search_score(&item, query)?;
            let favourite = preferences.favourites.contains(item.reference.entry());
            Some((
                ApplicationSearchHit {
                    entry: item.reference.entry().clone(),
                    name: item.name,
                    generation: item.reference.generation().clone(),
                    favourite,
                },
                score,
            ))
        })
        .collect::<Vec<_>>();

    ranked.sort_by(|(left, left_score), (right, right_score)| {
        right
            .favourite
            .cmp(&left.favourite)
            .then_with(|| right_score.cmp(left_score))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.entry.as_str().cmp(right.entry.as_str()))
    });
    ranked.into_iter().map(|(hit, _)| hit).collect()
}

fn search_score(
    item: &ProductInstalledApplicationContent,
    query: &ApplicationSearchQuery,
) -> Option<u32> {
    if query.mode == ApplicationSearchMode::TerminalOnly && !item.terminal {
        return None;
    }
    if query.text.is_empty() {
        return Some(0);
    }

    let name = || fuzzy_score(&item.name, &query.text);
    match query.mode {
        ApplicationSearchMode::Name | ApplicationSearchMode::TerminalOnly => name(),
        ApplicationSearchMode::Id => specialized_score(
            [Some(item.reference.entry().as_str())],
            &item.name,
            &query.text,
        ),
        ApplicationSearchMode::Categories => specialized_score(
            item.categories.iter().map(String::as_str).map(Some),
            &item.name,
            &query.text,
        ),
        ApplicationSearchMode::Description => {
            specialized_score([item.comment.as_deref()], &item.name, &query.text)
        }
        ApplicationSearchMode::Exec => {
            specialized_score([item.exec_search_text.as_deref()], &item.name, &query.text)
        }
        ApplicationSearchMode::StartupClass => {
            specialized_score([item.startup_wm_class.as_deref()], &item.name, &query.text)
        }
        ApplicationSearchMode::GenericName => {
            specialized_score([item.generic_name.as_deref()], &item.name, &query.text)
        }
        ApplicationSearchMode::Keywords => specialized_score(
            item.keywords.iter().map(String::as_str).map(Some),
            &item.name,
            &query.text,
        ),
    }
}

fn specialized_score<'a>(
    primary: impl IntoIterator<Item = Option<&'a str>>,
    name: &str,
    query: &str,
) -> Option<u32> {
    let primary = primary
        .into_iter()
        .flatten()
        .filter_map(|value| fuzzy_score(value, query))
        .max();
    let name = fuzzy_score(name, query);
    match (primary, name) {
        (Some(primary), Some(name)) => Some(primary.saturating_mul(10).saturating_add(name)),
        (Some(primary), None) => Some(primary.saturating_mul(10)),
        (None, name) => name,
    }
}

pub(crate) fn fuzzy_score(candidate: &str, query: &str) -> Option<u32> {
    let candidate = candidate.to_lowercase();
    let terms = query
        .to_lowercase()
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return Some(0);
    }
    let mut total = 0_u32;
    for term in terms {
        total = total.saturating_add(fuzzy_term_score(&candidate, &term)?);
    }
    Some(total)
}

fn fuzzy_term_score(candidate: &str, term: &str) -> Option<u32> {
    if candidate == term {
        return Some(10_000);
    }
    if candidate.starts_with(term) {
        return Some(9_000_u32.saturating_sub((candidate.len() - term.len()) as u32));
    }
    if let Some(position) = candidate.find(term) {
        return Some(
            8_000_u32
                .saturating_sub(position as u32 * 10)
                .saturating_sub((candidate.len() - term.len()) as u32),
        );
    }

    let haystack = candidate.chars().collect::<Vec<_>>();
    let needle = term.chars().collect::<Vec<_>>();
    let mut cursor = 0_usize;
    let mut first = None;
    let mut last = 0_usize;
    for wanted in &needle {
        let relative = haystack[cursor..]
            .iter()
            .position(|candidate| candidate == wanted)?;
        let found = cursor + relative;
        first.get_or_insert(found);
        last = found;
        cursor = found + 1;
    }
    let span = last.saturating_sub(first.unwrap_or(0)).saturating_add(1);
    let gaps = span.saturating_sub(needle.len());
    Some(
        5_000_u32
            .saturating_sub(gaps as u32 * 10)
            .saturating_sub(first.unwrap_or(0) as u32),
    )
}

#[cfg(test)]
mod prefix_tests {
    use super::*;

    #[test]
    fn a_mode_prefix_alone_selects_the_mode() {
        let q = ApplicationSearchQuery::parse("@c ");
        assert_eq!(
            (q.mode, q.text.as_str()),
            (ApplicationSearchMode::Categories, "")
        );
        let q = ApplicationSearchQuery::parse("@c graphics");
        assert_eq!(
            (q.mode, q.text.as_str()),
            (ApplicationSearchMode::Categories, "graphics")
        );
        let q = ApplicationSearchQuery::parse("@cx");
        assert_eq!(q.mode, ApplicationSearchMode::Name);
    }

    #[test]
    fn the_name_prefix_is_the_default_mode() {
        for (raw, text) in [("@n ", ""), ("@n fire", "fire"), ("fire", "fire")] {
            let q = ApplicationSearchQuery::parse(raw);
            assert_eq!(
                (q.mode, q.text.as_str()),
                (ApplicationSearchMode::Name, text)
            );
        }
    }

    #[test]
    fn every_mode_has_one_letter_and_one_prefix() {
        let letters: BTreeSet<char> = ApplicationSearchMode::ALL
            .iter()
            .map(|m| m.letter())
            .collect();
        assert_eq!(letters.len(), 9);
        for mode in ApplicationSearchMode::ALL {
            let q = ApplicationSearchQuery::parse(&format!("@{} x", mode.letter()));
            assert_eq!((q.mode, q.text.as_str()), (mode, "x"));
            assert_eq!(
                ApplicationSearchMode::from_letter(mode.letter()),
                Some(mode)
            );
        }
        assert_eq!(ApplicationSearchMode::from_letter('z'), None);
    }

    #[test]
    fn with_mode_swaps_any_prefix_and_keeps_the_text() {
        use ApplicationSearchMode::*;
        assert_eq!(
            ApplicationSearchQuery::with_mode("term", TerminalOnly),
            "@t term"
        );
        assert_eq!(
            ApplicationSearchQuery::with_mode("@t term", Keywords),
            "@k term"
        );
        assert_eq!(ApplicationSearchQuery::with_mode("@k term", Name), "term");
        assert_eq!(
            ApplicationSearchQuery::with_mode("@n term", Categories),
            "@c term"
        );
    }

    #[test]
    fn a_recognised_prefix_has_a_range() {
        assert_eq!(ApplicationSearchQuery::prefix_range("@c gimp"), Some(0..3));
        assert_eq!(ApplicationSearchQuery::prefix_range("  @k x"), Some(2..5));
        assert_eq!(ApplicationSearchQuery::prefix_range("@c "), Some(0..3));
        for raw in ["@cx", "@z x", "gimp", "@"] {
            assert_eq!(ApplicationSearchQuery::prefix_range(raw), None, "{raw}");
        }
    }
}
