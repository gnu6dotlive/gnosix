//! DECK-01C: the AppStack in the Deck (D02, D03, D05, D07).
//!
//! The AppStack is no longer a drawer: the Deck itself widens and extrudes a
//! grid of appcards from its far edge, as one material. At phase 0 the
//! envelope is the Deck at rest; at phase 1 it is the Deck row plus the grid
//! above it (below it when the Deck hangs from the top). Its width and its
//! height follow the content on the envelope's second-order response, so a
//! new query reshapes it continuously.
//!
//! - **The control becomes the search field.** The Deck row keeps its cards;
//!   the AppStack control's slot stretches by exactly what the Deck widened,
//!   and the scene puts the search field in it (D07).
//! - **Tiles** (D05) are laid out in reading order, at most six columns and
//!   four rows; more rows scroll. The content rides the envelope's far edge
//!   and is clipped to the part that has extruded, so nothing fades.
//! - **Input** keeps the launcher's grammar (D03): the AppStack control, or a
//!   press on the border under the Deck dragged inward past 50 px, opens it;
//!   Escape, a drag back toward the border, a press outside or a successful
//!   launch closes it. The keyboard moves a 2D cursor; Enter launches.
//!   A press on a tile that travels is a drag of that application
//!   (DECK-01D): the AppStack retracts and the scene carries it to the Deck.
//!
//! - **DECK-02** (A01–A04): tabs (All, then categories), the frequent row
//!   and letter headings with an empty search, a grid that fits the
//!   results while searching, the search modes as chips, and tiles that
//!   show whether an application runs or is pinned (`stack_content`).
//!
//! The host never launches anything. It returns the current tile's catalog
//! identity, and the scene hands that to the typed launch capability, which
//! re-resolves it against the same catalog generation.

#[cfg(test)]
use super::HEIGHT;
use super::stack_content::{
    AppCategory, ContentLayout, Laid, RailEntry, StackEmpty, StackTab, lay_out, marked,
    rail_entries,
};
use super::stack_modes::{FieldEdit, FieldIntent, ModeRefusal, ModeVia, propose};
use crate::product_application_search::{ApplicationSearchMode, ApplicationSearchQuery};
use blobin_ui_core::layout::Rect;
use gnos_ux_surface::grammar::{
    ExtrusionMotion, Follow, HullCommand, Point2, TemporalResponseMode,
};
use gnosix_application_catalog::{CatalogGeneration, DesktopEntryId};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

/// The panel's rectangles for one size (DECK-PANEL-01).
#[derive(Clone, Copy, Debug)]
struct Placed {
    envelope: Rect,
    clip: Rect,
    row: Rect,
    row_shift: f32,
    control: Rect,
}

/// One appcard in the AppStack grid: its box, face and label (Agnosix
/// playing card: face 48 × 67, label 11 px, 6 px gaps).
pub const TILE: f32 = 76.0;
/// The appcard's whole height (face 67 + label line + paddings).
pub const TILE_HEIGHT: f32 = 97.0;
/// The coloured pip inside the ivory face (52 % of the inner face).
pub const TILE_ICON: f32 = 24.0;
pub const TILE_GAP: f32 = 6.0;
pub const TILE_RADIUS: f32 = 6.0;
/// The AppStack's cards do not rise; hover is a hairline and the keyboard
/// draws the ring (Agnosix M6).
pub const TILE_RISE: f32 = 0.0;
/// Inside the floating panel's envelope, around its content.
pub const GRID_PAD: f32 = 14.0;
/// Between the grid and the Deck row (legacy hosted path).
const ROW_GAP: f32 = 6.0;
const MAX_COLUMNS: usize = 6;
/// The grid's viewport holds at most four rows of tiles and two headings;
/// more scrolls (legacy hosted path; the Agnosix panel caps by the safe
/// height instead).
const MAX_CONTENT: f32 =
    4.0 * TILE_HEIGHT + 3.0 * TILE_GAP + 2.0 * (super::stack_content::HEADING + 4.0);
/// Agnosix AppStack panel: padding, radius, header, field and gaps.
pub const PANEL_PAD: f32 = 14.0;
pub const PANEL_RADIUS: f32 = 10.0;
pub const HEADER_H: f32 = 32.0;
pub const HEADER_GAP: f32 = 6.0;
pub const FIELD_H: f32 = 40.0;
pub const FIELD_GAP: f32 = 6.0;
pub const FIELD_RADIUS: f32 = 6.0;
/// APPSTACK-UX-02 (01C): the proposal's rows and gap; the band the
/// grid's viewport keeps clear beside it. The rows fill the panel's
/// content column edge to edge, as in the Agnosix panel.
pub const MODE_ROW: f32 = 32.0;
pub const MODE_GAP: f32 = 2.0;
const MODE_CLEAR: f32 = 8.0;
/// APPSTACK-UX-02: between the rail and the grid's column.
pub const RAIL_GAP: f32 = 10.0;
/// The Agnosix rail: entries 32 px high, 2 px apart, 10 px inset, a
/// 14 px suit column and an 8 px gap to the label.
pub const RAIL_ENTRY: f32 = 32.0;
pub const RAIL_ENTRY_GAP: f32 = 2.0;
pub const RAIL_INSET: f32 = 10.0;
pub const RAIL_SUIT: f32 = 14.0;
pub const RAIL_SUIT_GAP: f32 = 8.0;
/// The search field is never narrower than this once open; the Agnosix
/// panel opens on its field's measured width (288 px inside 14 px pads).
pub const SEARCH_MIN: f32 = 288.0;
/// The "No results" block.
pub const EMPTY_HEIGHT: f32 = 48.0;
/// One line of launch feedback at the grid's far edge.
pub const FEEDBACK_HEIGHT: f32 = 28.0;
const FEEDBACK_GAP: f32 = 8.0;
/// A drag from the border that travels this far inward opens the AppStack;
/// one from inside toward the border closes it.
const OPEN_DRAG: f32 = 50.0;
/// A press that travels further is a drag, never a click.
const PRESS_SLOP: f32 = 6.0;
/// The border strip that opens the AppStack reaches this far past the Deck.
const OPENER_REACH: f32 = 48.0;
const SETTLE_PX: f32 = 0.25;

/// One application, already resolved from the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppRow {
    pub entry: DesktopEntryId,
    pub generation: CatalogGeneration,
    pub name: String,
    /// Comment, else generic name, else name.
    pub detail: String,
    /// Resolved icon file; None paints a letter badge.
    pub icon: Option<PathBuf>,
    pub favourite: bool,
    /// The entry's freedesktop categories (DECK-02, A01).
    pub categories: Vec<String>,
    /// A04: a window of it is open; it is pinned to the Deck.
    pub running: bool,
    pub pinned: bool,
    /// V-008: the macro id when the row is a Joker (`joker:<macro id>`).
    pub joker: Option<&'static str>,
}

/// Successful launches this session, per entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaunchFrequency(BTreeMap<DesktopEntryId, u32>);

impl LaunchFrequency {
    pub fn record(&mut self, entry: &DesktopEntryId) {
        *self.0.entry(entry.clone()).or_default() += 1;
    }

    pub fn get(&self, entry: &DesktopEntryId) -> u32 {
        self.0.get(entry).copied().unwrap_or(0)
    }
}

/// Order search results for display.
///
/// `rows` arrive in search order: favourites, then score, then name. With
/// no query every score ties, so frequency becomes the second key; the sort
/// is stable and keeps the name order inside equal frequencies. With a
/// query, search order stands.
pub fn order_rows(
    mut rows: Vec<AppRow>,
    frequency: &LaunchFrequency,
    query_empty: bool,
) -> Vec<AppRow> {
    if query_empty {
        rows.sort_by(|a, b| {
            b.favourite
                .cmp(&a.favourite)
                .then_with(|| frequency.get(&b.entry).cmp(&frequency.get(&a.entry)))
        });
    }
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackKey {
    Up,
    Down,
    Left,
    Right,
    Tab,
    BackTab,
    PageUp,
    PageDown,
    Enter,
    Escape,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StackOutcome {
    /// The event belonged to the AppStack; stop routing it.
    pub consumed: bool,
    /// Repaint.
    pub changed: bool,
    /// The scene focuses the search field.
    pub opened: bool,
    /// The scene clears the search field.
    pub closed: bool,
    /// Launch this tile through the typed capability.
    pub launch: Option<(DesktopEntryId, CatalogGeneration)>,
    /// V-008: a Joker tile plays this macro (its id in the macro table).
    pub macro_run: Option<&'static str>,
    /// A tile was pulled out of the grid (DECK-01D): the AppStack retracts
    /// and the scene carries this application to the Deck.
    pub drag: Option<AppRow>,
    /// APPSTACK-UX-02 (01C): an edit of the field from the proposal (a mode
    /// chosen, or the `@…` token dropped), and how.
    pub edit: Option<(FieldEdit, ModeVia)>,
    /// A choice refused (an unknown token): nothing written, nothing run.
    pub refused: Option<ModeRefusal>,
    /// APPSTACK-UX-02: the keyboard moved between the grid and the rail.
    pub keys_moved: bool,
    /// A hover-only change: repaint, no receipt.
    pub quiet: bool,
}

/// APPSTACK-UX-02: what holds the AppStack's keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StackKeys {
    #[default]
    Grid,
    Rail,
    /// The proposal is up (`@…`).
    Modes,
}

impl StackKeys {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Rail => "rail",
            Self::Modes => "modes",
        }
    }
}

/// APPSTACK-UX-02 (01C): one row of the proposal as painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModePaint {
    pub mode: ApplicationSearchMode,
    pub rect: Rect,
    pub current: bool,
}

/// The proposal as painted: its sheet beside the field, its rows; with
/// `unknown`, one inert row says no mode matches.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposalFrame {
    pub sheet: Rect,
    pub rows: Vec<ModePaint>,
    pub unknown: Option<Rect>,
}

/// The modes proposed for the token, and the current one.
#[derive(Clone, Debug, PartialEq)]
struct Proposal {
    token: String,
    modes: Vec<ApplicationSearchMode>,
    current: usize,
}

/// APPSTACK-UX-02: what moved the scope (the category the grid shows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeVia {
    Press,
    Keys,
    Search,
    Open,
}

impl ScopeVia {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Press => "press",
            Self::Keys => "keys",
            Self::Search => "search",
            Self::Open => "open",
        }
    }
}

/// APPSTACK-UX-02: why no rail stands (it fails closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailHidden {
    /// The scene has not measured the labels yet.
    Unmeasured,
    /// The catalogue has fewer than one category: only All would remain.
    NoCategories,
    /// Not one column fits beside it.
    Narrow,
}

impl RailHidden {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unmeasured => "unmeasured",
            Self::NoCategories => "no_categories",
            Self::Narrow => "narrow",
        }
    }
}

/// One entry of the rail as painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailPaint {
    pub scope: StackTab,
    pub rect: Rect,
    pub current: bool,
    pub hovered: bool,
    /// The keyboard's ring: the current entry while the rail holds it.
    pub focused: bool,
    pub count: Option<usize>,
    pub enabled: bool,
    pub in_view: bool,
}

/// The rail as painted: its view (entries are clipped to it).
#[derive(Clone, Debug, PartialEq)]
pub struct RailFrame {
    pub view: Rect,
    pub entries: Vec<RailPaint>,
}

/// DECK-PANEL-01: what the Deck's panel holds. The envelope, its extrusion
/// and its motion are one; the content decides its size. Switching content
/// while the panel is out only retargets that size, on the same response:
/// the panel never closes to change what it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PanelContent {
    /// The application grid and its search field (this host's own).
    #[default]
    AppStack,
    /// A content another host lays out and paints in the panel (Settings):
    /// the size it asks for.
    Hosted { width: f32, height: f32 },
}

/// Where the Deck stands, from the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackGeometry {
    pub viewport: (f32, f32),
    pub border: f32,
    /// The Deck at rest (its row), in scene coordinates.
    pub rest: Rect,
    /// The AppStack control's slot at rest.
    pub rest_control: Rect,
    /// The Deck stands on the bottom border; otherwise it hangs from the top.
    pub grows_up: bool,
    /// The horizontal range the envelope stays within.
    pub span: (f32, f32),
    /// How far the envelope may extrude: the y it must not pass.
    pub limit: f32,
    /// DECK-FORM-01D: beside a turned Deck (on a side edge) the panel opens
    /// sideways (true: to the right), extruded from the Deck's side, its
    /// content upright and laid from the top down, its search field on top.
    /// `rest` and `rest_control` are then where the Deck is painted.
    pub beside: Option<bool>,
}

impl StackGeometry {
    fn columns(&self) -> usize {
        let width = self.span.1 - self.span.0 - 2.0 * GRID_PAD;
        let fit = ((width + TILE_GAP) / (TILE + TILE_GAP)).floor();
        (fit.max(1.0) as usize).min(MAX_COLUMNS)
    }

    /// Room between the Deck row and the limit.
    fn room(&self) -> f32 {
        if self.beside.is_some() {
            return (self.viewport.1 - 2.0 * (self.border + 16.0) - crate::deck::height()).max(0.0);
        }
        if self.grows_up {
            self.rest.y - self.limit
        } else {
            self.limit - (self.rest.y + self.rest.height)
        }
        .max(0.0)
    }

    /// The border strip, under (or over) the Deck, that opens the AppStack.
    fn opener(&self) -> Rect {
        let strip = self.border.max(2.0);
        // Beside a turned Deck: the strip along its side edge.
        if let Some(right) = self.beside {
            return Rect::new(
                if right { 0.0 } else { self.viewport.0 - strip },
                self.rest.y - OPENER_REACH,
                strip,
                self.rest.height + 2.0 * OPENER_REACH,
            );
        }
        Rect::new(
            self.rest.x - OPENER_REACH,
            if self.grows_up {
                self.viewport.1 - strip
            } else {
                0.0
            },
            self.rest.width + 2.0 * OPENER_REACH,
            strip,
        )
    }

    /// Travel away from the Deck's border (the opening direction).
    fn inward(&self, from: f32, to: f32) -> f32 {
        if self.grows_up { from - to } else { to - from }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TilePaint {
    pub index: usize,
    pub row: AppRow,
    pub rect: Rect,
    pub current: bool,
    pub hovered: bool,
    /// APPSTACK-UX-02: the keyboard's ring (the current tile while the grid
    /// holds the keyboard).
    pub focused: bool,
    /// The name's characters the query matched (A02).
    pub marked: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StackFrame {
    pub phase: f32,
    /// The one material: the Deck row and the grid it extruded.
    pub envelope: Rect,
    pub radius: f32,
    /// The Deck row inside the envelope (the Deck at rest for the
    /// floating Agnosix panel).
    pub row: Rect,
    /// How far the row's content moved from rest.
    pub row_shift: f32,
    /// The search field's rect (in the Deck row's slot in the legacy
    /// layout, at the top of the Agnosix panel).
    pub control: Rect,
    /// Agnosix panel header and its close button (zero for the legacy
    /// hosted/beside layouts).
    pub header: Rect,
    pub close: Rect,
    /// The extruded part; tiles, feedback and the empty state are clipped
    /// to it.
    pub clip: Rect,
    /// The grid's viewport, riding the envelope's far edge.
    pub grid: Rect,
    pub columns: usize,
    pub feedback: Option<(Rect, String)>,
    pub tiles: Vec<TilePaint>,
    /// APPSTACK-UX-02: why no tile shows, if none does.
    pub empty: Option<StackEmpty>,
    /// DECK-02: the letter headings painted. APPSTACK-UX-02: the rail
    /// replaces the tabs (01B), the proposal the chips (01C).
    pub headings: Vec<(String, Rect)>,
    pub rail: Option<RailFrame>,
    pub rail_hidden: Option<RailHidden>,
    pub keys: StackKeys,
    pub proposal: Option<ProposalFrame>,
    /// DECK-PANEL-01: the content shown, and for a hosted content the box
    /// its host lays out in (inside the clip, padded like the grid).
    pub content: PanelContent,
    pub hosted: Option<Rect>,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    x: f32,
    y: f32,
    tile: Option<usize>,
    moved: bool,
}

pub struct StackHost {
    geometry: Option<StackGeometry>,
    open: bool,
    rows: Vec<AppRow>,
    query: String,
    /// DECK-02: the tab shown and the tabs there are; the search's mode
    /// and text; the content laid out. `current` and `hovered` count tiles
    /// in the layout's reading order.
    tab: StackTab,
    /// APPSTACK-UX-02: the rail's entries (All, then the catalogue's
    /// categories), the categories the scene says the catalogue holds, the
    /// measured labels (none: no rail, fail closed), what holds the
    /// keyboard, the rail's own scroll and hover, and the last scope change
    /// for the scene's receipt.
    rail: Vec<RailEntry>,
    catalogue: Vec<AppCategory>,
    labels: Option<[f32; 6]>,
    keys: StackKeys,
    rail_scroll: f32,
    rail_hovered: Option<usize>,
    scope_event: Option<ScopeVia>,
    /// APPSTACK-UX-02 (01C): the field read as one intent, the proposal
    /// while `@…` is typed, and a press on one of its rows.
    intent: FieldIntent,
    proposal: Option<Proposal>,
    mode_press: Option<usize>,
    mode: ApplicationSearchMode,
    text: String,
    layout: ContentLayout,
    current: Option<usize>,
    scroll: f32,
    hovered: Option<usize>,
    feedback: Option<String>,
    frequency: LaunchFrequency,
    /// The extrusion out of the Deck (envelope grammar).
    motion: ExtrusionMotion,
    /// The open envelope's extra height and width, following the content.
    extra: Follow,
    width: Follow,
    /// Border press waiting to become an opening drag: y.
    opener: Option<f32>,
    press: Option<Press>,
    last_tick: Option<Instant>,
    /// DECK-PANEL-01: what the panel shows.
    content: PanelContent,
    /// DECK-PANEL-01: a switch of content is under way (until the size
    /// settles): the new content is laid out at its final place.
    switching: bool,
    /// Whether keyboard navigation has moved into the grid (the field
    /// holds the keyboard when the AppStack opens, so no tile ring yet).
    grid_ring: bool,
}

impl Default for StackHost {
    fn default() -> Self {
        Self::new()
    }
}

impl StackHost {
    pub fn new() -> Self {
        Self {
            geometry: None,
            open: false,
            rows: Vec::new(),
            query: String::new(),
            tab: StackTab::All,
            rail: vec![RailEntry {
                scope: StackTab::All,
                count: None,
                enabled: true,
            }],
            catalogue: Vec::new(),
            labels: None,
            keys: StackKeys::Grid,
            rail_scroll: 0.0,
            rail_hovered: None,
            scope_event: None,
            intent: FieldIntent::Browse,
            proposal: None,
            mode_press: None,
            mode: ApplicationSearchMode::Name,
            text: String::new(),
            layout: ContentLayout::default(),
            current: None,
            scroll: 0.0,
            hovered: None,
            feedback: None,
            frequency: LaunchFrequency::default(),
            motion: ExtrusionMotion::closed(),
            extra: Follow::at(0.0),
            width: Follow::at(0.0),
            opener: None,
            press: None,
            last_tick: None,
            content: PanelContent::AppStack,
            switching: false,
            grid_ring: false,
        }
    }

    /// Whether the panel has a place (a Deck to extrude from).
    pub fn has_geometry(&self) -> bool {
        self.geometry.is_some()
    }

    /// DECK-PANEL-01: what the panel shows.
    pub fn content(&self) -> PanelContent {
        self.content
    }

    fn hosted(&self) -> Option<(f32, f32)> {
        match self.content {
            PanelContent::AppStack => None,
            PanelContent::Hosted { width, height } => Some((width.max(0.0), height.max(0.0))),
        }
    }

    /// The Agnosix floating panel: the AppStack shown as its own panel
    /// above (or below) an unchanged Deck, rather than the legacy envelope
    /// that widens the Deck row.
    fn panel_mode(&self, g: StackGeometry) -> bool {
        self.hosted().is_none() && g.beside.is_none()
    }

    /// The edge of the Agnosix panel nearest the Deck: its bottom when the
    /// Deck grows up, its top otherwise. It stops 6 px short of the cards'
    /// edge (the mockup's panelPad 14 and SHAPE.margin 6).
    fn panel_edge(&self, g: StackGeometry) -> f32 {
        if g.grows_up {
            g.rest.y + crate::deck::pad() - 6.0
        } else {
            g.rest.y + g.rest.height - crate::deck::pad() + 6.0
        }
    }

    /// The most the panel's content box may be tall before its body
    /// scrolls: 70 % of the output's height (the mockup's deckRoom share),
    /// and never past the output's limit.
    fn panel_content_cap(&self, g: StackGeometry) -> f32 {
        let hole = (g.viewport.1 - 2.0 * g.border).max(0.0);
        let edge = self.panel_edge(g);
        let vertical = if g.grows_up {
            edge - g.limit
        } else {
            g.limit - edge
        } - 2.0 * PANEL_PAD;
        let safe = 0.7 * hole;
        safe.min(vertical)
            .max(2.0 * PANEL_PAD + HEADER_H + HEADER_GAP + FIELD_H + FIELD_GAP)
    }

    /// The Agnosix panel body's height (the rail and grid viewport); while
    /// a mode is proposed the body is the proposal alone, so the panel
    /// hugs the sheet as the mockup does.
    fn panel_body_height(&self, g: StackGeometry) -> f32 {
        let chrome = HEADER_H + HEADER_GAP + FIELD_H + FIELD_GAP;
        let cap = (self.panel_content_cap(g) - chrome).max(RAIL_ENTRY);
        if self.proposal.is_some() {
            return self.sheet_height().min(cap);
        }
        let natural = if self.layout.tiles.is_empty() {
            EMPTY_HEIGHT
        } else {
            self.layout.height
        };
        let rail = if self.rail_shown(g) {
            self.rail.len() as f32 * RAIL_ENTRY
                + self.rail.len().saturating_sub(1) as f32 * RAIL_ENTRY_GAP
        } else {
            0.0
        };
        let natural = natural.max(rail).max(self.sheet_height());
        natural.min(cap)
    }

    /// DECK-PANEL-01: show this content. Closed, the panel opens on it;
    /// open on another content, it stays out and its size retargets; open
    /// on the same kind of content, only a new size is taken. Returns
    /// `opened` when the AppStack's field is to be focused.
    pub fn show(&mut self, content: PanelContent) -> StackOutcome {
        let was_appstack = self.content == PanelContent::AppStack;
        let changed = self.content != content;
        self.content = content;
        if !self.open {
            let mut outcome = self.open();
            outcome.opened = content == PanelContent::AppStack;
            return outcome;
        }
        let to_appstack = content == PanelContent::AppStack;
        let kind_changed = (content == PanelContent::AppStack) != was_appstack;
        if kind_changed {
            self.switching = true;
        }
        if changed {
            self.press = None;
            // APPSTACK-UX-02 (01C): leaving the AppStack drops the proposal.
            if !to_appstack {
                self.proposal = None;
                self.mode_press = None;
                if self.keys == StackKeys::Modes {
                    self.keys = StackKeys::Grid;
                }
            }
            self.hovered = None;
            if to_appstack && !was_appstack {
                self.feedback = None;
                self.tab = StackTab::All;
                self.keys = StackKeys::Grid;
                self.rail_scroll = 0.0;
                self.rail_hovered = None;
                self.intent = FieldIntent::Browse;
                self.proposal = None;
                self.mode_press = None;
                self.relayout();
                self.current = (!self.layout.tiles.is_empty()).then_some(0);
                self.scroll = 0.0;
            }
        }
        StackOutcome {
            consumed: true,
            changed,
            opened: changed && to_appstack && !was_appstack,
            // Leaving the AppStack for another content: its field is cleared.
            closed: changed && was_appstack && !to_appstack,
            ..Default::default()
        }
    }

    /// DECK-PANEL-01: a module's button. The panel out on this kind of
    /// content goes back in; otherwise it shows it.
    pub fn toggle_content(&mut self, content: PanelContent) -> StackOutcome {
        let same_kind = matches!(
            (self.content, content),
            (PanelContent::AppStack, PanelContent::AppStack)
                | (PanelContent::Hosted { .. }, PanelContent::Hosted { .. })
        );
        if self.open && same_kind {
            self.close()
        } else {
            self.show(content)
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Any part is out of the Deck (open, or still retracting).
    pub fn is_visible(&self) -> bool {
        self.motion.is_visible()
    }

    pub fn frequency(&self) -> &LaunchFrequency {
        &self.frequency
    }

    /// The current tile's index (reading order).
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current(&self) -> Option<&AppRow> {
        self.current
            .and_then(|n| self.layout.tile(n))
            .and_then(|(row, _)| self.rows.get(row))
    }

    /// The tile `n` (reading order)'s application.
    fn tile_row(&self, n: usize) -> Option<&AppRow> {
        self.layout.tile(n).and_then(|(row, _)| self.rows.get(row))
    }

    pub fn columns(&self) -> usize {
        self.layout.columns.max(1)
    }

    pub fn tab(&self) -> StackTab {
        self.tab
    }

    /// APPSTACK-UX-02 (01C): what the field holds.
    pub fn intent(&self) -> &FieldIntent {
        &self.intent
    }

    /// The modes proposed and the current one's index, while `@…`.
    pub fn proposal(&self) -> Option<(&[ApplicationSearchMode], usize)> {
        self.proposal
            .as_ref()
            .map(|p| (p.modes.as_slice(), p.current))
    }

    pub fn mode(&self) -> ApplicationSearchMode {
        self.mode
    }

    /// The bytes of a recognised mode prefix in the field (receipts give
    /// its length, never the text).
    pub fn prefix_len(&self) -> usize {
        ApplicationSearchQuery::prefix_range(&self.query).map_or(0, |r| r.len())
    }

    /// APPSTACK-UX-02: the rail's entries.
    pub fn rail_entries(&self) -> &[RailEntry] {
        &self.rail
    }

    pub fn keys(&self) -> StackKeys {
        self.keys
    }

    /// The categories the catalogue holds (the scene's, all applications,
    /// not only the results). Returns whether it changed.
    pub fn set_catalogue(&mut self, categories: impl IntoIterator<Item = AppCategory>) -> bool {
        let mut catalogue: Vec<AppCategory> = categories.into_iter().collect();
        catalogue.sort();
        catalogue.dedup();
        if catalogue == self.catalogue {
            return false;
        }
        self.catalogue = catalogue;
        self.relayout();
        true
    }

    /// The scopes' labels as the scene measured them, in `StackTab::SCOPES`
    /// order. Returns whether they changed.
    pub fn set_label_widths(&mut self, widths: [f32; 6]) -> bool {
        if self.labels == Some(widths) {
            return false;
        }
        self.labels = Some(widths);
        self.relayout();
        true
    }

    /// The last scope change, once (for the scene's receipt).
    pub fn take_scope_event(&mut self) -> Option<ScopeVia> {
        self.scope_event.take()
    }

    /// APPSTACK-UX-02 (§ 2.5): why no tile shows, if none does.
    fn empty_kind(&self) -> Option<StackEmpty> {
        if !self.layout.tiles.is_empty() {
            return None;
        }
        if self.intent == FieldIntent::UnknownMode {
            return Some(StackEmpty::UnknownMode);
        }
        if self.tab == StackTab::Jokers && !self.searching() {
            return Some(StackEmpty::NoMacros);
        }
        Some(if !self.searching() {
            StackEmpty::NoApplications
        } else {
            match self.tab {
                StackTab::Category(c) if !self.rows.is_empty() => StackEmpty::NoResultsIn(c),
                _ => StackEmpty::NoResults,
            }
        })
    }

    /// The rail's width for the entries it shows (Agnosix: the widest
    /// label, the 14 px suit and 8 px gap, and 10 px inset each side).
    fn rail_width(&self) -> f32 {
        let widths: Vec<f32> = match self.labels {
            Some(labels) => self.rail.iter().map(|e| labels[e.scope.index()]).collect(),
            None => Vec::new(),
        };
        let widest = widths
            .iter()
            .copied()
            .filter(|w| w.is_finite())
            .fold(0.0_f32, f32::max);
        (widest + 2.0 * RAIL_INSET + RAIL_SUIT + RAIL_SUIT_GAP + 2.0).clamp(122.0, 200.0)
    }

    /// Why no rail stands, or `None` when it stands.
    fn rail_hidden(&self, g: StackGeometry) -> Option<RailHidden> {
        if self.labels.is_none() {
            return Some(RailHidden::Unmeasured);
        }
        if self.rail.len() < 2 {
            return Some(RailHidden::NoCategories);
        }
        let room = g.span.1 - g.span.0 - 2.0 * GRID_PAD - self.rail_width() - RAIL_GAP;
        if room < TILE {
            return Some(RailHidden::Narrow);
        }
        None
    }

    fn rail_shown(&self, g: StackGeometry) -> bool {
        self.hosted().is_none() && g.beside.is_none() && self.rail_hidden(g).is_none()
    }

    /// The rail and its gap, when it stands.
    fn rail_band(&self, g: StackGeometry) -> f32 {
        if self.rail_shown(g) {
            self.rail_width() + RAIL_GAP
        } else {
            0.0
        }
    }

    /// The columns that fit beside the rail (it keeps its width; the grid
    /// gives up columns first).
    fn fit_columns(&self, g: StackGeometry) -> usize {
        if !self.rail_shown(g) {
            return g.columns();
        }
        let width = g.span.1 - g.span.0 - 2.0 * GRID_PAD - self.rail_band(g);
        let fit = ((width + TILE_GAP) / (TILE + TILE_GAP)).floor();
        (fit.max(1.0) as usize).min(MAX_COLUMNS)
    }

    /// The scope changes (its first tile current, the grid scrolled home).
    fn set_scope(&mut self, scope: StackTab, via: ScopeVia) -> bool {
        if scope == self.tab {
            return false;
        }
        self.tab = scope;
        self.relayout();
        self.current = (!self.layout.tiles.is_empty()).then_some(0);
        self.scroll = 0.0;
        self.hovered = None;
        self.scope_event = Some(via);
        self.keep_rail_entry_visible();
        true
    }

    fn keep_rail_entry_visible(&mut self) {
        let Some(frame) = self.frame() else {
            return;
        };
        let (Some(rail), Some(i)) = (
            frame.rail,
            self.rail.iter().position(|e| e.scope == self.tab),
        ) else {
            return;
        };
        let layout = crate::panel_rail::lay_out(
            &vec![RAIL_ENTRY; self.rail.len()],
            rail.view,
            self.rail_scroll,
        );
        self.rail_scroll = layout.scroll_to_show(i, self.rail_scroll);
    }

    /// The enabled entry `step` entries away from the current one (or the
    /// first / last with `to_end`).
    fn rail_step(&self, step: i32, to_end: bool) -> Option<StackTab> {
        let enabled: Vec<usize> = (0..self.rail.len())
            .filter(|&i| self.rail[i].enabled)
            .collect();
        if enabled.is_empty() {
            return None;
        }
        if to_end {
            let i = if step < 0 {
                enabled[0]
            } else {
                enabled[enabled.len() - 1]
            };
            return Some(self.rail[i].scope);
        }
        let at = self
            .rail
            .iter()
            .position(|e| e.scope == self.tab)
            .unwrap_or(0);
        let next = if step < 0 {
            enabled.iter().rev().find(|&&i| i < at).copied()
        } else {
            enabled.iter().find(|&&i| i > at).copied()
        }?;
        Some(self.rail[next].scope)
    }

    /// The field holds a query (a search, a mode with no text such as
    /// `@t `, or an unknown mode): the AppStack shows results.
    fn searching(&self) -> bool {
        self.intent.is_query()
    }

    /// Lay the content out again (rows, tab, search or width changed).
    fn relayout(&mut self) {
        let Some(g) = self.geometry else {
            return;
        };
        // APPSTACK-UX-02: the rail's entries come from the catalogue, the
        // counts from the results (never an estimate).
        let searching = self.searching();
        self.rail = rail_entries(&self.catalogue, searching.then_some(self.rows.as_slice()));
        // APPSTACK-UX-02 (01C): an unknown mode searches nothing: no count,
        // nothing to narrow to.
        if self.intent == FieldIntent::UnknownMode {
            for entry in &mut self.rail {
                entry.count = None;
                entry.enabled = entry.scope == StackTab::All;
            }
        }
        if !self.rail.iter().any(|e| e.scope == self.tab) {
            self.tab = StackTab::All;
        }
        let scope = if self.rail_shown(g) {
            self.tab
        } else {
            StackTab::All
        };
        self.layout = lay_out(
            &self.rows,
            &self.frequency,
            scope,
            searching,
            self.fit_columns(g),
        );
        if self.rail_hovered.is_some_and(|h| h >= self.rail.len()) {
            self.rail_hovered = None;
        }
        let n = self.layout.tiles.len();
        if self.current.is_some_and(|c| c >= n) {
            self.current = n.checked_sub(1);
        }
        if self.hovered.is_some_and(|h| h >= n) {
            self.hovered = None;
        }
    }

    fn grid_width(&self) -> f32 {
        let c = self.columns() as f32;
        c * TILE + (c - 1.0) * TILE_GAP
    }

    /// The envelope's width when open: the grid (as wide as the results
    /// while searching, A02), or a search field of at least `SEARCH_MIN`,
    /// whichever is wider, inside the span.
    fn open_width(&self, g: StackGeometry) -> f32 {
        if let Some((width, _)) = self.hosted() {
            return (width + 2.0 * GRID_PAD)
                .max(g.rest.width)
                .min(g.span.1 - g.span.0);
        }
        if self.panel_mode(g) {
            let min = SEARCH_MIN + 2.0 * PANEL_PAD;
            if self.proposal.is_some() {
                return min.min(g.span.1 - g.span.0);
            }
            let grid = self.grid_width() + 2.0 * PANEL_PAD + self.rail_band(g);
            return grid.max(min).min(g.span.1 - g.span.0);
        }
        let grid = self.grid_width() + 2.0 * GRID_PAD + self.rail_band(g);
        let search = if g.beside.is_some() {
            SEARCH_MIN + 2.0 * GRID_PAD
        } else {
            g.rest.width + (SEARCH_MIN - g.rest_control.width).max(0.0)
        };
        grid.max(search).max(g.rest.width).min(g.span.1 - g.span.0)
    }

    /// APPSTACK-UX-02 (01C): the proposal's sheet height (none without a
    /// proposal; one inert row when no mode matches).
    fn sheet_height(&self) -> f32 {
        let Some(proposal) = &self.proposal else {
            return 0.0;
        };
        let n = proposal.modes.len().max(1) as f32;
        n * MODE_ROW + (n - 1.0) * MODE_GAP
    }

    fn feedback_height(&self) -> f32 {
        if self.feedback.is_some() {
            FEEDBACK_HEIGHT + FEEDBACK_GAP
        } else {
            0.0
        }
    }

    /// The grid viewport's height: the Agnosix panel body, or the legacy
    /// envelope content up to `MAX_CONTENT` inside the room.
    fn content_height(&self, g: StackGeometry) -> f32 {
        if self.panel_mode(g) {
            return self.panel_body_height(g);
        }
        let grid = if self.layout.tiles.is_empty() {
            EMPTY_HEIGHT
        } else {
            self.layout.height.min(MAX_CONTENT)
        };
        // APPSTACK-UX-02: while the rail stands the panel is never shorter
        // than the rail (it scrolls only when the room is short).
        let rail = if self.rail_shown(g) {
            (self.rail.len() as f32 * RAIL_ENTRY
                + self.rail.len().saturating_sub(1) as f32 * RAIL_ENTRY_GAP)
                .min(MAX_CONTENT)
        } else {
            0.0
        };
        // The panel grows for the proposal only when its content is
        // shorter than the sheet.
        let natural = grid.max(rail).max(self.sheet_height());
        let cap = g.room() - GRID_PAD - ROW_GAP - self.feedback_height();
        natural.min(cap).max(0.0)
    }

    fn target_extra(&self, g: StackGeometry) -> f32 {
        if self.panel_mode(g) {
            let chrome = PANEL_PAD * 2.0 + HEADER_H + HEADER_GAP + FIELD_H + FIELD_GAP;
            return chrome + self.panel_body_height(g);
        }
        if let Some((_, height)) = self.hosted() {
            let cap = (g.room() - GRID_PAD - ROW_GAP).max(0.0);
            return GRID_PAD + height.min(cap) + ROW_GAP;
        }
        GRID_PAD + self.feedback_height() + self.content_height(g) + ROW_GAP
    }

    fn rows_shown(&self, g: StackGeometry) -> usize {
        ((self.content_height(g) + TILE_GAP) / (TILE_HEIGHT + TILE_GAP))
            .floor()
            .max(1.0) as usize
    }

    fn snap_size(&mut self, g: StackGeometry) {
        self.extra = Follow::at(self.target_extra(g));
        self.width = Follow::at(self.open_width(g));
    }

    /// Layout inputs. Returns whether anything visible changed.
    pub fn set_geometry(&mut self, geometry: StackGeometry) -> bool {
        if self.geometry == Some(geometry) {
            return false;
        }
        self.geometry = Some(geometry);
        self.relayout();
        if !self.open {
            self.snap_size(geometry);
        }
        self.clamp_scroll();
        true
    }

    /// New search results. The first tile becomes current when the query or
    /// the set of rows changed. Returns whether anything changed.
    pub fn set_rows(&mut self, rows: Vec<AppRow>, query: &str) -> bool {
        let same_rows = rows.len() == self.rows.len()
            && rows
                .iter()
                .zip(&self.rows)
                .all(|(a, b)| a.entry == b.entry && a.generation == b.generation);
        let query_changed = query != self.query;
        if same_rows && !query_changed && rows == self.rows {
            return false;
        }
        let mut proposing = false;
        if query_changed {
            let was_searching = self.searching();
            self.query = query.to_owned();
            // APPSTACK-UX-02 (01C): the field read once: browsing, `@…`
            // being typed (the modes proposed, nothing new searched), a
            // search, or an unknown mode (nothing searched).
            self.intent = FieldIntent::of(query);
            let parsed = self
                .intent
                .search()
                .unwrap_or_else(|| ApplicationSearchQuery::parse(""));
            // APPSTACK-UX-02: a search starts in All; clearing the query
            // keeps the scope.
            if !was_searching && self.intent.is_query() && self.tab != StackTab::All {
                self.tab = StackTab::All;
                self.scope_event = Some(ScopeVia::Search);
            }
            match &self.intent {
                FieldIntent::Proposing { token } => {
                    proposing = true;
                    let same_token = self.proposal.as_ref().is_some_and(|p| &p.token == token);
                    if !same_token {
                        self.proposal = Some(Proposal {
                            token: token.clone(),
                            modes: propose(token),
                            current: 0,
                        });
                    }
                    self.keys = StackKeys::Modes;
                }
                _ => {
                    self.proposal = None;
                    self.mode_press = None;
                    if self.keys == StackKeys::Modes || self.intent.is_query() {
                        self.keys = StackKeys::Grid;
                    }
                }
            }
            self.mode = parsed.mode;
            self.text = match self.intent {
                FieldIntent::UnknownMode => query.to_owned(),
                _ => parsed.text,
            };
            self.feedback = None;
        }
        let current_entry = self.current().map(|row| row.entry.clone());
        self.rows = rows;
        self.relayout();
        // While `@…` is typed the grid shows what it showed: its current
        // tile and scroll are kept. On a catalog refresh the same entry stays
        // current by identity when it survives; a vanished entry falls back to
        // the first tile.
        if (query_changed && !proposing) || !same_rows {
            let kept = if !query_changed || proposing {
                current_entry.as_ref().and_then(|entry| {
                    (0..self.layout.tiles.len()).find(|tile| {
                        self.layout.tile(*tile).is_some_and(|(row, _)| {
                            self.rows
                                .get(row)
                                .is_some_and(|candidate| &candidate.entry == entry)
                        })
                    })
                })
            } else {
                None
            };
            self.current = kept.or_else(|| (!self.layout.tiles.is_empty()).then_some(0));
            if kept.is_none() {
                self.scroll = 0.0;
            }
            self.hovered = None;
        }
        if !self.open
            && let Some(g) = self.geometry
        {
            self.snap_size(g);
        }
        self.clamp_scroll();
        true
    }

    /// The scene's verdict on the last launch: None after success.
    pub fn set_feedback(&mut self, feedback: Option<String>) {
        self.feedback = feedback;
    }

    pub fn record_launch(&mut self, entry: &DesktopEntryId) {
        self.frequency.record(entry);
        self.relayout();
    }

    /// Show `tab` (DECK-02, A01): the first tile becomes current.
    pub fn select_tab(&mut self, tab: StackTab) -> bool {
        if !self.rail.iter().any(|e| e.scope == tab && e.enabled) {
            return false;
        }
        self.set_scope(tab, ScopeVia::Press)
    }

    pub fn open(&mut self) -> StackOutcome {
        let mut outcome = StackOutcome {
            consumed: true,
            ..Default::default()
        };
        if !self.open {
            self.open = true;
            self.feedback = None;
            self.tab = StackTab::All;
            self.keys = StackKeys::Grid;
            self.grid_ring = false;
            self.rail_scroll = 0.0;
            self.rail_hovered = None;
            self.relayout();
            self.current = (!self.layout.tiles.is_empty()).then_some(0);
            self.scroll = 0.0;
            if let Some(g) = self.geometry
                && !self.motion.is_visible()
            {
                self.snap_size(g);
            }
            self.motion.set_open(true);
            outcome.opened = true;
            outcome.changed = true;
        }
        outcome
    }

    pub fn close(&mut self) -> StackOutcome {
        let mut outcome = StackOutcome {
            consumed: true,
            ..Default::default()
        };
        if self.open {
            self.open = false;
            self.switching = false;
            self.motion.set_open(false);
            self.opener = None;
            self.press = None;
            self.hovered = None;
            self.feedback = None;
            outcome.closed = true;
            outcome.changed = true;
        }
        outcome
    }

    /// The AppStack's own control: `toggle_content(PanelContent::AppStack)`.
    pub fn toggle(&mut self) -> StackOutcome {
        self.toggle_content(PanelContent::AppStack)
    }

    fn max_scroll(&self, g: StackGeometry) -> f32 {
        (self.layout.height - self.content_height(g)).max(0.0)
    }

    fn clamp_scroll(&mut self) {
        if let Some(g) = self.geometry {
            self.scroll = self.scroll.clamp(0.0, self.max_scroll(g));
        }
    }

    fn keep_current_visible(&mut self) {
        let (Some(g), Some((_, rect))) = (
            self.geometry,
            self.current.and_then(|n| self.layout.tile(n)),
        ) else {
            return;
        };
        let top = rect.y;
        let viewport = self.content_height(g);
        if top < self.scroll {
            self.scroll = top;
        } else if top + TILE_HEIGHT > self.scroll + viewport {
            self.scroll = top + TILE_HEIGHT - viewport;
        }
        self.clamp_scroll();
    }

    fn launch_current(
        &self,
    ) -> (
        Option<(DesktopEntryId, CatalogGeneration)>,
        Option<&'static str>,
    ) {
        match self.current() {
            Some(row) if row.joker.is_some() => (None, row.joker),
            Some(row) => (Some((row.entry.clone(), row.generation.clone())), None),
            None => (None, None),
        }
    }

    pub fn key(&mut self, key: StackKey) -> StackOutcome {
        if !self.open {
            return StackOutcome::default();
        }
        // DECK-PANEL-01: a hosted content takes its own keys; Escape still
        // puts the panel back.
        if self.hosted().is_some() {
            return match key {
                StackKey::Escape => self.close(),
                _ => StackOutcome::default(),
            };
        }
        let mut outcome = StackOutcome {
            consumed: true,
            ..Default::default()
        };
        // APPSTACK-UX-02 (01C, § 3.6): the proposal holds the keyboard.
        if let Some(proposal) = self.proposal.as_mut() {
            let last = proposal.modes.len().saturating_sub(1);
            let before = proposal.current;
            match key {
                StackKey::Up => proposal.current = proposal.current.saturating_sub(1),
                StackKey::Down => proposal.current = (proposal.current + 1).min(last),
                StackKey::PageUp => proposal.current = 0,
                StackKey::PageDown => proposal.current = last,
                StackKey::Enter | StackKey::Tab => {
                    let via = if key == StackKey::Enter {
                        ModeVia::Enter
                    } else {
                        ModeVia::Tab
                    };
                    match proposal.modes.get(proposal.current) {
                        Some(mode) => outcome.edit = Some((FieldEdit::Mode(*mode), via)),
                        None => outcome.refused = Some(ModeRefusal::UnknownMode),
                    }
                    return outcome;
                }
                StackKey::Escape => {
                    outcome.edit = Some((FieldEdit::DropToken, ModeVia::Escape));
                    return outcome;
                }
                StackKey::BackTab => return outcome,
                // The caret's keys stay the field's.
                StackKey::Left | StackKey::Right => return StackOutcome::default(),
            }
            outcome.changed = proposal.current != before;
            return outcome;
        }
        // APPSTACK-UX-02 (§ 3.6): the rail holds the keyboard.
        let rail_stands = self.geometry.is_some_and(|g| self.rail_shown(g));
        if self.keys == StackKeys::Rail {
            if !rail_stands {
                self.keys = StackKeys::Grid;
            } else {
                let next = match key {
                    StackKey::Up => self.rail_step(-1, false),
                    StackKey::Down => self.rail_step(1, false),
                    StackKey::PageUp => self.rail_step(-1, true),
                    StackKey::PageDown => self.rail_step(1, true),
                    StackKey::Tab | StackKey::Enter | StackKey::Right => {
                        self.keys = StackKeys::Grid;
                        outcome.changed = true;
                        outcome.keys_moved = true;
                        return outcome;
                    }
                    StackKey::Escape => return self.close(),
                    StackKey::BackTab | StackKey::Left => None,
                };
                if let Some(scope) = next {
                    outcome.changed = self.set_scope(scope, ScopeVia::Keys);
                }
                return outcome;
            }
        }
        let n = self.layout.tiles.len();
        // Shift+Tab from the first tile (or an empty grid) enters the rail.
        if key == StackKey::BackTab && rail_stands && self.current.is_none_or(|i| i == 0) {
            self.keys = StackKeys::Rail;
            self.keep_rail_entry_visible();
            outcome.changed = true;
            outcome.keys_moved = true;
            return outcome;
        }
        let (Some(g), Some(i)) = (self.geometry, self.current.filter(|_| n > 0)) else {
            return match key {
                StackKey::Escape => self.close(),
                _ => outcome,
            };
        };
        self.grid_ring = true;
        let page = self.rows_shown(g);
        let last = n - 1;
        // Visual rows up or down; a page that runs out of rows lands on the
        // first or the last tile.
        let rows = |mut at: usize, steps: usize, direction: i32| {
            for _ in 0..steps {
                let next = self.layout.vertical(at, direction);
                if next == at {
                    return match (steps > 1, direction < 0) {
                        (false, _) => at,
                        (true, true) => 0,
                        (true, false) => last,
                    };
                }
                at = next;
            }
            at
        };
        let next = match key {
            StackKey::Left | StackKey::BackTab => i.saturating_sub(1),
            StackKey::Right | StackKey::Tab => (i + 1).min(last),
            // Up and Down move by visual rows, across headings, to the
            // tile nearest in x.
            StackKey::Up => rows(i, 1, -1),
            StackKey::Down => rows(i, 1, 1),
            StackKey::PageUp => rows(i, page, -1),
            StackKey::PageDown => rows(i, page, 1),
            StackKey::Enter => {
                let (launch, macro_run) = self.launch_current();
                outcome.launch = launch;
                outcome.macro_run = macro_run;
                return outcome;
            }
            StackKey::Escape => return self.close(),
        };
        if next != i {
            self.current = Some(next);
            self.keep_current_visible();
            outcome.changed = true;
        }
        outcome
    }

    /// CURSOR-01: what the pointer is over in the AppStack (`None`: off
    /// it): an application tile to press. (Its search field is an element
    /// of its own, which shows the text cursor itself.)
    pub fn affordance_at(&self, x: f32, y: f32) -> Option<crate::cursor::Affordance> {
        let frame = self.frame()?;
        if frame.hosted.is_some() {
            return None;
        }
        if !frame.clip.contains(x, y) {
            return None;
        }
        if let Some(sheet) = &frame.proposal
            && sheet.sheet.contains(x, y)
        {
            let on_row = sheet.rows.iter().any(|r| r.rect.contains(x, y));
            return Some(if on_row {
                crate::cursor::Affordance::Press
            } else {
                crate::cursor::Affordance::Inert
            });
        }
        if let Some(entry) = self.rail_entry_at(&frame, x, y) {
            return Some(if entry.enabled {
                crate::cursor::Affordance::Press
            } else {
                crate::cursor::Affordance::Inert
            });
        }
        Some(if self.tile_at(x, y).is_some() {
            crate::cursor::Affordance::Press
        } else {
            crate::cursor::Affordance::Inert
        })
    }

    /// The rail's entry under a point, inside its view.
    fn rail_entry_at(&self, frame: &StackFrame, x: f32, y: f32) -> Option<RailPaint> {
        let rail = frame.rail.as_ref()?;
        if !rail.view.contains(x, y) {
            return None;
        }
        rail.entries
            .iter()
            .find(|e| e.in_view && e.rect.contains(x, y))
            .copied()
    }

    fn tile_at(&self, x: f32, y: f32) -> Option<usize> {
        let frame = self.frame()?;
        if !frame.clip.contains(x, y) || !frame.grid.contains(x, y) {
            return None;
        }
        frame
            .tiles
            .iter()
            .find(|t| t.rect.contains(x, y))
            .map(|t| t.index)
    }

    pub fn pointer_moved(&mut self, x: f32, y: f32) -> StackOutcome {
        let mut outcome = StackOutcome::default();
        let Some(g) = self.geometry else {
            return outcome;
        };
        if let Some(start_y) = self.opener {
            outcome.consumed = true;
            if !self.open && g.inward(start_y, y) > OPEN_DRAG {
                return self.open();
            }
            return outcome;
        }
        if !self.open {
            return outcome;
        }
        if let Some(press) = self.press.as_mut() {
            outcome.consumed = true;
            if (x - press.x).hypot(y - press.y) > PRESS_SLOP {
                press.moved = true;
            }
            let press = *press;
            if press.moved
                && let Some(row) = press.tile.and_then(|i| self.tile_row(i)).cloned()
            {
                let mut closed = self.close();
                closed.drag = Some(row);
                return closed;
            }
            if -g.inward(press.y, y) > OPEN_DRAG {
                return self.close();
            }
        }
        let hovered = if self.press.is_some_and(|p| p.moved) {
            None
        } else {
            self.tile_at(x, y)
        };
        if hovered != self.hovered {
            self.hovered = hovered;
            outcome.changed = true;
        }
        // APPSTACK-UX-02 (01C): hovering a mode's row makes it current.
        if let Some(i) = self
            .frame()
            .and_then(|f| f.proposal)
            .and_then(|sheet| sheet.rows.iter().position(|r| r.rect.contains(x, y)))
            && let Some(proposal) = self.proposal.as_mut()
            && proposal.current != i
        {
            proposal.current = i;
            outcome.quiet = !outcome.changed;
            outcome.changed = true;
        }
        // APPSTACK-UX-02: the rail's hover is quiet (a repaint, no receipt).
        let rail_hovered = self.frame().and_then(|frame| {
            let entry = self.rail_entry_at(&frame, x, y)?;
            self.rail.iter().position(|e| e.scope == entry.scope)
        });
        if rail_hovered != self.rail_hovered {
            self.rail_hovered = rail_hovered;
            outcome.quiet = !outcome.changed;
            outcome.changed = true;
        }
        outcome
    }

    /// Primary press only. A press on the Deck row is not the AppStack's:
    /// its cards and the search field take it.
    pub fn pointer_down(&mut self, x: f32, y: f32) -> StackOutcome {
        let mut outcome = StackOutcome::default();
        let Some(g) = self.geometry else {
            return outcome;
        };
        if !self.open {
            if g.opener().contains(x, y) {
                self.opener = Some(y);
                outcome.consumed = true;
            }
            return outcome;
        }
        let Some(frame) = self.frame() else {
            return self.close();
        };
        // Agnosix floating panel: the header's close button closes it.
        if frame.close.width > 0.0 && frame.close.contains(x, y) {
            return self.close();
        }
        // DECK-PANEL-01: a press in a hosted content is its host's.
        if frame.hosted.is_some() && frame.clip.contains(x, y) {
            return outcome;
        }
        if frame.clip.contains(x, y) {
            // DECK-02: a tab shows its applications; a chip sets the
            // search's mode (the scene rewrites the field).
            // APPSTACK-UX-02 (01C): a press on a mode's row is held until
            // its release; one on the sheet elsewhere is taken, and does
            // nothing.
            if let Some(sheet) = frame.proposal.as_ref() {
                if let Some(i) = sheet.rows.iter().position(|r| r.rect.contains(x, y)) {
                    self.mode_press = Some(i);
                    outcome.consumed = true;
                    return outcome;
                }
                if sheet.sheet.contains(x, y) {
                    outcome.consumed = true;
                    return outcome;
                }
            }
            // APPSTACK-UX-02: a press on an enabled entry shows its category
            // at once; the keyboard stays where it was.
            if let Some(entry) = self.rail_entry_at(&frame, x, y) {
                outcome.consumed = true;
                if entry.enabled {
                    outcome.changed = self.set_scope(entry.scope, ScopeVia::Press);
                }
                return outcome;
            }

            self.press = Some(Press {
                x,
                y,
                tile: self.tile_at(x, y),
                moved: false,
            });
            outcome.consumed = true;
            return outcome;
        }
        if frame.row.contains(x, y) {
            return outcome;
        }
        // A press outside closes.
        self.close()
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> StackOutcome {
        let mut outcome = StackOutcome::default();
        if self.opener.take().is_some() {
            outcome.consumed = true;
            return outcome;
        }
        // APPSTACK-UX-02 (01C): a release over the row pressed writes its
        // mode; a slip onto another row writes nothing.
        if let Some(pressed) = self.mode_press.take() {
            outcome.consumed = true;
            let released = self
                .frame()
                .and_then(|f| f.proposal)
                .and_then(|sheet| sheet.rows.iter().position(|r| r.rect.contains(x, y)));
            if released == Some(pressed)
                && let Some(mode) = self.proposal.as_ref().and_then(|p| p.modes.get(pressed))
            {
                outcome.edit = Some((FieldEdit::Mode(*mode), ModeVia::Pointer));
            }
            return outcome;
        }
        let Some(press) = self.press.take() else {
            return outcome;
        };
        outcome.consumed = true;
        if press.moved || !self.open {
            return outcome;
        }
        if let Some(index) = press.tile
            && self.tile_at(x, y) == Some(index)
        {
            self.current = Some(index);
            outcome.changed = true;
            let (launch, macro_run) = self.launch_current();
            outcome.launch = launch;
            outcome.macro_run = macro_run;
        }
        outcome
    }

    /// Wheel over the grid scrolls it by `delta_px` (positive scrolls
    /// toward the end); the current tile stays.
    pub fn wheel(&mut self, x: f32, y: f32, delta_px: f32) -> StackOutcome {
        let mut outcome = StackOutcome::default();
        if !self.open
            || !self
                .frame()
                .is_some_and(|f| f.hosted.is_none() && f.clip.contains(x, y))
        {
            return outcome;
        }
        outcome.consumed = true;
        // APPSTACK-UX-02: over a rail that overflows, the rail scrolls.
        if let Some(rail) = self.frame().and_then(|f| f.rail)
            && rail.view.contains(x, y)
        {
            let layout = crate::panel_rail::lay_out(
                &vec![RAIL_ENTRY; self.rail.len()],
                rail.view,
                self.rail_scroll,
            );
            if layout.max_scroll > 0.0 {
                let before = self.rail_scroll;
                if delta_px.is_finite() {
                    self.rail_scroll = (self.rail_scroll + delta_px).clamp(0.0, layout.max_scroll);
                }
                outcome.changed = self.rail_scroll != before;
                return outcome;
            }
        }
        let before = self.scroll;
        if delta_px.is_finite() {
            self.scroll += delta_px;
        }
        self.clamp_scroll();
        outcome.changed = self.scroll != before;
        outcome
    }

    pub fn needs_frame(&self) -> bool {
        let Some(g) = self.geometry else {
            return false;
        };
        self.motion.needs_frame()
            || (self.open
                && (!self.extra.is_settled(self.target_extra(g), SETTLE_PX)
                    || !self.width.is_settled(self.open_width(g), SETTLE_PX)))
    }

    pub fn tick(&mut self, now: Instant, reduced: bool) -> bool {
        let dt = self
            .last_tick
            .map_or(1.0 / 60.0, |last| {
                now.saturating_duration_since(last).as_secs_f32()
            })
            .clamp(1.0e-4, 0.1);
        self.last_tick = Some(now);
        let mode = if reduced {
            TemporalResponseMode::Instant
        } else {
            TemporalResponseMode::Full
        };
        if self.motion.step(dt, mode).is_err() {
            self.motion.snap();
        }
        if self.open
            && let Some(g) = self.geometry
        {
            self.extra.step(self.target_extra(g), dt, mode, SETTLE_PX);
            let width = self.open_width(g);
            self.width.step(width, dt, mode, SETTLE_PX);
        }
        let moving = self.needs_frame();
        if !moving {
            self.switching = false;
        }
        if !moving {
            self.last_tick = None;
        }
        moving
    }

    /// Input the scene must route here: the opening strip while closed; the
    /// whole output while open (a press outside closes).
    pub fn input_rects(&self) -> Vec<Rect> {
        let Some(g) = self.geometry else {
            return Vec::new();
        };
        if self.open || self.press.is_some() {
            return vec![Rect::new(0.0, 0.0, g.viewport.0, g.viewport.1)];
        }
        vec![g.opener()]
    }

    /// What to paint, or None while the AppStack is fully inside the Deck.
    pub fn frame(&self) -> Option<StackFrame> {
        let g = self.geometry?;
        if !self.motion.is_visible() {
            return None;
        }
        let phase = self.motion.phase().clamp(0.0, 1.0);
        let extra = self.extra.value.max(0.0) * phase;
        // DECK-FORM-01D: beside a turned Deck the panel grows out of its
        // side from nothing; otherwise it widens from the Deck's row.
        let width = if g.beside.is_some() {
            self.width.value.max(0.0) * phase
        } else {
            g.rest.width + (self.width.value - g.rest.width) * phase
        };
        let current = self.placed(g, extra, width);
        // DECK-PANEL-01 (consigne 21): during a switch the new content is
        // laid out where it will stand once the panel has its new size, and
        // the panel reveals it as it resizes. Laid out against the moving
        // far edge, the apps slid with it.
        // APPSTACK-UX-02 (§ 2.3): the AppStack's content is always laid out
        // at the target size, scaled by the opening phase, so a reshape (the
        // search fit, a scope change) never slides the rail or the tiles; the
        // envelope's edges move around them on their followers. A hosted
        // content keeps its own path except during a switch.
        let laid = if self.switching || self.hosted().is_none() {
            self.placed(
                g,
                self.target_extra(g) * phase,
                g.rest.width + (self.open_width(g) - g.rest.width) * phase,
            )
        } else {
            current
        };
        let mut frame = self.lay_out(g, phase, laid);
        if self.switching || self.hosted().is_none() {
            frame.envelope = current.envelope;
            frame.row = current.row;
            frame.row_shift = current.row_shift;
            frame.control = current.control;
            frame.clip = current.clip;
            frame.radius = if self.panel_mode(g) {
                PANEL_RADIUS
                    .min(current.envelope.height / 2.0)
                    .min(current.envelope.width / 2.0)
            } else {
                (crate::deck::height() / 2.0)
                    .min(current.envelope.height / 2.0)
                    .min(current.envelope.width / 2.0)
            };
        }
        Some(frame)
    }

    /// The envelope, its content area, the row and the control for an
    /// extra depth and a width.
    fn placed(&self, g: StackGeometry, extra: f32, width: f32) -> Placed {
        if let Some(right) = g.beside {
            return self.placed_beside(g, extra, width, right);
        }
        if self.panel_mode(g) {
            let width = width.clamp(0.0, g.span.1 - g.span.0);
            let centre = (g.span.0 + g.span.1) / 2.0;
            let left = (centre - width / 2.0).clamp(g.span.0, (g.span.1 - width).max(g.span.0));
            let height = extra.max(0.0);
            let top = if g.grows_up {
                self.panel_edge(g) - height
            } else {
                self.panel_edge(g)
            };
            let envelope = Rect::new(left, top, width, height);
            let content_left = left + PANEL_PAD;
            let content_w = (width - 2.0 * PANEL_PAD).max(0.0);
            let control = Rect::new(
                content_left,
                top + PANEL_PAD + HEADER_H + HEADER_GAP,
                content_w,
                FIELD_H,
            );
            return Placed {
                envelope,
                clip: envelope,
                row: g.rest,
                row_shift: 0.0,
                control,
            };
        }
        let centre = g.rest.x + g.rest.width / 2.0;
        let left = (centre - width / 2.0).clamp(g.span.0, (g.span.1 - width).max(g.span.0));
        let row = Rect::new(left, g.rest.y, width, g.rest.height);
        let (envelope, clip) = if g.grows_up {
            (
                Rect::new(left, g.rest.y - extra, width, g.rest.height + extra),
                Rect::new(left, g.rest.y - extra, width, extra),
            )
        } else {
            (
                Rect::new(left, g.rest.y, width, g.rest.height + extra),
                Rect::new(left, g.rest.y + g.rest.height, width, extra),
            )
        };
        // DECK-PANEL-01: with a hosted content there is no search field:
        // the row's cards keep their size and stay centred in the envelope
        // (where the Deck stood, unless the span pushed the envelope).
        let (row_shift, control) = if self.hosted().is_some() {
            let row_shift = left + (width - g.rest.width) / 2.0 - g.rest.x;
            (
                row_shift,
                Rect::new(
                    g.rest_control.x + row_shift,
                    g.rest_control.y,
                    g.rest_control.width,
                    g.rest_control.height,
                ),
            )
        } else {
            let row_shift = left - g.rest.x;
            (
                row_shift,
                Rect::new(
                    g.rest_control.x + row_shift,
                    g.rest_control.y,
                    g.rest_control.width + (width - g.rest.width),
                    g.rest_control.height,
                ),
            )
        };
        Placed {
            envelope,
            clip,
            row,
            row_shift,
            control,
        }
    }

    /// DECK-FORM-01D: a panel extruded sideways from a turned Deck's side
    /// (`right`: to its right), centred on it along the output's height
    /// within the frame: the AppStack's search row on top, its content
    /// below; a hosted content alone.
    fn placed_beside(&self, g: StackGeometry, extra: f32, width: f32, right: bool) -> Placed {
        let head = if self.hosted().is_some() {
            0.0
        } else {
            crate::deck::height()
        };
        let height = head + extra;
        let lo = g.border + 16.0;
        let hi = (g.viewport.1 - g.border - 16.0 - height).max(lo);
        let top = (g.rest.y + g.rest.height / 2.0 - height / 2.0).clamp(lo, hi);
        let left = if right {
            g.rest.x + g.rest.width
        } else {
            g.rest.x - width
        };
        Placed {
            envelope: Rect::new(left, top, width, height),
            clip: Rect::new(left, top + head, width, extra),
            row: Rect::new(left, top, width, head),
            row_shift: 0.0,
            control: Rect::new(
                left + GRID_PAD,
                top + (crate::deck::height() - super::CARD) / 2.0,
                (width - 2.0 * GRID_PAD).max(0.0),
                super::CARD,
            ),
        }
    }

    /// The content inside an envelope: the hosted box, or the AppStack's
    /// feedback, tabs, grid and chips riding the far edge.
    fn lay_out(&self, g: StackGeometry, phase: f32, placed: Placed) -> StackFrame {
        let Placed {
            envelope,
            clip,
            row,
            row_shift,
            control,
        } = placed;
        let (left, width) = (envelope.x, envelope.width);
        if self.panel_mode(g) {
            let content = Rect::new(
                envelope.x + PANEL_PAD,
                envelope.y + PANEL_PAD,
                (envelope.width - 2.0 * PANEL_PAD).max(0.0),
                (envelope.height - 2.0 * PANEL_PAD).max(0.0),
            );
            let header = Rect::new(content.x, content.y, content.width, HEADER_H);
            let close = Rect::new(
                (content.x + content.width - 32.0).max(content.x),
                content.y,
                32.0,
                32.0,
            );
            let field = Rect::new(
                content.x,
                content.y + HEADER_H + HEADER_GAP,
                content.width,
                FIELD_H,
            );
            let body_y = field.y + FIELD_H + FIELD_GAP;
            let body_h = self.content_height(g);
            let body = Rect::new(content.x, body_y, content.width, body_h);
            // APPSTACK-UX-02 (01C): while a mode is proposed, the proposal
            // is the panel's whole body: the rail and the grid are hidden
            // and the panel hugs the sheet, as Agnosix does.
            if let Some(p) = self.proposal.as_ref() {
                let sheet = Rect::new(body.x, body.y, body.width, body_h);
                let row_at = |i: usize| {
                    Rect::new(
                        sheet.x,
                        sheet.y + i as f32 * (MODE_ROW + MODE_GAP),
                        sheet.width,
                        MODE_ROW,
                    )
                };
                return StackFrame {
                    phase,
                    envelope,
                    radius: PANEL_RADIUS
                        .min(envelope.height / 2.0)
                        .min(envelope.width / 2.0),
                    row,
                    row_shift,
                    control: field,
                    header,
                    close,
                    clip,
                    grid: sheet,
                    columns: 0,
                    feedback: None,
                    tiles: Vec::new(),
                    empty: None,
                    headings: Vec::new(),
                    rail: None,
                    rail_hidden: None,
                    keys: self.keys,
                    proposal: Some(ProposalFrame {
                        sheet,
                        rows: p
                            .modes
                            .iter()
                            .enumerate()
                            .map(|(i, mode)| ModePaint {
                                mode: *mode,
                                rect: row_at(i),
                                current: i == p.current,
                            })
                            .collect(),
                        unknown: p.modes.is_empty().then(|| row_at(0)),
                    }),
                    content: self.content,
                    hosted: None,
                };
            }
            let grid_width = self.grid_width();
            let rail_band = self.rail_band(g);
            let gx = body.x + rail_band;
            let grid = Rect::new(gx, body.y, (body.width - rail_band).max(0.0), body_h);
            let placement = Rect::new(gx, body.y, grid_width, body_h);
            let proposal = None;
            let rail_hidden = self.rail_hidden(g);
            let rail = self.rail_shown(g).then(|| {
                let view = Rect::new(body.x, body.y, self.rail_width(), body_h);
                let layout = crate::panel_rail::lay_out(
                    &vec![RAIL_ENTRY; self.rail.len()],
                    view,
                    self.rail_scroll,
                );
                let entries = self
                    .rail
                    .iter()
                    .enumerate()
                    .map(|(i, entry)| RailPaint {
                        scope: entry.scope,
                        rect: layout.rows[i],
                        current: entry.scope == self.tab,
                        hovered: self.rail_hovered == Some(i) && entry.enabled,
                        focused: self.keys == StackKeys::Rail && entry.scope == self.tab,
                        count: entry.count,
                        enabled: entry.enabled,
                        in_view: layout.in_view(i),
                    })
                    .collect();
                RailFrame { view, entries }
            });
            let columns = self.columns();
            let name_marks = self.searching() && self.mode == ApplicationSearchMode::Name;
            let mut tiles = Vec::new();
            let mut headings = Vec::new();
            let mut n = 0;
            for item in &self.layout.items {
                let (rect, tile) = match item {
                    Laid::Tile { row, rect } => (*rect, Some(*row)),
                    Laid::Heading { rect, .. } => (*rect, None),
                };
                let placed = Rect::new(
                    placement.x + rect.x,
                    placement.y + rect.y - self.scroll,
                    rect.width,
                    rect.height,
                );
                let visible = placed.y + placed.height > grid.y && placed.y < grid.y + grid.height;
                match (item, tile) {
                    (_, Some(row)) => {
                        if visible && let Some(app) = self.rows.get(row) {
                            tiles.push(TilePaint {
                                index: n,
                                row: app.clone(),
                                rect: placed,
                                current: self.current == Some(n),
                                hovered: self.hovered == Some(n),
                                focused: self.current == Some(n)
                                    && self.keys == StackKeys::Grid
                                    && self.grid_ring,
                                marked: if name_marks {
                                    marked(&app.name, &self.text)
                                } else {
                                    Vec::new()
                                },
                            });
                        }
                        n += 1;
                    }
                    (Laid::Heading { label, .. }, None) if visible => {
                        headings.push((label.clone(), placed));
                    }
                    _ => {}
                }
            }
            let feedback = self.feedback.clone().map(|text| {
                (
                    Rect::new(
                        grid.x,
                        (grid.y + grid.height - FEEDBACK_HEIGHT).max(grid.y),
                        grid.width,
                        FEEDBACK_HEIGHT,
                    ),
                    text,
                )
            });
            return StackFrame {
                phase,
                envelope,
                radius: PANEL_RADIUS
                    .min(envelope.height / 2.0)
                    .min(envelope.width / 2.0),
                row,
                row_shift,
                control: field,
                header,
                close,
                clip,
                grid,
                columns,
                feedback,
                tiles,
                empty: self.empty_kind(),
                headings,
                rail,
                rail_hidden,
                keys: self.keys,
                proposal,
                content: self.content,
                hosted: None,
            };
        }
        // From the far edge when the Deck grows up; from the row down when
        // it hangs, or beside a turned Deck (DECK-FORM-01D).
        let top_down = !g.grows_up || g.beside.is_some();
        let radius = (crate::deck::height() / 2.0)
            .min(envelope.height / 2.0)
            .min(envelope.width / 2.0);
        // DECK-PANEL-01: a hosted content gets its box, laid out as when
        // fully open and riding the far edge like the grid; nothing of the
        // AppStack is painted.
        if let Some((hosted_width, _)) = self.hosted() {
            let height = (self.target_extra(g) - GRID_PAD - ROW_GAP).max(0.0);
            let box_width = hosted_width.min((width - 2.0 * GRID_PAD).max(0.0));
            let x = left + (width - box_width) / 2.0;
            let y = if !top_down {
                envelope.y + GRID_PAD
            } else {
                envelope.y + envelope.height - GRID_PAD - height
            };
            let hosted = Rect::new(x, y, box_width, height);
            return StackFrame {
                phase,
                envelope,
                radius,
                row,
                row_shift,
                control,
                header: Rect::new(0.0, 0.0, 0.0, 0.0),
                close: Rect::new(0.0, 0.0, 0.0, 0.0),
                clip,
                grid: hosted,
                columns: 0,
                feedback: None,
                tiles: Vec::new(),
                empty: None,
                headings: Vec::new(),
                rail: None,
                rail_hidden: None,
                keys: self.keys,
                proposal: None,
                content: self.content,
                hosted: Some(hosted),
            };
        }
        // Content rides the far edge, laid out as when fully open: from the
        // far edge, the feedback, the tabs, the grid; the chips beside the
        // Deck row (mirrored when the Deck hangs from the top).
        // APPSTACK-UX-02: the rail on the panel's left, the grid centred
        // in the column beside it.
        let grid_width = self.grid_width();
        let rail_band = self.rail_band(g);
        let column_x = left + GRID_PAD + rail_band;
        let column_width = (width - 2.0 * GRID_PAD - rail_band).max(0.0);
        let gx = column_x + ((column_width - grid_width) / 2.0).max(0.0);
        let bx = left + GRID_PAD;
        let content = self.content_height(g);
        let feedback_height = self.feedback_height();
        let (grid_y, feedback) = if !top_down {
            let top = envelope.y + GRID_PAD;
            let grid_y = top + feedback_height;
            (grid_y, Rect::new(gx, top, grid_width, FEEDBACK_HEIGHT))
        } else {
            let grid_y = row.y + row.height + ROW_GAP;
            let bottom = envelope.y + envelope.height - GRID_PAD;
            (
                grid_y,
                Rect::new(gx, bottom - FEEDBACK_HEIGHT, grid_width, FEEDBACK_HEIGHT),
            )
        };
        // APPSTACK-UX-02 (01C): the proposal stands in the grid's column,
        // against the field's side; the grid's viewport keeps clear of it,
        // its tiles do not move (those under the sheet are masked).
        let placement = Rect::new(gx, grid_y, grid_width, content);
        let sheet_h = self.sheet_height();
        let proposal = self.proposal.as_ref().map(|p| {
            let sheet_y = if top_down {
                grid_y
            } else {
                grid_y + content - sheet_h
            };
            let sheet = Rect::new(column_x, sheet_y, column_width, sheet_h);
            let row_at = |i: usize| {
                Rect::new(
                    sheet.x,
                    sheet.y + i as f32 * (MODE_ROW + MODE_GAP),
                    sheet.width,
                    MODE_ROW,
                )
            };
            ProposalFrame {
                sheet,
                rows: p
                    .modes
                    .iter()
                    .enumerate()
                    .map(|(i, mode)| ModePaint {
                        mode: *mode,
                        rect: row_at(i),
                        current: i == p.current,
                    })
                    .collect(),
                unknown: p.modes.is_empty().then(|| row_at(0)),
            }
        });
        let grid = if proposal.is_some() {
            let clear = (sheet_h + MODE_CLEAR).min(content);
            if top_down {
                Rect::new(gx, grid_y + clear, grid_width, content - clear)
            } else {
                Rect::new(gx, grid_y, grid_width, content - clear)
            }
        } else {
            placement
        };
        let rail_hidden = self.rail_hidden(g);
        let rail = self.rail_shown(g).then(|| {
            let view = Rect::new(bx, grid_y, self.rail_width(), content);
            let layout = crate::panel_rail::lay_out(
                &vec![RAIL_ENTRY; self.rail.len()],
                view,
                self.rail_scroll,
            );
            let entries = self
                .rail
                .iter()
                .enumerate()
                .map(|(i, entry)| RailPaint {
                    scope: entry.scope,
                    rect: layout.rows[i],
                    current: entry.scope == self.tab,
                    hovered: self.rail_hovered == Some(i) && entry.enabled,
                    focused: self.keys == StackKeys::Rail && entry.scope == self.tab,
                    count: entry.count,
                    enabled: entry.enabled,
                    in_view: layout.in_view(i),
                })
                .collect();
            RailFrame { view, entries }
        });
        let columns = self.columns();
        let name_marks = self.searching() && self.mode == ApplicationSearchMode::Name;
        let mut tiles = Vec::new();
        let mut headings = Vec::new();
        let mut n = 0;
        for item in &self.layout.items {
            let (rect, tile) = match item {
                Laid::Tile { row, rect } => (*rect, Some(*row)),
                Laid::Heading { rect, .. } => (*rect, None),
            };
            let placed = Rect::new(
                placement.x + rect.x,
                placement.y + rect.y - self.scroll,
                rect.width,
                rect.height,
            );
            let visible = placed.y + placed.height > grid.y && placed.y < grid.y + grid.height;
            match (item, tile) {
                (_, Some(row)) => {
                    if visible && let Some(app) = self.rows.get(row) {
                        tiles.push(TilePaint {
                            index: n,
                            row: app.clone(),
                            rect: placed,
                            current: self.current == Some(n),
                            hovered: self.hovered == Some(n),
                            focused: self.current == Some(n)
                                && self.keys == StackKeys::Grid
                                && self.grid_ring,
                            marked: if name_marks {
                                marked(&app.name, &self.text)
                            } else {
                                Vec::new()
                            },
                        });
                    }
                    n += 1;
                }
                (Laid::Heading { label, .. }, None) if visible => {
                    headings.push((label.clone(), placed));
                }
                _ => {}
            }
        }
        StackFrame {
            phase,
            envelope,
            radius,
            row,
            row_shift,
            control,
            header: Rect::new(0.0, 0.0, 0.0, 0.0),
            close: Rect::new(0.0, 0.0, 0.0, 0.0),
            clip,
            grid,
            columns,
            feedback: self.feedback.clone().map(|text| (feedback, text)),
            tiles,
            empty: self.empty_kind(),
            headings,
            rail,
            rail_hidden,
            keys: self.keys,
            proposal,
            content: self.content,
            hosted: None,
        }
    }
}

/// APPSTACK-SPACE-01: the parts of an open AppStack and of the Deck around
/// it that overlap, and the parts that leave the output. The scene reports
/// them itself, so a conflict is measured where it happens instead of being
/// asked of a screenshot. Overlaps under half a pixel are rounding, not
/// conflicts. Parts are named by the caller (`search`, `grid`, `module:…`,
/// `card:N`, `dictation`); the envelope is not a part, it holds them.
pub fn layout_conflicts(
    parts: &[(String, Rect)],
    output: (f32, f32),
) -> (Vec<(String, String, Rect)>, Vec<String>) {
    const SLACK: f32 = 0.5;
    let mut overlaps = Vec::new();
    for (i, (a, ra)) in parts.iter().enumerate() {
        for (b, rb) in &parts[i + 1..] {
            let common = ra.intersect(*rb);
            if common.width > SLACK && common.height > SLACK {
                overlaps.push((a.clone(), b.clone(), common));
            }
        }
    }
    let outside = parts
        .iter()
        .filter(|(_, r)| {
            r.x < -SLACK
                || r.y < -SLACK
                || r.x + r.width > output.0 + SLACK
                || r.y + r.height > output.1 + SLACK
        })
        .map(|(name, _)| name.clone())
        .collect();
    (overlaps, outside)
}

/// A rounded rectangle as hull commands, clockwise.
pub fn rounded_outline(rect: Rect, radius: f32) -> Vec<HullCommand> {
    const KAPPA: f32 = 0.552_284_8;
    let r = radius.max(0.0).min(rect.width / 2.0).min(rect.height / 2.0);
    let k = KAPPA * r;
    let (l, t, rt, b) = (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
    let p = Point2::new;
    vec![
        HullCommand::MoveTo(p(l + r, t)),
        HullCommand::LineTo(p(rt - r, t)),
        HullCommand::CubicTo {
            control1: p(rt - r + k, t),
            control2: p(rt, t + r - k),
            to: p(rt, t + r),
        },
        HullCommand::LineTo(p(rt, b - r)),
        HullCommand::CubicTo {
            control1: p(rt, b - r + k),
            control2: p(rt - r + k, b),
            to: p(rt - r, b),
        },
        HullCommand::LineTo(p(l + r, b)),
        HullCommand::CubicTo {
            control1: p(l + r - k, b),
            control2: p(l, b - r + k),
            to: p(l, b - r),
        },
        HullCommand::LineTo(p(l, t + r)),
        HullCommand::CubicTo {
            control1: p(l, t + r - k),
            control2: p(l + r - k, t),
            to: p(l + r, t),
        },
        HullCommand::Close,
    ]
}

/// The tile a hovered or current card rises to.
pub fn risen(rect: Rect) -> Rect {
    Rect::new(
        rect.x - TILE_RISE,
        rect.y - TILE_RISE,
        rect.width + 2.0 * TILE_RISE,
        rect.height + 2.0 * TILE_RISE,
    )
}

#[cfg(test)]
mod tests;
