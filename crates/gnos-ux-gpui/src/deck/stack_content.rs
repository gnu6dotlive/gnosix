//! DECK-02A: what the AppStack holds, laid out (A01–A04).
//!
//! - **Tabs** (A01): All, then the categories that hold an application, in
//!   a fixed order. A category is the first of an entry's freedesktop
//!   categories that maps to one; an entry with none is Other.
//! - **Sections** (A01): with an empty search, All shows one row of the
//!   applications used most (favourites, then launches), then every
//!   application A–Z under letter headings; a category shows its own A–Z.
//!   Consecutive letters share a heading ("A–G") until they fill a row, so
//!   a sparse letter never leaves a row with one tile.
//! - **The search fit** (A02): while searching there are no headings and
//!   the grid takes only as many columns as there are results, so the
//!   envelope holds exactly the results.
//! - **Chips** (A03): the search modes by name, laid out in lines that wrap
//!   to the width they are given.
//! - **Marked letters** (A02): the letters of a name the query matched.
//!
//! Everything here is pure: rows in, rects out, relative to the content's
//! own origin.

use super::stack::{AppRow, LaunchFrequency, TILE, TILE_GAP, TILE_HEIGHT};
use blobin_ui_core::layout::Rect;

/// A letter heading's height, and the gap under it (Agnosix: 11 px
/// semibold label, 4 px under it).
pub const HEADING: f32 = 14.0;
const HEADING_GAP: f32 = 4.0;
/// Between two sections.
const SECTION_GAP: f32 = 6.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AppCategory {
    Internet,
    Development,
    Media,
    System,
}

impl AppCategory {
    /// Agnosix M6: v2's four suits, in their rail order (♦ ♠ ♥ ♣).
    pub const ALL: [AppCategory; 4] = [
        AppCategory::Internet,
        AppCategory::Development,
        AppCategory::Media,
        AppCategory::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Internet => gnos_i18n::t("Internet"),
            Self::Development => gnos_i18n::t("Development"),
            Self::Media => gnos_i18n::t("Multimedia"),
            Self::System => gnos_i18n::t("System"),
        }
    }

    /// A fixed ASCII slug for receipts, whatever the language (F1).
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Internet => "internet",
            Self::Development => "development",
            Self::Media => "media",
            Self::System => "system",
        }
    }

    /// The first of an entry's freedesktop categories that names a suit;
    /// everything else falls under System (V-008: four suits, not nine
    /// freedesktop buckets). Games and graphics are Multimedia (♥), Office
    /// and utilities System (♣).
    pub fn of(categories: &[String]) -> Self {
        categories
            .iter()
            .find_map(|c| match c.as_str() {
                "Network" | "WebBrowser" | "Email" | "Chat" | "InstantMessaging" => {
                    Some(Self::Internet)
                }
                "Development" | "IDE" | "Debugger" => Some(Self::Development),
                "AudioVideo" | "Audio" | "Video" | "Music" | "Player" | "Graphics"
                | "Photography" | "2DGraphics" | "3DGraphics" | "RasterGraphics"
                | "VectorGraphics" | "Game" => Some(Self::Media),
                "System" | "Settings" | "TerminalEmulator" | "Monitor" | "FileManager"
                | "Office" | "WordProcessor" | "Spreadsheet" | "Presentation" | "Calendar"
                | "Utility" | "Accessories" | "TextEditor" | "Archiving" | "Calculator"
                | "Clock" => Some(Self::System),
                _ => None,
            })
            .unwrap_or(Self::System)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StackTab {
    #[default]
    All,
    Category(AppCategory),
    /// V-008: the macros' rubric (★ Jokers), always last. Gnosix has no
    /// macro authority yet: the entry stays present and empty (documented
    /// fallback), and no joker row is produced.
    Jokers,
}

impl StackTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => gnos_i18n::t("All"),
            Self::Category(c) => c.label(),
            Self::Jokers => gnos_i18n::t("Jokers"),
        }
    }

    /// A fixed ASCII slug for receipts, whatever the language (F1: the
    /// translated label's lowercase used to stand here).
    pub const fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Category(c) => c.slug(),
            Self::Jokers => "jokers",
        }
    }

    /// Every scope, All first, the four suits, then ★ Jokers.
    pub const SCOPES: [StackTab; 6] = [
        StackTab::All,
        StackTab::Category(AppCategory::Internet),
        StackTab::Category(AppCategory::Development),
        StackTab::Category(AppCategory::Media),
        StackTab::Category(AppCategory::System),
        StackTab::Jokers,
    ];

    /// This scope's place in `SCOPES`.
    pub fn index(self) -> usize {
        Self::SCOPES.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// APPSTACK-UX-02 (01A): one entry of the AppStack's rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailEntry {
    pub scope: StackTab,
    /// The results in this scope while searching; none while browsing.
    pub count: Option<usize>,
    /// An entry with no result while searching cannot be chosen.
    pub enabled: bool,
}

/// All, then the catalogue's categories in their order; while searching
/// (`results`), each with its count of results.
pub fn rail_entries(catalogue: &[AppCategory], results: Option<&[AppRow]>) -> Vec<RailEntry> {
    let scopes = std::iter::once(StackTab::All)
        .chain(
            AppCategory::ALL
                .into_iter()
                .filter(|c| catalogue.contains(c))
                .map(StackTab::Category),
        )
        // K1: « ★ Jokers » is always last, empty while no macro authority
        // feeds a joker row.
        .chain(std::iter::once(StackTab::Jokers));
    scopes
        .map(|scope| {
            let count = results.map(|rows| match scope {
                StackTab::All => rows.iter().filter(|r| r.joker.is_none()).count(),
                StackTab::Category(c) => rows
                    .iter()
                    .filter(|r| r.joker.is_none() && AppCategory::of(&r.categories) == c)
                    .count(),
                StackTab::Jokers => rows.iter().filter(|r| r.joker.is_some()).count(),
            });
            RailEntry {
                scope,
                count,
                enabled: scope == StackTab::All || count.is_none_or(|n| n > 0),
            }
        })
        .collect()
}

/// APPSTACK-UX-02 (01A): why the AppStack shows no tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackEmpty {
    /// The catalogue holds no application.
    NoApplications,
    /// The query matched nothing.
    NoResults,
    /// The query matched nothing in the chosen category.
    NoResultsIn(AppCategory),
    /// « ★ Jokers » with no macro authority (V-008 fallback).
    NoMacros,
    /// `@` and a token that names no mode: nothing is searched.
    UnknownMode,
}

impl StackEmpty {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::NoApplications => "no_applications",
            Self::NoResults => "no_results",
            Self::NoResultsIn(_) => "no_results_in",
            Self::NoMacros => "no_macros",
            Self::UnknownMode => "unknown_mode",
        }
    }
}

/// One laid-out item of the content.
#[derive(Clone, Debug, PartialEq)]
pub enum Laid {
    Heading {
        label: String,
        rect: Rect,
    },
    /// `row` indexes the rows given to `lay_out`.
    Tile {
        row: usize,
        rect: Rect,
    },
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ContentLayout {
    pub items: Vec<Laid>,
    /// The grid's columns (fewer than the room allows while searching).
    pub columns: usize,
    /// The whole content's height (it scrolls inside the viewport).
    pub height: f32,
    /// The tiles in reading order: indices into `items`.
    pub tiles: Vec<usize>,
}

impl ContentLayout {
    pub fn tile(&self, n: usize) -> Option<(usize, Rect)> {
        match self.items.get(*self.tiles.get(n)?)? {
            Laid::Tile { row, rect } => Some((*row, *rect)),
            Laid::Heading { .. } => None,
        }
    }

    /// The tile nearest in x on the visual row before (`-1`) or after
    /// (`+1`) the tile `n`'s; `n` itself at either end.
    pub fn vertical(&self, n: usize, direction: i32) -> usize {
        let Some((_, here)) = self.tile(n) else {
            return n;
        };
        let rows: Vec<(usize, Rect)> = (0..self.tiles.len())
            .filter_map(|i| self.tile(i).map(|(_, r)| (i, r)))
            .collect();
        let next_y = rows
            .iter()
            .map(|(_, r)| r.y)
            .filter(|y| {
                if direction < 0 {
                    *y < here.y - 0.5
                } else {
                    *y > here.y + 0.5
                }
            })
            .fold(None::<f32>, |best, y| match best {
                None => Some(y),
                Some(b) if (direction < 0 && y > b) || (direction > 0 && y < b) => Some(y),
                Some(b) => Some(b),
            });
        let Some(y) = next_y else {
            return n;
        };
        rows.iter()
            .filter(|(_, r)| (r.y - y).abs() < 0.5)
            .min_by(|(_, a), (_, b)| (a.x - here.x).abs().total_cmp(&(b.x - here.x).abs()))
            .map_or(n, |(i, _)| *i)
    }
}

/// The section key of a name: its first letter, upper-cased, or `#`.
fn initial(name: &str) -> String {
    match name.chars().find(|c| c.is_alphanumeric()) {
        Some(c) if c.is_alphabetic() => c.to_uppercase().collect(),
        _ => "#".to_owned(),
    }
}

/// A heading for the initials `first` to `last`.
fn range(first: &str, last: &str) -> String {
    if first == last {
        first.to_owned()
    } else {
        format!("{first}–{last}")
    }
}

/// Lay the content out for `columns` columns of tiles (A01, A02).
pub fn lay_out(
    rows: &[AppRow],
    frequency: &LaunchFrequency,
    tab: StackTab,
    searching: bool,
    columns: usize,
) -> ContentLayout {
    let columns = columns.max(1);
    let pitch_x = TILE + TILE_GAP;
    let pitch_y = TILE_HEIGHT + TILE_GAP;
    let mut layout = ContentLayout::default();
    let mut y = 0.0_f32;
    let place_tiles = |layout: &mut ContentLayout, indices: &[usize], y: &mut f32, cols: usize| {
        for (k, &row) in indices.iter().enumerate() {
            let rect = Rect::new(
                (k % cols) as f32 * pitch_x,
                *y + (k / cols) as f32 * pitch_y,
                TILE,
                TILE_HEIGHT,
            );
            layout.tiles.push(layout.items.len());
            layout.items.push(Laid::Tile { row, rect });
        }
        if !indices.is_empty() {
            *y += indices.len().div_ceil(cols) as f32 * pitch_y - TILE_GAP;
        }
    };
    if searching {
        // A02: the search's own order, as many columns as results.
        // APPSTACK-UX-02 (01A): a scope other than All keeps its category's
        // results, still in the search's order.
        let indices: Vec<usize> = (0..rows.len())
            .filter(|&i| match tab {
                StackTab::All => rows[i].joker.is_none(),
                StackTab::Category(c) => {
                    rows[i].joker.is_none() && AppCategory::of(&rows[i].categories) == c
                }
                StackTab::Jokers => rows[i].joker.is_some(),
            })
            .collect();
        let rows_len = indices.len();
        let cols = columns.min(rows_len).max(1);
        layout.columns = cols;
        place_tiles(&mut layout, &indices, &mut y, cols);
        layout.height = y.max(0.0);
        return layout;
    }
    layout.columns = columns;
    let in_tab: Vec<usize> = (0..rows.len())
        .filter(|&i| match tab {
            StackTab::All => rows[i].joker.is_none(),
            StackTab::Category(c) => {
                rows[i].joker.is_none() && AppCategory::of(&rows[i].categories) == c
            }
            StackTab::Jokers => rows[i].joker.is_some(),
        })
        .collect();
    if tab == StackTab::Jokers {
        // K2 (V-008): the Jokers rubric is the table's order, no letter
        // headings; searching keeps the scene's score order.
        place_tiles(&mut layout, &in_tab, &mut y, columns);
        layout.height = y.max(0.0);
        return layout;
    }
    let mut sections: Vec<(String, Vec<usize>)> = Vec::new();
    if tab == StackTab::All {
        let mut frequent: Vec<usize> = in_tab
            .iter()
            .copied()
            .filter(|&i| rows[i].favourite || frequency.get(&rows[i].entry) > 0)
            .collect();
        frequent.sort_by(|&a, &b| {
            rows[b]
                .favourite
                .cmp(&rows[a].favourite)
                .then_with(|| {
                    frequency
                        .get(&rows[b].entry)
                        .cmp(&frequency.get(&rows[a].entry))
                })
                .then_with(|| {
                    rows[a]
                        .name
                        .to_lowercase()
                        .cmp(&rows[b].name.to_lowercase())
                })
        });
        frequent.truncate(columns);
        if !frequent.is_empty() {
            sections.push(("Frequent".to_owned(), frequent));
        }
    }
    let mut alphabetical = in_tab;
    alphabetical.sort_by(|&a, &b| {
        rows[a]
            .name
            .to_lowercase()
            .cmp(&rows[b].name.to_lowercase())
    });
    // One group per initial, then consecutive initials merged until they
    // fill a row ("A–G").
    let mut letters: Vec<(String, Vec<usize>)> = Vec::new();
    for i in alphabetical {
        let key = initial(&rows[i].name);
        match letters.last_mut() {
            Some((label, members)) if *label == key => members.push(i),
            _ => letters.push((key, vec![i])),
        }
    }
    let mut group: Option<(String, String, Vec<usize>)> = None;
    for (letter, members) in letters {
        let (first, _, mut acc) =
            group
                .take()
                .unwrap_or((letter.clone(), letter.clone(), Vec::new()));
        acc.extend(members);
        if acc.len() >= columns {
            sections.push((range(&first, &letter), acc));
        } else {
            group = Some((first, letter, acc));
        }
    }
    if let Some((first, last, acc)) = group {
        sections.push((range(&first, &last), acc));
    }
    let width = columns as f32 * pitch_x - TILE_GAP;
    for (n, (label, members)) in sections.iter().enumerate() {
        if n > 0 {
            y += SECTION_GAP;
        }
        layout.items.push(Laid::Heading {
            label: label.clone(),
            rect: Rect::new(0.0, y, width, HEADING),
        });
        y += HEADING + HEADING_GAP;
        place_tiles(&mut layout, members, &mut y, columns);
    }
    layout.height = y.max(0.0);
    layout
}

/// The characters of `name` the query matched (A02): each query character,
/// in order, at its first case-insensitive occurrence after the previous
/// one. Empty when the query does not match in order.
pub fn marked(name: &str, query: &str) -> Vec<usize> {
    let chars: Vec<char> = name.chars().collect();
    let mut out = Vec::new();
    let mut from = 0;
    for q in query.chars().filter(|c| !c.is_whitespace()) {
        let q = q.to_lowercase().collect::<String>();
        let Some(i) =
            (from..chars.len()).find(|&i| chars[i].to_lowercase().collect::<String>() == q)
        else {
            return Vec::new();
        };
        out.push(i);
        from = i + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gnosix_application_catalog::DesktopEntryId;

    fn row(id: &str, name: &str, categories: &[&str]) -> AppRow {
        AppRow {
            entry: DesktopEntryId::parse(format!("{id}.desktop")).unwrap(),
            generation: gnosix_application_catalog::ApplicationCatalog::empty()
                .generation()
                .clone(),
            name: name.to_owned(),
            detail: String::new(),
            icon: None,
            favourite: false,
            categories: categories.iter().map(|c| (*c).to_owned()).collect(),
            running: false,
            pinned: false,
            joker: None,
        }
    }

    fn sample() -> Vec<AppRow> {
        vec![
            row("files", "Files", &["System", "FileManager"]),
            row("firefox", "Firefox", &["Network", "WebBrowser"]),
            row("gimp", "GIMP", &["Graphics"]),
            row("geany", "Geany", &["Development", "IDE"]),
            row("calc", "Calculator", &["Utility", "Calculator"]),
            row("x", "xterm", &["System", "TerminalEmulator"]),
            row("odd", "2048", &[]),
        ]
    }

    #[test]
    fn categories_map_and_the_rail_lists_only_what_holds_an_application() {
        assert_eq!(AppCategory::of(&["Network".into()]), AppCategory::Internet);
        assert_eq!(
            AppCategory::of(&["GTK".into(), "Graphics".into()]),
            AppCategory::Media
        );
        assert_eq!(AppCategory::of(&["Game".into()]), AppCategory::Media);
        assert_eq!(AppCategory::of(&["Office".into()]), AppCategory::System);
        assert_eq!(AppCategory::of(&[]), AppCategory::System);
        // APPSTACK-UX-02: the rail lists the catalogue's categories.
        let catalogue: Vec<AppCategory> = sample()
            .iter()
            .map(|r| AppCategory::of(&r.categories))
            .collect();
        let labels: Vec<_> = rail_entries(&catalogue, None)
            .iter()
            .map(|e| e.scope.label())
            .collect();
        assert_eq!(
            labels,
            [
                "All",
                "Internet",
                "Development",
                "Multimedia",
                "System",
                "Jokers"
            ]
        );
    }

    #[test]
    fn all_shows_the_frequent_row_then_letters_and_a_category_its_own() {
        let rows = sample();
        let mut frequency = LaunchFrequency::default();
        frequency.record(&rows[2].entry);
        frequency.record(&rows[2].entry);
        frequency.record(&rows[1].entry);
        let all = lay_out(&rows, &frequency, StackTab::All, false, 6);
        let headings: Vec<_> = all
            .items
            .iter()
            .filter_map(|i| match i {
                Laid::Heading { label, .. } => Some(label.as_str()),
                _ => None,
            })
            .collect();
        // #, C, F (2) and G (2) fill a row of six; X is left.
        assert_eq!(headings, ["Frequent", "#–G", "X"]);
        // The frequent row: GIMP (2 launches) then Firefox.
        assert_eq!(all.tile(0).unwrap().0, 2);
        assert_eq!(all.tile(1).unwrap().0, 1);
        // Every application once A–Z after it, so seven plus two tiles.
        assert_eq!(all.tiles.len(), 9);
        let system = lay_out(
            &rows,
            &frequency,
            StackTab::Category(AppCategory::System),
            false,
            6,
        );
        let names: Vec<_> = (0..system.tiles.len())
            .map(|n| rows[system.tile(n).unwrap().0].name.as_str())
            .collect();
        assert_eq!(names, ["2048", "Calculator", "Files", "xterm"]);
        // Headings and tiles never overlap, top to bottom.
        let mut last = -1.0;
        for item in &all.items {
            let r = match item {
                Laid::Heading { rect, .. } | Laid::Tile { rect, .. } => *rect,
            };
            assert!(r.y + 0.1 >= last || r.x > 0.0);
            last = r.y;
        }
        assert!(all.height > 6.0 * HEADING);
    }

    #[test]
    fn a_search_fits_its_results_without_headings() {
        let rows = sample();
        let two = lay_out(
            &rows[..2],
            &LaunchFrequency::default(),
            StackTab::All,
            true,
            6,
        );
        assert_eq!(two.columns, 2);
        assert!(two.items.iter().all(|i| matches!(i, Laid::Tile { .. })));
        assert_eq!(two.height, TILE_HEIGHT);
        let seven = lay_out(&rows, &LaunchFrequency::default(), StackTab::All, true, 6);
        assert_eq!(seven.columns, 6);
        assert_eq!(seven.height, 2.0 * TILE_HEIGHT + TILE_GAP);
    }

    #[test]
    fn the_cursor_moves_by_visual_rows_across_headings() {
        let rows = sample();
        let all = lay_out(&rows, &LaunchFrequency::default(), StackTab::All, false, 2);
        // Sections of two columns: #–C (2048, Calculator), F (Files,
        // Firefox), G (Geany, GIMP), X (xterm). Down from either of the
        // first row lands below it.
        assert_eq!(all.vertical(0, 1), 2);
        assert_eq!(all.vertical(1, 1), 3);
        // From Firefox (second column) down to GIMP (second column).
        assert_eq!(all.vertical(3, 1), 5);
        assert_eq!(all.vertical(5, -1), 3);
        assert_eq!(all.vertical(0, -1), 0);
        let last = all.tiles.len() - 1;
        assert_eq!(all.vertical(last, 1), last);
    }

    #[test]
    fn marked_letters_follow_the_query_in_order() {
        assert_eq!(marked("Gamma Terminal", "term"), vec![6, 7, 8, 9]);
        assert_eq!(marked("Firefox", "ffx"), vec![0, 4, 6]);
        assert!(marked("Files", "xf").is_empty());
        assert!(marked("Files", "").is_empty());
    }

    #[test]
    fn slugs_are_fixed_ascii_whatever_the_language() {
        let slugs: Vec<&str> = StackTab::SCOPES.iter().map(|s| s.slug()).collect();
        assert_eq!(
            slugs.join(" "),
            "all internet development media system jokers"
        );
        assert!(
            slugs
                .iter()
                .all(|s| s.bytes().all(|b| b.is_ascii_lowercase()))
        );
        for (i, scope) in StackTab::SCOPES.iter().enumerate() {
            assert_eq!(scope.index(), i);
        }
    }

    #[test]
    fn the_rail_lists_all_then_the_catalogue_s_categories_in_order() {
        use AppCategory::*;
        let entries = rail_entries(&[System, Internet, Media, Internet], None);
        let scopes: Vec<&str> = entries.iter().map(|e| e.scope.slug()).collect();
        assert_eq!(scopes, ["all", "internet", "media", "system", "jokers"]);
        assert!(entries.iter().all(|e| e.count.is_none() && e.enabled));
        let alone = rail_entries(&[], None);
        assert_eq!(alone.len(), 2);
        assert_eq!(alone[0].scope, StackTab::All);
        assert_eq!(alone[1].scope, StackTab::Jokers);
    }

    #[test]
    fn during_a_query_the_rail_counts_results_and_dims_empty_entries() {
        use AppCategory::*;
        let results = [
            row("a", "A", &["Network"]),
            row("b", "B", &["Network"]),
            row("c", "C", &["System"]),
        ];
        let entries = rail_entries(&[Internet, Media, System], Some(&results));
        let seen: Vec<(&str, Option<usize>, bool)> = entries
            .iter()
            .map(|e| (e.scope.slug(), e.count, e.enabled))
            .collect();
        assert_eq!(
            seen,
            [
                ("all", Some(3), true),
                ("internet", Some(2), true),
                ("media", Some(0), false),
                ("system", Some(1), true),
                ("jokers", Some(0), false),
            ]
        );
    }

    #[test]
    fn a_search_narrowed_to_a_category_keeps_its_results_in_search_order() {
        let rows = [
            row("b", "B", &["Network"]),
            row("a", "A", &["Graphics"]),
            row("c", "C", &["Network"]),
        ];
        let frequency = LaunchFrequency::default();
        let internet = lay_out(
            &rows,
            &frequency,
            StackTab::Category(AppCategory::Internet),
            true,
            6,
        );
        let tiles: Vec<usize> = internet
            .tiles
            .iter()
            .filter_map(|&i| match &internet.items[i] {
                Laid::Tile { row, .. } => Some(*row),
                Laid::Heading { .. } => None,
            })
            .collect();
        assert_eq!(tiles, [0, 2]);
        assert_eq!(internet.columns, 2);
        assert!(
            internet
                .items
                .iter()
                .all(|item| matches!(item, Laid::Tile { .. }))
        );
        let all = lay_out(&rows, &frequency, StackTab::All, true, 6);
        assert_eq!(all.tiles.len(), 3);
    }

    #[test]
    fn the_empty_kinds_have_their_slugs() {
        assert_eq!(StackEmpty::NoApplications.slug(), "no_applications");
        assert_eq!(StackEmpty::NoResults.slug(), "no_results");
        assert_eq!(
            StackEmpty::NoResultsIn(AppCategory::Media).slug(),
            "no_results_in"
        );
        assert_eq!(StackEmpty::NoMacros.slug(), "no_macros");
        assert_eq!(StackEmpty::UnknownMode.slug(), "unknown_mode");
    }

    #[test]
    fn jokers_is_always_last_and_selectable_empty() {
        use AppCategory::*;
        let entries = rail_entries(&[System, Internet], None);
        assert_eq!(
            entries.iter().map(|e| e.scope.slug()).collect::<Vec<_>>(),
            ["all", "internet", "system", "jokers"]
        );
        // No macro authority: the Jokers scope lays out no tile, and the
        // panel says why (documented fallback).
        let empty = lay_out(
            &sample(),
            &LaunchFrequency::default(),
            StackTab::Jokers,
            false,
            6,
        );
        assert!(empty.tiles.is_empty());
        let rendered = vec![row("mail", "Mail", &["Network"])];
        let entries = rail_entries(&[Internet], Some(&rendered));
        assert_eq!(entries.last().unwrap().scope, StackTab::Jokers);
        assert_eq!(entries.last().unwrap().count, Some(0));
        assert!(!entries.last().unwrap().enabled);
        assert_eq!(StackTab::Jokers.label(), "Jokers");
    }

    fn joker(id: &'static str, name: &str) -> AppRow {
        let mut row = row(&id.replace('.', "-"), name, &[]);
        row.joker = Some(id);
        row
    }

    #[test]
    fn jokers_are_counted_in_the_star_scope_and_never_in_all_or_a_suit() {
        use AppCategory::*;
        let rows = vec![
            row("mail", "Mail", &["Network"]),
            row("term", "Terminal", &["System"]),
            joker("macro.focus-mode", "Focus mode"),
            joker("macro.morning", "Morning"),
        ];
        let entries = rail_entries(&[Internet, System], Some(&rows));
        let seen: Vec<(&str, Option<usize>, bool)> = entries
            .iter()
            .map(|e| (e.scope.slug(), e.count, e.enabled))
            .collect();
        assert_eq!(
            seen,
            [
                ("all", Some(2), true),
                ("internet", Some(1), true),
                ("system", Some(1), true),
                ("jokers", Some(2), true),
            ]
        );
        let all = lay_out(&rows, &LaunchFrequency::default(), StackTab::All, false, 6);
        let names = |layout: &ContentLayout| -> Vec<String> {
            layout
                .tiles
                .iter()
                .filter_map(|&i| match &layout.items[i] {
                    Laid::Tile { row, .. } => Some(rows[*row].name.clone()),
                    Laid::Heading { .. } => None,
                })
                .collect()
        };
        assert_eq!(names(&all), ["Mail", "Terminal"]);
        let jokers = lay_out(
            &rows,
            &LaunchFrequency::default(),
            StackTab::Jokers,
            false,
            6,
        );
        assert_eq!(names(&jokers), ["Focus mode", "Morning"]);
        assert!(jokers.items.iter().all(|i| matches!(i, Laid::Tile { .. })));
    }
}
