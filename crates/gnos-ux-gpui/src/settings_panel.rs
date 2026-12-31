//! UXE-05B: the Settings surface, headless.
//!
//! One shell surface (D01): a panel centred on the area right of the Bar,
//! extruded from the frame's top border with the envelope grammar. There is
//! no window form. A navigation pane lists the pages by category; the page
//! area shows the current page's lines (`settings_pages`).
//!
//! It opens from Ctrl+, and closes with Escape, its close control, or a
//! press outside. Up/Down (and Tab/Shift-Tab) move through the pages with
//! blob.in's `ListCursor`; a click selects a page; the wheel scrolls a long
//! page. Nothing here writes a preference.

use crate::settings_pages::{Category, PAGES, PageId, SettingsAction, SettingsLine};
use blobin_ui_core::layout::Rect;
use blobin_ui_core::list::{CursorStep, Ends, ListCursor};
use gnos_ux_surface::envelope::SurfaceEdge;
use gnos_ux_surface::grammar::{
    ConnectiveHullGeometry, ExtrusionMotion, Follow, GeometryRect, TemporalResponseMode,
};
use std::time::Instant;

pub const MAX_WIDTH: f32 = 880.0;
pub const NAV_WIDTH: f32 = 220.0;
pub const PADDING: f32 = 16.0;
pub const TITLE_HEIGHT: f32 = 40.0;
pub const CLOSE_SIZE: f32 = 32.0;
pub const NAV_ITEM: f32 = 34.0;
pub const NAV_CATEGORY: f32 = 26.0;
pub const LINE_GAP: f32 = 6.0;
/// Space kept between the panel and whatever lies below it.
const BOTTOM_MARGIN: f32 = 12.0;
/// The smallest navigation rows before the pane clips instead.
const NAV_ITEM_MIN: f32 = 24.0;
const NAV_CATEGORY_MIN: f32 = 20.0;
const SETTLE_PX: f32 = 0.25;
const WHEEL_STEP: f32 = 48.0;

pub fn line_height(line: &SettingsLine) -> f32 {
    match line {
        SettingsLine::Header(_) => 30.0,
        SettingsLine::Caption(_) => 22.0,
        SettingsLine::Value { .. }
        | SettingsLine::State { .. }
        | SettingsLine::Choice { .. }
        | SettingsLine::Stepper { .. }
        | SettingsLine::Shortcut { .. }
        | SettingsLine::TextField { .. } => 34.0,
        SettingsLine::BlockStatus { .. } => 68.0,
        SettingsLine::Counts { .. } => 26.0,
        SettingsLine::DriftCard { detail, .. } => {
            if detail.chars().count() > 70 {
                133.0
            } else {
                117.0
            }
        }
        SettingsLine::Receipt { .. } => 20.0,
        SettingsLine::Search { .. } => 38.0,
        SettingsLine::Button { .. } => 33.0,
        SettingsLine::Spacer { height } => *height,
        SettingsLine::Info { kind, .. } => match kind {
            crate::bar_status_popouts::InfoRowKind::Profiles { .. } => 44.0,
            _ => 34.0,
        },
        SettingsLine::UnderConstruction { .. } => 160.0,
        // MODS-01B: a name over a description line.
        SettingsLine::Module { .. } => 52.0,
        SettingsLine::ModuleRow { hint, .. } => {
            if hint.is_some() {
                88.0
            } else {
                70.0
            }
        }
        // Agnosix M6 Appearance rows (measured exactly in the appearance layout).
        SettingsLine::Group(_) => 16.0,
        SettingsLine::Note(_) => 32.0,
        SettingsLine::Segment { .. } => 80.0,
        SettingsLine::Slider { .. } => 74.0,
        SettingsLine::Toggle { .. } => 40.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsKey {
    Up,
    Down,
    Tab,
    BackTab,
    Left,
    Right,
    /// Enter or Space.
    Activate,
    Escape,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsOutcome {
    pub consumed: bool,
    pub changed: bool,
    pub opened: bool,
    pub closed: bool,
    /// A control asked for this edit; the scene turns it into a typed
    /// request for the profile authority.
    pub action: Option<SettingsAction>,
}

/// Width of a Choice's value button and of each Stepper button. The value
/// button never takes more than 40 % of the line, so the label stays legible.
pub const CHOICE_WIDTH: f32 = 180.0;

fn choice_width(line_width: f32) -> f32 {
    CHOICE_WIDTH.min(line_width * 0.4)
}

/// The navigation pane: its full width, or 35 % of a narrow panel.
fn nav_width(panel_width: f32) -> f32 {
    NAV_WIDTH.min(panel_width * 0.35)
}
pub const STEP_SIZE: f32 = 28.0;

/// Visual join bridge between the current navigation row and the page card
/// when the row touches the page's side (the mockup's `.nv.joins` + panel
/// `::before` fillet piece).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavJoin {
    /// The gap between the row's right edge and the page card's left edge.
    pub rect: Rect,
    pub radius: f32,
}

/// The join bridge for a navigable current row: only when its right edge is
/// on the page's side and it stands vertically inside the page card.
pub fn nav_join_for(nav: &[NavPaint], page_surface: Rect, gap: f32) -> Option<NavJoin> {
    let current = nav
        .iter()
        .find(|item| item.current && item.page.is_some())?;
    let row = current.rect;
    let right = row.x + row.width;
    let touches = (page_surface.x - gap - right).abs() < 1.0;
    let vertical = row.y >= page_surface.y - 0.5
        && row.y + row.height <= page_surface.y + page_surface.height + 0.5;
    let bridge = page_surface.x - right;
    (touches && vertical && bridge > 0.5).then_some(NavJoin {
        rect: Rect::new(right, row.y, bridge, row.height),
        radius: 6.0,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavPaint {
    pub category: Option<Category>,
    pub page: Option<PageId>,
    pub rect: Rect,
    pub current: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LinePaint {
    pub line: SettingsLine,
    pub rect: Rect,
    /// Hit targets for the line's controls.
    pub buttons: Vec<(Rect, SettingsAction)>,
}

fn line_buttons(line: &SettingsLine, rect: Rect) -> Vec<(Rect, SettingsAction)> {
    let mid = rect.y + (rect.height - STEP_SIZE) / 2.0;
    match line {
        SettingsLine::Choice { action, .. } => vec![(
            Rect::new(
                rect.x + rect.width - choice_width(rect.width),
                mid,
                choice_width(rect.width),
                STEP_SIZE,
            ),
            *action,
        )],
        SettingsLine::Shortcut { action, .. } => vec![(
            Rect::new(
                rect.x + rect.width - choice_width(rect.width),
                mid,
                choice_width(rect.width),
                STEP_SIZE,
            ),
            *action,
        )],
        SettingsLine::TextField { action, .. } => action
            .map(|action| {
                vec![(
                    Rect::new(
                        rect.x + rect.width - choice_width(rect.width),
                        mid,
                        choice_width(rect.width),
                        STEP_SIZE,
                    ),
                    action,
                )]
            })
            .unwrap_or_default(),
        SettingsLine::Stepper { down, up, .. } => vec![
            (
                Rect::new(
                    rect.x + rect.width - 2.0 * STEP_SIZE - 8.0,
                    mid,
                    STEP_SIZE,
                    STEP_SIZE,
                ),
                *down,
            ),
            (
                Rect::new(rect.x + rect.width - STEP_SIZE, mid, STEP_SIZE, STEP_SIZE),
                *up,
            ),
        ],
        // MODS-01B: [place] [earlier] [later], from the right edge. A fixed
        // place (DECK-MOD-01) is text, not a button: [earlier] [later].
        SettingsLine::Module {
            actions: Some([place, earlier, later]),
            fixed,
            ..
        } => {
            let later_x = rect.x + rect.width - STEP_SIZE;
            let earlier_x = later_x - STEP_SIZE - 8.0;
            let place_w = MODULE_PLACE_WIDTH.min(rect.width * 0.3);
            let arrows = [
                (Rect::new(earlier_x, mid, STEP_SIZE, STEP_SIZE), *earlier),
                (Rect::new(later_x, mid, STEP_SIZE, STEP_SIZE), *later),
            ];
            let place = (!*fixed).then_some((
                Rect::new(earlier_x - 12.0 - place_w, mid, place_w, STEP_SIZE),
                *place,
            ));
            place.into_iter().chain(arrows).collect()
        }
        SettingsLine::Toggle { action, .. } => vec![(
            Rect::new(
                rect.x + rect.width - 48.0,
                rect.y + (rect.height - 32.0) / 2.0,
                48.0,
                32.0,
            ),
            *action,
        )],
        SettingsLine::DriftCard {
            primary,
            secondary,
            primary_action,
            secondary_action,
            ..
        } => {
            let mut out = Vec::new();
            let card_h = (rect.height - 8.0).max(0.0);
            let button_y = rect.y + card_h - 8.0 - 32.0;
            let mut bx = rect.x + 10.0;
            if let Some(action) = primary_action {
                let w = 24.0 + 7.5 * primary.chars().count() as f32;
                out.push((Rect::new(bx, button_y, w, 32.0), *action));
                bx += w + 8.0;
            }
            if let (Some(text), Some(action)) = (secondary, secondary_action) {
                let w = 24.0 + 7.5 * text.chars().count() as f32;
                out.push((Rect::new(bx, button_y, w, 32.0), *action));
            }
            out
        }
        SettingsLine::Button { label, action, alt } => action
            .map(|action| {
                vec![(
                    Rect::new(
                        rect.x,
                        if *alt { rect.y - 13.0 } else { rect.y + 1.0 },
                        24.0 + 7.5 * label.chars().count() as f32,
                        30.0,
                    ),
                    action,
                )]
            })
            .unwrap_or_default(),
        SettingsLine::Segment { .. }
        | SettingsLine::Slider { .. }
        | SettingsLine::BlockStatus { .. }
        | SettingsLine::Counts { .. }
        | SettingsLine::Receipt { .. }
        | SettingsLine::Search { .. }
        | SettingsLine::Spacer { .. } => Vec::new(),
        _ => Vec::new(),
    }
}

/// MODS-01B: the width of a catalogue module's place button.
pub const MODULE_PLACE_WIDTH: f32 = 128.0;

#[derive(Clone, Debug, PartialEq)]
pub struct SettingsFrame {
    /// Content box at its sliding position.
    pub panel: Rect,
    pub hull: Option<ConnectiveHullGeometry>,
    /// Paint nothing above this y: the frame's inner top edge.
    pub clip_top: f32,
    /// Paint nothing below this y: a bottom Bar's inner edge when the panel
    /// stands on it (TOPO-01C2b, T06); the output's height otherwise.
    pub clip_bottom: f32,
    /// Paint nothing left of / right of these x: the Deck's envelope while
    /// it resizes around a hosted Settings; the output's width otherwise.
    pub clip_left: f32,
    pub clip_right: f32,
    pub title: Rect,
    /// Agnosix M6: the nav heading "Settings" and the page surface card.
    pub heading: Rect,
    pub page_surface: Rect,
    pub close: Rect,
    /// The mockup's join bridge: the current nav row opens onto the page
    /// card when it touches the page's side.
    pub nav_join: Option<NavJoin>,
    pub nav: Vec<NavPaint>,
    /// The page control holding keyboard focus, when focus is in the page.
    pub focused: Option<(Rect, SettingsAction)>,
    pub page_area: Rect,
    pub lines: Vec<LinePaint>,
    pub page: PageId,
    /// The navigation's column, and how far it is scrolled out of how far it
    /// can be (SET-02: more pages than a short output holds).
    pub nav_area: Rect,
    pub nav_scroll: f32,
    pub nav_max: f32,
    /// SET-04: the control under the pointer, and whether it is held down.
    pub hovered: Option<Target>,
    pub pressed: bool,
}

/// SET-04: what a click at a point would act on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Close(Rect),
    Nav(Rect),
    Button(Rect, SettingsAction),
}

impl Target {
    pub fn rect(self) -> Rect {
        match self {
            Self::Close(r) | Self::Nav(r) | Self::Button(r, _) => r,
        }
    }

    /// For the receipt.
    pub fn slug(self) -> String {
        match self {
            Self::Close(_) => "close".to_owned(),
            Self::Nav(_) => "nav".to_owned(),
            Self::Button(_, a) => a.slug().to_owned(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Geometry {
    viewport: (f32, f32),
    border: f32,
    bar: f32,
    /// Right inset (the rail's width when the rail is on the right).
    right: f32,
    /// The panel stays above this y (the Dock's top, or the bottom border).
    floor: f32,
    /// TOPO-01C: the inner top edge the panel extrudes from: the border, or
    /// a top Bar's inner edge (operator decision T04).
    top: f32,
    /// TOPO-01C2b (T06): `Some((anchor, ceiling))` when the panel stands on a
    /// bottom Bar's inner edge `anchor` and stays below `ceiling` (the Dock's
    /// bottom, at the top of the output).
    stand: Option<(f32, f32)>,
    /// SETTINGS-DECK-01: the box the Deck's panel gives Settings. Hosted,
    /// Settings has no surface of its own: no extrusion, no hull, no
    /// give-way; the Deck's envelope is its material and its motion.
    hosted: Option<Rect>,
    /// SETTINGS-DECK-01: what of the box is out of the Deck yet (the
    /// envelope's content area). The box is laid out at its full size from
    /// the start; what has not come out is not painted, so it never covers
    /// the Deck's row while the panel opens (consigne 20).
    hosted_clip: Option<Rect>,
}

impl Geometry {
    fn width(self) -> f32 {
        if let Some(rect) = self.hosted {
            return rect.width;
        }
        let free = self.viewport.0 - self.bar - self.right;
        MAX_WIDTH.min(free - 50.0).max(3.0 * PADDING + 1.0)
    }
    fn x(self) -> f32 {
        if let Some(rect) = self.hosted {
            return rect.x;
        }
        let free = self.viewport.0 - self.bar - self.right;
        self.bar + ((free - self.width()) / 2.0).max(0.0)
    }
    fn max_height(self) -> f32 {
        if let Some(rect) = self.hosted {
            return rect.height;
        }
        if let Some((anchor, ceiling)) = self.stand {
            return (anchor - ceiling.max(self.border) - BOTTOM_MARGIN)
                .max(TITLE_HEIGHT + 3.0 * PADDING);
        }
        let floor = self.floor.min(self.viewport.1 - self.border);
        (floor - self.top - BOTTOM_MARGIN).max(TITLE_HEIGHT + 3.0 * PADDING)
    }
}

const CATEGORIES: f32 = 6.0;

fn nav_height_with(item: f32, category: f32) -> f32 {
    CATEGORIES * category + PAGES.len() as f32 * item
}

/// Navigation row heights that fit `available`, compacted down to a floor;
/// below that the pane clips.
fn nav_rows(available: f32) -> (f32, f32) {
    let full = nav_height_with(NAV_ITEM, NAV_CATEGORY);
    if available >= full {
        return (NAV_ITEM, NAV_CATEGORY);
    }
    let scale = (available / full).max(0.0);
    let category = (NAV_CATEGORY * scale).max(NAV_CATEGORY_MIN);
    // The pages share what the categories leave, so the last one fits
    // whenever the floors allow it.
    let item =
        ((available - CATEGORIES * category) / PAGES.len() as f32).clamp(NAV_ITEM_MIN, NAV_ITEM);
    (item, category)
}

pub struct SettingsHost {
    geometry: Option<Geometry>,
    open: bool,
    cursor: ListCursor,
    /// Keyboard focus is in the page's controls rather than the navigation.
    in_page: bool,
    control: ListCursor,
    lines: Vec<SettingsLine>,
    scroll: f32,
    /// The navigation's scroll; `None` keeps the current page in view.
    nav_scroll: Option<f32>,
    motion: ExtrusionMotion,
    /// FOCUS-01D: how deep it may come out while a surface stands with it.
    give_way: Option<f32>,
    height: Follow,
    press: Option<(f32, f32)>,
    /// SET-04: where the pointer is over the scene.
    pointer: Option<(f32, f32)>,
    last_tick: Option<Instant>,
}

impl Default for SettingsHost {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsHost {
    pub fn new() -> Self {
        let mut cursor = ListCursor::new(Ends::Clamp);
        cursor.reset(PAGES.len());
        Self {
            geometry: None,
            open: false,
            cursor,
            in_page: false,
            control: ListCursor::new(Ends::Clamp),
            lines: Vec::new(),
            scroll: 0.0,
            nav_scroll: None,
            motion: ExtrusionMotion::closed(),
            give_way: None,
            height: Follow::at(f32::NAN),
            press: None,
            pointer: None,
            last_tick: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether keyboard focus is in the page's controls.
    pub fn focus_in_page(&self) -> bool {
        self.in_page
    }

    /// The page's controls in reading order.
    fn controls(&self) -> Vec<SettingsAction> {
        self.lines
            .iter()
            .flat_map(|line| match line {
                SettingsLine::Choice { action, .. } => vec![*action],
                SettingsLine::Shortcut { action, .. } => vec![*action],
                SettingsLine::TextField { action, .. } => action.iter().copied().collect(),
                SettingsLine::Button { action, .. } => action.iter().copied().collect(),
                SettingsLine::DriftCard {
                    primary_action,
                    secondary_action,
                    ..
                } => primary_action
                    .iter()
                    .chain(secondary_action.iter())
                    .copied()
                    .collect(),
                SettingsLine::Stepper { down, up, .. } => vec![*down, *up],
                SettingsLine::Segment { options, .. } => options.iter().map(|o| o.action).collect(),
                SettingsLine::Slider {
                    down, up, disabled, ..
                } => {
                    if *disabled {
                        Vec::new()
                    } else {
                        vec![*down, *up]
                    }
                }
                _ => Vec::new(),
            })
            .collect()
    }

    pub fn page(&self) -> PageId {
        PAGES[self.cursor.current().unwrap_or(0)].0
    }

    fn content_height(&self) -> f32 {
        self.lines
            .iter()
            .map(|l| line_height(l) + LINE_GAP)
            .sum::<f32>()
    }

    fn target_height(&self, g: Geometry) -> f32 {
        let body = nav_height_with(NAV_ITEM, NAV_CATEGORY).max(self.content_height());
        (TITLE_HEIGHT + body + 3.0 * PADDING).min(g.max_height())
    }

    /// The panel's height now: the hosted box's, or its own follower's.
    fn panel_height(&self, g: Geometry) -> f32 {
        g.hosted.map_or(self.height.value, |rect| rect.height)
    }

    fn page_viewport(&self, g: Geometry) -> f32 {
        (self.panel_height(g) - TITLE_HEIGHT - 3.0 * PADDING)
            .max(0.0)
            .min(g.max_height())
    }

    fn clamp_scroll(&mut self) {
        if let Some(g) = self.geometry {
            let max = if g.hosted.is_some() {
                (self.content_height() - self.page_viewport(g)).max(0.0)
            } else {
                self.scroll_max_agnosix(g)
            };
            self.scroll = self.scroll.clamp(0.0, max);
        }
    }

    pub fn set_geometry(
        &mut self,
        viewport: (f32, f32),
        border: f32,
        bar: f32,
        right: f32,
        floor: f32,
    ) -> bool {
        self.set_geometry_on(viewport, border, bar, right, floor, border)
    }

    /// TOPO-01C: as `set_geometry`, extruding from `top` (a top Bar's inner
    /// edge, fused to the Bar like its popouts).
    pub fn set_geometry_on(
        &mut self,
        viewport: (f32, f32),
        border: f32,
        bar: f32,
        right: f32,
        floor: f32,
        top: f32,
    ) -> bool {
        self.apply_geometry(Geometry {
            viewport,
            border,
            bar,
            right,
            floor,
            top,
            stand: None,
            hosted: None,
            hosted_clip: None,
        })
    }

    /// TOPO-01C2b (T06): the panel stands on a bottom Bar's inner edge
    /// `anchor`, fused to it, and stays below `ceiling`.
    pub fn set_geometry_standing(
        &mut self,
        viewport: (f32, f32),
        border: f32,
        bar: f32,
        right: f32,
        ceiling: f32,
        anchor: f32,
    ) -> bool {
        self.apply_geometry(Geometry {
            viewport,
            border,
            bar,
            right,
            floor: viewport.1,
            top: border,
            stand: Some((anchor, ceiling)),
            hosted: None,
            hosted_clip: None,
        })
    }

    /// SETTINGS-DECK-01: Settings in the Deck's panel, in the box it gives.
    pub fn set_geometry_hosted(&mut self, viewport: (f32, f32), rect: Rect, clip: Rect) -> bool {
        self.apply_geometry(Geometry {
            viewport,
            border: 0.0,
            bar: 0.0,
            right: 0.0,
            floor: viewport.1,
            top: 0.0,
            stand: None,
            hosted: Some(rect),
            hosted_clip: Some(clip),
        })
    }

    /// SETTINGS-DECK-01 (consigne 22): the panel shows something else
    /// now; until Settings is told to close, nothing of it is painted (an
    /// empty clip), and it keeps no edge geometry to retract from.
    pub fn withdraw_hosted(&mut self) -> bool {
        let Some(g) = self.geometry.filter(|g| g.hosted.is_some()) else {
            return false;
        };
        let none = Rect::new(0.0, 0.0, 0.0, 0.0);
        if g.hosted_clip == Some(none) {
            return false;
        }
        self.geometry = Some(Geometry {
            hosted_clip: Some(none),
            ..g
        });
        true
    }

    /// Whether Settings stands in the Deck's panel.
    pub fn is_hosted(&self) -> bool {
        self.geometry.is_some_and(|g| g.hosted.is_some())
    }

    /// SETTINGS-DECK-01: the size Settings asks the Deck's panel for: its
    /// full width and its content's height (the panel caps both to its
    /// room).
    pub fn preferred_size(&self) -> (f32, f32) {
        let body = nav_height_with(NAV_ITEM, NAV_CATEGORY).max(self.content_height());
        (MAX_WIDTH, TITLE_HEIGHT + body + 3.0 * PADDING)
    }

    fn apply_geometry(&mut self, g: Geometry) -> bool {
        if self.geometry == Some(g) {
            return false;
        }
        self.geometry = Some(g);
        if !self.height.value.is_finite() || !self.motion.is_visible() {
            self.height = Follow::at(self.target_height(g));
        }
        self.clamp_scroll();
        true
    }

    /// The current page's lines, rebuilt by the scene from fresh facts.
    pub fn set_lines(&mut self, lines: Vec<SettingsLine>) -> bool {
        if lines == self.lines {
            return false;
        }
        self.lines = lines;
        // Keep the focused control across a refresh of the same page shape.
        let controls = self.controls().len();
        if controls != self.control.len() {
            self.control.reset(controls);
            if controls == 0 {
                self.in_page = false;
            }
        }
        if !self.motion.is_visible()
            && let Some(g) = self.geometry
        {
            self.height = Follow::at(self.target_height(g));
        }
        self.clamp_scroll();
        true
    }

    pub fn open(&mut self) -> SettingsOutcome {
        let mut outcome = SettingsOutcome {
            consumed: true,
            ..Default::default()
        };
        if !self.open {
            self.open = true;
            self.motion.set_open(true);
            outcome.opened = true;
            outcome.changed = true;
        }
        outcome
    }

    pub fn close(&mut self) -> SettingsOutcome {
        let mut outcome = SettingsOutcome {
            consumed: true,
            ..Default::default()
        };
        if self.open {
            self.open = false;
            self.motion.set_open(false);
            // Hosted, the Deck's envelope carries the retraction; a motion
            // of its own would paint Settings at its edge place meanwhile.
            if self.is_hosted() {
                self.motion.snap();
            }
            self.press = None;
            outcome.closed = true;
            outcome.changed = true;
        }
        outcome
    }

    /// Open on `page` (from a popout's "Open settings"); an open panel
    /// switches page.
    pub fn open_page(&mut self, page: PageId) -> SettingsOutcome {
        let index = PAGES.iter().position(|(p, _)| *p == page).unwrap_or(0);
        let switched = self.select(index);
        let mut outcome = self.open();
        outcome.changed |= switched;
        outcome
    }

    pub fn toggle(&mut self) -> SettingsOutcome {
        if self.open { self.close() } else { self.open() }
    }

    fn select(&mut self, index: usize) -> bool {
        if self.cursor.select(index) {
            self.scroll = 0.0;
            self.in_page = false;
            return true;
        }
        false
    }

    pub fn key(&mut self, key: SettingsKey) -> SettingsOutcome {
        if !self.open {
            return SettingsOutcome::default();
        }
        let mut outcome = SettingsOutcome {
            consumed: true,
            ..Default::default()
        };
        if self.in_page {
            match key {
                SettingsKey::Escape | SettingsKey::Left => {
                    self.in_page = false;
                    outcome.changed = true;
                }
                SettingsKey::Up | SettingsKey::BackTab => {
                    outcome.changed = self.control.step(CursorStep::Previous, 1);
                }
                SettingsKey::Down | SettingsKey::Tab | SettingsKey::Right => {
                    outcome.changed = self.control.step(CursorStep::Next, 1);
                }
                SettingsKey::Activate => {
                    outcome.action = self
                        .control
                        .current()
                        .and_then(|i| self.controls().get(i).copied());
                }
            }
            return outcome;
        }
        let step = match key {
            SettingsKey::Escape => return self.close(),
            SettingsKey::Up | SettingsKey::BackTab => CursorStep::Previous,
            SettingsKey::Down | SettingsKey::Tab => CursorStep::Next,
            SettingsKey::Right | SettingsKey::Activate => {
                // Into the page, when it has controls.
                if !self.controls().is_empty() {
                    self.in_page = true;
                    self.control.reset(self.controls().len());
                    outcome.changed = true;
                }
                return outcome;
            }
            SettingsKey::Left => return outcome,
        };
        outcome.changed = self.cursor.step(step, 1);
        if outcome.changed {
            self.scroll = 0.0;
            self.nav_scroll = None;
        }
        outcome
    }

    /// SET-04: the pointer moved; whether what it is over changed.
    /// Whether `(x, y)` is on the panel as it stands now.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.frame().is_some_and(|f| {
            let p = f.panel;
            x >= p.x
                && x < p.x + p.width
                && y >= p.y.max(f.clip_top)
                && y < (p.y + p.height).min(f.clip_bottom)
        })
    }

    /// CURSOR-01: what the pointer is over on the panel (`None`: off it).
    pub fn affordance_at(&self, x: f32, y: f32) -> Option<crate::cursor::Affordance> {
        if !self.contains(x, y) {
            return None;
        }
        let f = self.frame()?;
        let p = (x, y);
        let target = Self::target_at(f.close, &f.nav, f.page_area, &f.lines, p);
        Some(if target.is_some() {
            crate::cursor::Affordance::Press
        } else {
            crate::cursor::Affordance::Inert
        })
    }

    pub fn pointer_moved(&mut self, x: f32, y: f32) -> bool {
        let before = self.frame().and_then(|f| f.hovered);
        self.pointer = Some((x, y));
        self.frame().and_then(|f| f.hovered) != before
    }

    /// What a click at `(x, y)` would act on, the rules `pointer_up` follows.
    fn target_at(
        close: Rect,
        nav: &[NavPaint],
        page_area: Rect,
        lines: &[LinePaint],
        (x, y): (f32, f32),
    ) -> Option<Target> {
        if close.contains(x, y) {
            return Some(Target::Close(close));
        }
        if page_area.contains(x, y)
            && let Some((r, a)) = lines
                .iter()
                .flat_map(|l| l.buttons.iter())
                .find(|(r, _)| r.contains(x, y))
        {
            return Some(Target::Button(*r, *a));
        }
        nav.iter()
            .find(|n| n.page.is_some() && n.rect.contains(x, y))
            .map(|n| Target::Nav(n.rect))
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) -> SettingsOutcome {
        if !self.open {
            return SettingsOutcome::default();
        }
        match self.frame() {
            Some(frame) if frame.panel.contains(x, y) => {
                self.press = Some((x, y));
                self.pointer = Some((x, y));
                SettingsOutcome {
                    consumed: true,
                    ..Default::default()
                }
            }
            // Hosted, a press outside the box is the Deck's (its buttons
            // switch or close the panel).
            _ if self.is_hosted() => SettingsOutcome::default(),
            // A press outside closes (focus-grab semantics).
            _ => self.close(),
        }
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> SettingsOutcome {
        let Some((px, py)) = self.press.take() else {
            return SettingsOutcome::default();
        };
        let mut outcome = SettingsOutcome {
            consumed: true,
            ..Default::default()
        };
        if (x - px).hypot(y - py) > 6.0 {
            return outcome;
        }
        let Some(frame) = self.frame() else {
            return outcome;
        };
        if frame.close.contains(x, y) {
            return self.close();
        }
        if let Some(action) = frame
            .lines
            .iter()
            .filter(|_| frame.page_area.contains(x, y))
            .flat_map(|l| l.buttons.iter())
            .find_map(|(r, a)| r.contains(x, y).then_some(*a))
        {
            outcome.action = Some(action);
            return outcome;
        }
        if let Some(index) = frame.nav.iter().find_map(|n| {
            n.rect
                .contains(x, y)
                .then_some(n.page)
                .flatten()
                .and_then(|p| PAGES.iter().position(|(q, _)| *q == p))
        }) {
            outcome.changed = self.select(index);
        }
        outcome
    }

    pub fn wheel(&mut self, x: f32, y: f32, delta_notches: f32) -> SettingsOutcome {
        let Some(frame) = self.frame() else {
            return SettingsOutcome::default();
        };
        if !self.open || !frame.panel.contains(x, y) {
            return SettingsOutcome::default();
        }
        let before = (self.scroll, frame.nav_scroll);
        if frame.page_area.contains(x, y) && delta_notches.is_finite() {
            self.scroll += delta_notches * WHEEL_STEP;
            self.clamp_scroll();
        }
        if frame.nav_area.contains(x, y) && delta_notches.is_finite() {
            self.nav_scroll =
                Some((frame.nav_scroll + delta_notches * WHEEL_STEP).clamp(0.0, frame.nav_max));
        }
        let nav_after = self.nav_scroll.unwrap_or(frame.nav_scroll);
        SettingsOutcome {
            consumed: true,
            changed: (self.scroll, nav_after) != before,
            ..Default::default()
        }
    }

    pub fn needs_frame(&self) -> bool {
        let Some(g) = self.geometry else {
            return false;
        };
        self.motion.needs_frame()
            || (g.hosted.is_none()
                && self.motion.is_visible()
                && !self.height.is_settled(self.target_height(g), SETTLE_PX))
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
        if let Some(g) = self.geometry {
            let target = self.target_height(g);
            self.height.step(target, dt, mode, SETTLE_PX);
            self.clamp_scroll();
        }
        let moving = self.needs_frame();
        if !moving {
            self.last_tick = None;
        }
        moving
    }

    /// Input routed here: the whole output while open (a press outside
    /// closes), nothing while closed.
    pub fn input_rects(&self) -> Vec<Rect> {
        match self.geometry {
            Some(g) if self.open && g.hosted.is_some() => g.hosted.into_iter().collect(),
            Some(g) if self.open || self.motion.is_visible() => {
                vec![Rect::new(0.0, 0.0, g.viewport.0, g.viewport.1)]
            }
            _ => Vec::new(),
        }
    }

    /// FOCUS-01D: the body it has fully out, and the edge it comes out of.
    pub fn body(&self) -> Option<(GeometryRect, SurfaceEdge)> {
        let g = self.geometry?;
        if !self.open || g.hosted.is_some() {
            return None;
        }
        let height = self.height.value.max(0.0);
        let (edge, top) = match g.stand {
            Some((anchor, _)) => (SurfaceEdge::Bottom, anchor - height),
            None => (SurfaceEdge::Top, g.top),
        };
        let rect = GeometryRect::try_new(g.x(), top, g.x() + g.width(), top + height, 0.0).ok()?;
        Some((rect, edge))
    }

    /// FOCUS-01D: how deep it may come out (`None`: fully). Returns whether
    /// that changed.
    pub fn set_give_way(&mut self, limit: Option<f32>) -> bool {
        let changed = self.give_way != limit;
        self.give_way = limit;
        changed
    }

    pub fn frame(&self) -> Option<SettingsFrame> {
        let g = self.geometry?;
        if let Some(rect) = g.hosted {
            if !self.open {
                return None;
            }
            let clip = g.hosted_clip.unwrap_or(rect);
            let mut frame = self.lay_out(
                g,
                rect,
                None,
                rect.y.max(clip.y),
                (rect.y + rect.height).min(clip.y + clip.height),
            );
            frame.clip_left = clip.x;
            frame.clip_right = clip.x + clip.width;
            return Some(frame);
        }
        if !self.motion.is_visible() {
            return None;
        }
        let height = self.height.value.max(0.0);
        // FOCUS-01D: it stands back into its edge by what a surface standing
        // with it occupies of its depth (make room).
        let phase =
            gnos_ux_surface::grammar::within_depth(self.motion.phase(), height, self.give_way);
        if phase <= 0.0 {
            return None;
        }
        // Content slides down out of the top border, or up out of a bottom
        // Bar (T06).
        let (edge, anchor, clip_top, clip_bottom, panel_y, rest_y) = match g.stand {
            Some((anchor, _)) => (
                SurfaceEdge::Bottom,
                anchor,
                0.0,
                anchor,
                anchor - height * phase,
                anchor - height,
            ),
            None => (
                SurfaceEdge::Top,
                g.top,
                g.top,
                g.viewport.1,
                g.top - height * (1.0 - phase),
                g.top,
            ),
        };
        let _ = (
            anchor,
            clip_top,
            clip_bottom,
            panel_y,
            rest_y,
            edge,
            phase,
            g.x(),
            g.width(),
        );
        Some(self.lay_out_agnosix(g))
    }

    /// The panel's content laid out in `panel`, its own surface (edge) or
    /// the Deck's box (hosted).
    fn lay_out(
        &self,
        g: Geometry,
        panel: Rect,
        hull: Option<ConnectiveHullGeometry>,
        clip_top: f32,
        clip_bottom: f32,
    ) -> SettingsFrame {
        let width = panel.width;
        let height = panel.height;
        let title = Rect::new(
            panel.x + PADDING,
            panel.y + PADDING,
            width - 3.0 * PADDING - CLOSE_SIZE,
            TITLE_HEIGHT,
        );
        let close = Rect::new(
            panel.x + width - PADDING - CLOSE_SIZE,
            panel.y + PADDING + (TITLE_HEIGHT - CLOSE_SIZE) / 2.0,
            CLOSE_SIZE,
            CLOSE_SIZE,
        );
        let body_top = title.y + TITLE_HEIGHT + PADDING;
        let body_bottom = panel.y + height - PADDING;
        let (nav_item, nav_category) = nav_rows(body_bottom - body_top);
        let nav_w = nav_width(width);
        let mut nav = Vec::new();
        let mut y = 0.0;
        let mut last = None;
        for (index, (page, category)) in PAGES.into_iter().enumerate() {
            if last != Some(category) {
                nav.push(NavPaint {
                    category: Some(category),
                    page: None,
                    rect: Rect::new(panel.x + PADDING, y, nav_w, nav_category),
                    current: false,
                });
                y += nav_category;
                last = Some(category);
            }
            nav.push(NavPaint {
                category: None,
                page: Some(page),
                rect: Rect::new(panel.x + PADDING, y, nav_w, nav_item),
                current: self.cursor.current() == Some(index),
            });
            y += nav_item;
        }
        // Rows were laid out from 0; scroll them into the body. Unless the
        // operator scrolled it, the column keeps the current page in view.
        let available = (body_bottom - body_top).max(0.0);
        let nav_max = (y - available).max(0.0);
        let nav_scroll = match self.nav_scroll {
            Some(scroll) => scroll,
            None => nav
                .iter()
                .find(|n| n.current)
                .map_or(0.0, |n| n.rect.y + n.rect.height - available),
        }
        .clamp(0.0, nav_max);
        for n in &mut nav {
            n.rect.y += body_top - nav_scroll;
        }
        // Rows that would cross the body's edges are not painted.
        nav.retain(|n| n.rect.y >= body_top - 0.5 && n.rect.y + n.rect.height <= body_bottom + 0.5);
        let nav_area = Rect::new(panel.x + PADDING, body_top, nav_w, available);
        let page_x = panel.x + 2.0 * PADDING + nav_w;
        let page_area = Rect::new(
            page_x,
            body_top,
            (panel.x + width - PADDING - page_x).max(0.0),
            self.page_viewport(g),
        );
        let mut y = page_area.y - self.scroll;
        let lines: Vec<LinePaint> = self
            .lines
            .iter()
            .filter_map(|line| {
                let h = line_height(line);
                let rect = Rect::new(page_area.x, y, page_area.width, h);
                y += h + LINE_GAP;
                (rect.y + h > page_area.y && rect.y < page_area.y + page_area.height).then(|| {
                    LinePaint {
                        line: line.clone(),
                        rect,
                        buttons: line_buttons(line, rect),
                    }
                })
            })
            .collect();
        let focused = self
            .in_page
            .then(|| self.control.current())
            .flatten()
            .and_then(|index| {
                lines
                    .iter()
                    .flat_map(|l: &LinePaint| l.buttons.iter().copied())
                    .nth(index)
            });
        let hovered = self
            .pointer
            .and_then(|p| Self::target_at(close, &nav, page_area, &lines, p));
        // Held: pressed on the control the pointer is still over.
        let pressed = hovered.is_some()
            && self
                .press
                .and_then(|p| Self::target_at(close, &nav, page_area, &lines, p))
                == hovered;
        SettingsFrame {
            hovered,
            pressed,
            focused,
            panel,
            hull,
            clip_top,
            clip_bottom,
            clip_left: 0.0,
            clip_right: g.viewport.0,
            title,
            heading: title,
            page_surface: page_area,
            close,
            nav_join: None,
            nav,
            page_area,
            lines,
            page: self.page(),
            nav_area,
            nav_scroll,
            nav_max,
        }
    }

    /// The Agnosix panel's boxes for the current viewport.
    fn agnosix_boxes(&self, g: Geometry) -> (Rect, Rect, Rect) {
        let (vw, vh) = g.viewport;
        let bar = if g.bar > 0.0 { g.bar } else { 60.0 };
        let hole_w = (vw - 70.0 - 16.0 - 28.0).max(240.0);
        let nav_cols: usize = if 2.0 * 191.0 + 16.0 + 16.0 + 160.0 <= hole_w {
            2
        } else {
            1
        };
        let nav_w = nav_cols as f32 * 191.0 + (nav_cols.saturating_sub(1)) as f32 * 16.0;
        let page_w = 520.0_f32.min((hole_w - nav_w - 16.0).max(160.0));
        let height = 0.72 * (vh - 20.0);
        let x = bar + 8.0 + 14.0;
        let y = vh - 87.0 - 20.0 - height;
        let surface = Rect::new(x + nav_w + 16.0, y, page_w, height);
        let title = Rect::new(surface.x + 14.0, surface.y + 10.0, page_w - 28.0, 21.0);
        (
            surface,
            title,
            Rect::new(x, y, x + nav_w + 16.0 + page_w, y + height),
        )
    }

    fn scroll_max_agnosix(&self, g: Geometry) -> f32 {
        let (surface, title, _) = self.agnosix_boxes(g);
        if self.page() == PageId::Appearance {
            self.layout_appearance(surface, title).1
        } else if matches!(
            self.page(),
            PageId::Deck | PageId::Motion | PageId::Bar | PageId::Advanced
        ) {
            self.layout_deck(surface, title).1
        } else {
            let page_area = Rect::new(
                title.x,
                title.y,
                title.width,
                (surface.y + surface.height - title.y).max(0.0),
            );
            let mut y = title.y + 21.0 + 24.0;
            for line in &self.lines {
                y += line_height(line) + LINE_GAP;
            }
            (y - (page_area.y + page_area.height)).max(0.0)
        }
    }

    /// Agnosix M6: the Settings panel is the mockup's floating panel over the
    /// desk: a two-column nav (398 px) and a rounded page card (up to 520 px,
    /// here what the frame's room leaves), 14 px from the rail's inner side,
    /// 20 px above the Deck's top (the cards stand 87 px above the output's
    /// bottom with 67 px cards and 20 px bottom margin), its height 72 % of
    /// the output less 20 px. It does not carry a shell hull.
    fn lay_out_agnosix(&self, g: Geometry) -> SettingsFrame {
        let (vw, vh) = g.viewport;
        let bar = if g.bar > 0.0 { g.bar } else { 60.0 };
        const PAD: f32 = 14.0;
        const ROUND: f32 = 8.0;
        const NAV_COL: f32 = 191.0;
        const GAP: f32 = 16.0;
        let hole_w = (vw - 70.0 - 2.0 * ROUND - 2.0 * PAD).max(240.0);
        // The mockup's measurePanel: as many nav columns as fit beside a
        // usable page (two on the 916-wide reference; one on a narrow output).
        let nav_cols: usize = if 2.0 * NAV_COL + GAP + GAP + 160.0 <= hole_w {
            2
        } else {
            1
        };
        let nav_w = nav_cols as f32 * NAV_COL + (nav_cols.saturating_sub(1)) as f32 * GAP;
        let page_w = 520.0_f32.min((hole_w - nav_w - GAP).max(160.0));
        let width = nav_w + GAP + page_w;
        let height = 0.72 * (vh - 20.0);
        let x = bar + ROUND + PAD;
        let bottom = vh - 87.0 - 20.0;
        let y = bottom - height;
        let panel = Rect::new(x, y, width, height);
        let heading = Rect::new(x + 10.0, y + 6.0, 140.0, 21.0);
        let close = Rect::new(x + NAV_COL - 32.0, y, 32.0, 32.0);
        let page_surface = Rect::new(x + nav_w + GAP, y, page_w, height);
        let page_title = Rect::new(
            page_surface.x + 14.0,
            page_surface.y + 6.0 + 4.0,
            page_surface.width - 28.0,
            21.0,
        );
        // Navigation: categories in two balanced columns, the heading in the
        // first; each category's heading sits 10 px in, its rows below.
        let cats: Vec<Category> = {
            let mut out: Vec<Category> = Vec::new();
            for (_, category) in PAGES {
                if out.last() != Some(&category) {
                    out.push(category);
                }
            }
            out
        };
        // The mockup's balanced columns: Appearance, Connectivity, Devices
        // and System in the first; Shell and About in the second.
        let split = if nav_cols == 2 {
            cats.len().saturating_sub(2)
        } else {
            cats.len()
        };
        let mut columns = vec![cats[..split].to_vec()];
        if nav_cols == 2 {
            columns.push(cats[split..].to_vec());
        }
        let mut nav = Vec::new();
        let mut col_x = [x, x + NAV_COL + GAP];
        let mut col_y = [y + 32.0 + 10.0, y];
        for (col, col_cats) in columns.iter().enumerate() {
            for cat in col_cats {
                nav.push(NavPaint {
                    category: Some(*cat),
                    page: None,
                    rect: Rect::new(col_x[col] + 10.0, col_y[col], NAV_COL - 20.0, 16.0),
                    current: false,
                });
                col_y[col] += 20.0;
                for (index, (page, page_cat)) in PAGES.into_iter().enumerate() {
                    if page_cat != *cat {
                        continue;
                    }
                    nav.push(NavPaint {
                        category: None,
                        page: Some(page),
                        rect: Rect::new(col_x[col], col_y[col], NAV_COL, 32.0),
                        current: self.cursor.current() == Some(index),
                    });
                    col_y[col] += 32.0;
                }
                col_y[col] += 10.0;
            }
        }
        let _ = &mut col_x;
        let nav_area = Rect::new(x, y, nav_w, height);
        let page_area = Rect::new(
            page_title.x,
            page_title.y,
            page_title.width,
            (page_surface.y + page_surface.height - page_title.y).max(0.0),
        );
        // Agnosix pages use the measured row layout: Appearance as before,
        // and Deck with ADR-017's wrapping rows (a control beside its label
        // when it fits, under it otherwise, as the mockup's flex rows do).
        let (mut lines, scroll_max) = if self.page() == PageId::Appearance {
            self.layout_appearance(page_surface, page_title)
        } else if matches!(
            self.page(),
            PageId::Deck | PageId::Motion | PageId::Bar | PageId::Advanced
        ) {
            self.layout_deck(page_surface, page_title)
        } else {
            (self.layout_generic_page(page_area, page_title), 0.0)
        };
        let scroll_max = if matches!(
            self.page(),
            PageId::Appearance | PageId::Deck | PageId::Motion | PageId::Bar | PageId::Advanced
        ) {
            scroll_max
        } else {
            self.scroll_max_agnosix(g)
        };
        let scroll = self.scroll.min(scroll_max.max(0.0));
        let clip_top = page_surface.y;
        let clip_bottom = page_surface.y + page_surface.height;
        for line in &mut lines {
            line.rect.y -= scroll;
            for (b, _) in &mut line.buttons {
                b.y -= scroll;
            }
        }
        lines.retain(|l| l.rect.y + l.rect.height > clip_top && l.rect.y < clip_bottom);
        let focused = self
            .in_page
            .then(|| self.control.current())
            .flatten()
            .and_then(|index| {
                lines
                    .iter()
                    .flat_map(|l: &LinePaint| l.buttons.iter().copied())
                    .nth(index)
            });
        let hovered = self
            .pointer
            .and_then(|p| Self::target_at(close, &nav, page_area, &lines, p));
        let pressed = hovered.is_some()
            && self
                .press
                .and_then(|p| Self::target_at(close, &nav, page_area, &lines, p))
                == hovered;
        let nav_join = nav_join_for(&nav, page_surface, GAP);
        SettingsFrame {
            hovered,
            pressed,
            focused,
            panel,
            hull: None,
            clip_top: 0.0,
            clip_bottom: vh,
            clip_left: 0.0,
            clip_right: vw,
            title: page_title,
            heading,
            page_surface,
            close,
            nav_join,
            nav,
            page_area,
            lines,
            page: self.page(),
            nav_area,
            nav_scroll: 0.0,
            nav_max: 0.0,
        }
    }

    fn layout_generic_page(&self, page_area: Rect, page_title: Rect) -> Vec<LinePaint> {
        let mut y = page_title.y + 21.0 + 24.0;
        let mut lines = Vec::new();
        for line in &self.lines {
            let h = line_height(line);
            let rect = Rect::new(page_area.x, y, page_area.width, h);
            lines.push(LinePaint {
                line: line.clone(),
                rect,
                buttons: line_buttons(line, rect),
            });
            y += h + LINE_GAP;
        }
        lines
    }

    /// The mockup's Appearance page at its measured positions: a group
    /// heading (16 px), a row (label + hint, then the segment or slider), a
    /// note; the page scrolls inside its card.
    fn layout_appearance(&self, surface: Rect, title: Rect) -> (Vec<LinePaint>, f32) {
        let x = surface.x + 14.0;
        let w = surface.width - 28.0;
        let mut y = title.y + 21.0 + 10.0 + 2.0;
        let mut lines = Vec::new();
        let mut buttons = Vec::new();
        let first_group = true;
        for line in &self.lines {
            let (h, gap_after, note) = appearance_metrics(line);
            if matches!(line, SettingsLine::Group(_)) {
                let _ = first_group;
                y += 12.0;
                let rect = Rect::new(x, y, w, h);
                lines.push(LinePaint {
                    line: line.clone(),
                    rect,
                    buttons: Vec::new(),
                });
                y += h + 4.0 + 2.0;
                continue;
            }
            let rect = Rect::new(x, y, w, h);
            let mut btns = Vec::new();
            match line {
                SettingsLine::Segment { options, hint, .. } => {
                    let sl_h = if hint.is_some() {
                        18.0 + 2.0 + hint_height(hint.as_deref().unwrap_or(""))
                    } else {
                        18.0
                    };
                    let seg_y = y + sl_h + 6.0;
                    let total = segment_width(options);
                    let mut ox = x + 3.0;
                    for option in options {
                        let ow = segment_option_width(&option.label);
                        btns.push((Rect::new(ox, seg_y + 3.0, ow, 32.0), option.action));
                        ox += ow;
                    }
                    let _ = total;
                }
                SettingsLine::Slider {
                    compact,
                    fraction,
                    down,
                    up,
                    disabled,
                    ..
                } => {
                    let (sx, sy) = if *compact {
                        let max = w - 232.0;
                        (x + max.max(0.0), y + 4.0)
                    } else {
                        let sl_h = if matches!(line, SettingsLine::Slider { hint: Some(_), .. }) {
                            18.0 + 2.0
                                + hint_height(match line {
                                    SettingsLine::Slider { hint: Some(h), .. } => h.as_str(),
                                    _ => "",
                                })
                        } else {
                            18.0
                        };
                        (x, y + sl_h + 6.0)
                    };
                    let _ = fraction;
                    if !*disabled {
                        let mid = sx + 80.0;
                        btns.push((Rect::new(sx, sy, 80.0, 32.0), *down));
                        btns.push((Rect::new(mid, sy, 80.0, 32.0), *up));
                    }
                }
                _ => {
                    btns = line_buttons(line, rect);
                }
            }
            buttons.extend(btns.iter().copied());
            lines.push(LinePaint {
                line: line.clone(),
                rect,
                buttons: btns,
            });
            y += h + gap_after;
            let _ = note;
        }
        let max_scroll = (y - (surface.y + surface.height)).max(0.0);
        (lines, max_scroll)
    }

    /// ADR-017: the Deck page follows the mockup's wrapping rows (`.srow`):
    /// the label and its hint hold the left column, the control sits to
    /// their right when both fit, and wraps under them otherwise. The
    /// control rects here are the exact hit areas painted by settings_view.
    fn layout_deck(&self, surface: Rect, title: Rect) -> (Vec<LinePaint>, f32) {
        let x = surface.x + 14.0;
        let w = surface.width - 28.0;
        let mono = self.page() == PageId::Motion;
        let mut y = title.y + 21.0 + 10.0 + 2.0;
        let mut lines = Vec::new();
        for line in &self.lines {
            if matches!(line, SettingsLine::Group(_)) {
                y += 12.0;
                let (group_h, step) = if mono { (17.0, 23.0) } else { (16.0, 22.0) };
                let rect = Rect::new(x, y, w, group_h);
                lines.push(LinePaint {
                    line: line.clone(),
                    rect,
                    buttons: Vec::new(),
                });
                y += step;
                continue;
            }
            if let SettingsLine::Note(text) = line {
                let h = hint_height_width(text, w);
                let rect = Rect::new(x, y, w, h);
                lines.push(LinePaint {
                    line: line.clone(),
                    rect,
                    buttons: Vec::new(),
                });
                // The mockup's note paragraph leaves 8 px below its lines.
                y += h + 4.0 + LINE_GAP;
                continue;
            }
            if let SettingsLine::ModuleRow {
                hint,
                place,
                zone,
                zone_disabled,
                up,
                down,
                ..
            } = line
            {
                let h = line_height(line);
                let rect = Rect::new(x, y, w, h);
                let modrow_y = y + if hint.is_some() { 46.0 } else { 28.0 };
                let mut btns = Vec::new();
                let mut bx = x;
                for (group_index, options) in
                    [place.as_slice(), zone.as_slice()].into_iter().enumerate()
                {
                    let disabled_group = group_index == 1 && *zone_disabled;
                    let mut ox = bx + 3.0;
                    for option in options {
                        let ow = segment_option_width(&option.label);
                        if !disabled_group
                            && !option.disabled
                            && let Some(action) = option.action
                        {
                            btns.push((Rect::new(ox, modrow_y + 3.0, ow, 32.0), action));
                        }
                        ox += ow;
                    }
                    bx += module_segment_width(options) + 4.0;
                }
                if let Some(action) = up {
                    btns.push((Rect::new(bx, modrow_y + 3.0, 32.0, 32.0), *action));
                }
                if let Some(action) = down {
                    btns.push((Rect::new(bx + 36.0, modrow_y + 3.0, 32.0, 32.0), *action));
                }
                lines.push(LinePaint {
                    line: line.clone(),
                    rect,
                    buttons: btns,
                });
                y += h + 2.0;
                continue;
            }
            if matches!(
                line,
                SettingsLine::Segment { .. }
                    | SettingsLine::Slider { .. }
                    | SettingsLine::Toggle { .. }
            ) {
                let row = deck_row_for(line, w, mono);
                let rect = Rect::new(x, y, w, row.height);
                let mut btns = Vec::new();
                match line {
                    SettingsLine::Segment { options, .. } => {
                        let mut ox = x + row.control_x + 3.0;
                        for option in options {
                            let ow = segment_option_width_for(&option.label, mono);
                            btns.push((
                                Rect::new(ox, y + row.control_y + 3.0, ow, 32.0),
                                option.action,
                            ));
                            // The option cell is centred in its computed
                            // width; start from the row's left padding.
                            ox += ow;
                        }
                    }
                    SettingsLine::Slider {
                        down, up, disabled, ..
                    } => {
                        if !*disabled {
                            let sx = x + row.control_x;
                            let sy = y + row.control_y;
                            btns.push((Rect::new(sx, sy, 80.0, 32.0), *down));
                            btns.push((Rect::new(sx + 80.0, sy, 80.0, 32.0), *up));
                        }
                    }
                    SettingsLine::Toggle { action, .. } => {
                        btns.push((
                            Rect::new(x + row.control_x, y + row.control_y, 48.0, 32.0),
                            *action,
                        ));
                    }
                    _ => {}
                }
                lines.push(LinePaint {
                    line: line.clone(),
                    rect,
                    buttons: btns,
                });
                y += row.height + 2.0;
                continue;
            }
            let h = line_height(line);
            let rect = Rect::new(x, y, w, h);
            lines.push(LinePaint {
                line: line.clone(),
                rect,
                buttons: line_buttons(line, rect),
            });
            y += h + LINE_GAP;
        }
        let max_scroll = (y - (surface.y + surface.height)).max(0.0);
        (lines, max_scroll)
    }
}

pub(crate) fn hint_height(hint: &str) -> f32 {
    // `small` has max-width 260 px at 12.5 px: about 43 characters per line.
    let mut lines = 1usize;
    let mut used = 0usize;
    for word in hint.split_whitespace() {
        let len = word.chars().count() + 1;
        if used > 0 && used + len > 47 {
            lines += 1;
            used = len;
        } else {
            used += len;
        }
    }
    lines as f32 * 16.0
}

fn appearance_metrics(line: &SettingsLine) -> (f32, f32, bool) {
    match line {
        SettingsLine::Group(_) => (16.0, 2.0, false),
        SettingsLine::Note(_) => (32.0, 10.0, true),
        SettingsLine::Segment { hint, .. } => {
            let sl = if hint.is_some() {
                18.0 + 2.0 + hint_height(hint.as_deref().unwrap_or(""))
            } else {
                18.0
            };
            (sl + 6.0 + 38.0, 2.0, false)
        }
        SettingsLine::Slider {
            label: _,
            hint,
            compact,
            ..
        } => {
            if *compact {
                (40.0, 2.0, false)
            } else {
                let sl = if hint.is_some() {
                    18.0 + 2.0 + hint_height(hint.as_deref().unwrap_or(""))
                } else {
                    18.0
                };
                (sl + 6.0 + 32.0, 2.0, false)
            }
        }
        _ => (line_height(line), LINE_GAP, false),
    }
}

pub(crate) fn text_px_approx(text: &str, size: f32) -> f32 {
    // Space Grotesk's average advance at 12.5 px is about 6.15 px; use the
    // measured widths of the mockup's labels when they matter.
    let units: f32 = text
        .chars()
        .map(|c| match c {
            'i' | 'l' | 'j' | 't' | 'I' => 0.42,
            ' ' => 0.30,
            'm' | 'w' | 'M' | 'W' => 0.95,
            _ => 0.60,
        })
        .sum();
    units * size
}

/// The advance of one glyph of Space Grotesk Medium at 12.5 px, measured in
/// the mockup (the segment labels are set in that font).
fn segment_char_advance(c: char) -> f32 {
    match c {
        'i' | 'j' | 'l' | 'I' => 3.2,
        ' ' | '.' | '’' | '\'' | ':' => 3.3,
        'r' => 4.84,
        'f' => 5.49,
        't' => 5.73,
        'm' => 10.71,
        'M' => 10.93,
        'w' => 9.9,
        'W' => 11.09,
        's' => 6.56,
        'z' => 6.49,
        'k' => 6.89,
        'v' => 6.8,
        'e' => 7.3,
        'a' => 7.21,
        'c' => 7.4,
        'b' | 'd' | 'g' | 'p' | 'q' => 8.01,
        'h' | 'n' | 'o' | 'u' | 'y' => 7.69,
        'L' | '-' => 6.8,
        'E' => 6.99,
        'F' => 6.71,
        'T' => 7.35,
        'Z' => 7.21,
        'J' => 7.53,
        'S' => 7.61,
        'P' => 7.54,
        'V' => 7.74,
        'Y' => 7.71,
        'X' => 8.01,
        'C' | 'A' | 'R' => 7.94,
        'B' => 8.29,
        'D' => 8.31,
        'G' => 8.26,
        'H' => 8.2,
        'K' => 7.73,
        'N' => 8.34,
        'O' | 'Q' => 8.41,
        'U' => 8.36,
        '0' => 8.06,
        '1' => 5.44,
        '2' => 7.48,
        '3' | '4' => 7.7,
        '5' | '6' | '7' | '8' | '9' => 7.5,
        _ => 7.65,
    }
}

pub(crate) fn segment_option_width(label: &str) -> f32 {
    label.chars().map(segment_char_advance).sum::<f32>() + 24.0
}

/// Instrument voice (Mouvements, Contrôles): the mockup sets the labels in
/// IBM Plex Mono; at 12.5 px one mono glyph advances 7.5 px.
pub(crate) fn segment_option_width_for(label: &str, mono: bool) -> f32 {
    if mono {
        (label.chars().count() as f32 * 7.5 + 24.0).ceil()
    } else {
        segment_option_width(label)
    }
}

pub(crate) fn segment_width(options: &[crate::settings_pages::SegmentOption]) -> f32 {
    6.0 + options
        .iter()
        .map(|o| segment_option_width(&o.label))
        .sum::<f32>()
}

pub(crate) fn segment_width_for(
    options: &[crate::settings_pages::SegmentOption],
    mono: bool,
) -> f32 {
    6.0 + options
        .iter()
        .map(|o| segment_option_width_for(&o.label, mono))
        .sum::<f32>()
}

/// Agnosix (Bar › Modules): the width of a module row's segmented control.
pub(crate) fn module_segment_width(options: &[crate::settings_pages::ModuleOption]) -> f32 {
    6.0 + options
        .iter()
        .map(|o| segment_option_width(&o.label))
        .sum::<f32>()
}

/// The placement of one Deck row (ADR-017), relative to its row box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DeckRow {
    pub height: f32,
    pub label_x: f32,
    pub label_y: f32,
    /// Hint rectangle: x, y, width, height relative to the row.
    pub hint: Option<(f32, f32, f32, f32)>,
    pub control_x: f32,
    pub control_y: f32,
    pub beside: bool,
}

fn hint_height_width(hint: &str, width: f32) -> f32 {
    let max_chars = ((width / 6.0).floor() as usize).max(8);
    let mut lines = 1usize;
    let mut used = 0usize;
    for word in hint.split_whitespace() {
        let len = word.chars().count() + 1;
        if used > 0 && used + len > max_chars {
            lines += 1;
            used = len;
        } else {
            used += len;
        }
    }
    lines as f32 * 16.0
}

pub(crate) fn deck_row(line: &SettingsLine, w: f32) -> DeckRow {
    deck_row_for(line, w, false)
}

pub(crate) fn deck_row_for(line: &SettingsLine, w: f32, mono: bool) -> DeckRow {
    let label = line.label();
    let label_w = if mono {
        (label.chars().count() as f32 * 8.4).max(text_px_approx(label, 14.0))
    } else {
        text_px_approx(label, 14.0)
    };
    let (hint, label_w, ctrl_w, ctrl_h) = match line {
        SettingsLine::Segment { options, hint, .. } => (
            hint.as_deref(),
            label_w,
            segment_width_for(options, mono),
            38.0,
        ),
        SettingsLine::Slider { hint, .. } => (hint.as_deref(), label_w, 232.0, 32.0),
        SettingsLine::Toggle { hint, .. } => (hint.as_deref(), label_w, 48.0, 32.0),
        _ => (None, label_w, 0.0, 0.0),
    };
    let min_left = if hint.is_some() {
        label_w.max(140.0)
    } else {
        label_w
    };
    let beside = ctrl_w > 0.0 && min_left + 16.0 + ctrl_w <= w;
    let avail = if beside {
        (w - ctrl_w - 16.0).max(0.0)
    } else {
        w
    };
    let hint_w = avail.min(260.0);
    let hint_h = hint.map_or(0.0, |h| hint_height_width(h, hint_w));
    let block_h = 18.0 + if hint.is_some() { 2.0 + hint_h } else { 0.0 };
    if beside {
        let height = block_h.max(ctrl_h).max(40.0);
        let label_y = (height - block_h) / 2.0;
        let control_y = (height - ctrl_h) / 2.0;
        DeckRow {
            height,
            label_x: 0.0,
            label_y,
            hint: hint.map(|_| (0.0, label_y + 20.0, hint_w, hint_h)),
            control_x: w - ctrl_w,
            control_y,
            beside: true,
        }
    } else {
        let height = (block_h + 6.0 + ctrl_h).max(40.0);
        DeckRow {
            height,
            label_x: 0.0,
            label_y: 0.0,
            hint: hint.map(|_| (0.0, 20.0, hint_w, hint_h)),
            control_x: 0.0,
            control_y: block_h + 6.0,
            beside: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: (f32, f32) = (1280.0, 800.0);

    fn host() -> SettingsHost {
        let mut host = SettingsHost::new();
        host.set_geometry(VIEWPORT, 10.0, 60.0, 10.0, 790.0);
        host.set_lines(vec![
            SettingsLine::Header("Bar".into()),
            SettingsLine::Value {
                label: "Edge".into(),
                value: "Left".into(),
            },
        ]);
        host
    }

    fn settle(host: &mut SettingsHost) {
        host.tick(Instant::now(), true);
    }

    #[test]
    fn hosted_in_the_decks_panel_it_is_the_box_and_nothing_more() {
        // SETTINGS-DECK-01: the Deck's panel gives a box; Settings lays
        // its content out there, with no surface of its own.
        let mut host = SettingsHost::new();
        let rect = Rect::new(300.0, 200.0, 880.0, 600.0);
        host.set_geometry_hosted((2560.0, 1440.0), rect, rect);
        assert!(host.is_hosted());
        assert!(host.frame().is_none(), "closed: nothing");
        host.open();
        let frame = host.frame().expect("open at once, no extrusion of its own");
        assert_eq!(frame.panel, rect);
        assert!(frame.hull.is_none());
        assert_eq!((frame.clip_top, frame.clip_bottom), (200.0, 800.0));
        assert!(frame.page_area.height > 400.0);
        assert!(host.body().is_none(), "nothing to make room for");
        assert_eq!(host.input_rects(), vec![rect]);
        // A press outside the box is the Deck's: Settings stays open.
        let outside = host.pointer_down(100.0, 100.0);
        assert!(!outside.consumed && host.is_open());
        assert!(host.pointer_down(400.0, 300.0).consumed);
        // Closing leaves nothing behind at an edge place.
        host.close();
        assert!(host.frame().is_none());
        assert!(!host.needs_frame());
    }

    #[test]
    fn hosted_it_paints_only_what_has_come_out_of_the_deck() {
        // The box at its full size, the envelope's content area still
        // short of it: what lies past that area (over the Deck's row) is
        // clipped.
        let mut host = SettingsHost::new();
        let rect = Rect::new(100.0, 216.0, 880.0, 1620.0);
        let clip = Rect::new(84.0, 1200.0, 912.0, 640.0);
        host.set_geometry_hosted((1080.0, 1920.0), rect, clip);
        host.open();
        let frame = host.frame().unwrap();
        assert_eq!(frame.panel, rect, "laid out at its full size");
        assert_eq!((frame.clip_top, frame.clip_bottom), (1200.0, 1836.0));
        assert_eq!((frame.clip_left, frame.clip_right), (84.0, 996.0));
        // The panel switched away: nothing of Settings is painted until it
        // closes, and closing leaves nothing at an edge place.
        assert!(host.withdraw_hosted());
        let frame = host.frame().unwrap();
        assert!(frame.clip_bottom <= frame.clip_top || frame.clip_right <= frame.clip_left);
        host.close();
        assert!(host.frame().is_none());
    }

    #[test]
    fn it_asks_the_panel_for_its_width_and_its_contents_height() {
        let mut host = SettingsHost::new();
        let (w, h) = host.preferred_size();
        assert_eq!(w, MAX_WIDTH);
        assert!(h > TITLE_HEIGHT + 3.0 * PADDING);
        host.set_lines(vec![SettingsLine::Caption("x".into()); 60]);
        assert!(host.preferred_size().1 > h, "a long page asks for more");
    }

    #[test]
    fn the_control_under_the_pointer_shows_hover_then_press() {
        let mut host = host();
        host.open();
        settle(&mut host);
        let frame = host.frame().expect("open");
        let close = frame.close;
        let (cx, cy) = (close.x + close.width / 2.0, close.y + close.height / 2.0);
        assert!(host.pointer_moved(cx, cy), "over the close control");
        let frame = host.frame().unwrap();
        assert_eq!(frame.hovered, Some(Target::Close(close)));
        assert!(!frame.pressed);
        assert!(!host.pointer_moved(cx + 1.0, cy), "still the same control");
        host.pointer_down(cx, cy);
        assert!(host.frame().unwrap().pressed, "held");
        // Dragged off it: no longer pressed, nothing hovered there.
        let away = (
            frame.page_area.x + 1.0,
            frame.page_area.y + frame.page_area.height - 1.0,
        );
        assert!(host.pointer_moved(away.0, away.1));
        let frame = host.frame().unwrap();
        assert_eq!((frame.hovered, frame.pressed), (None, false));
        // A page in the navigation.
        let nav = frame.nav.iter().find(|n| n.page.is_some()).unwrap().rect;
        host.pointer_moved(nav.x + 4.0, nav.y + 4.0);
        assert_eq!(host.frame().unwrap().hovered, Some(Target::Nav(nav)));
    }

    #[test]
    fn closed_paints_nothing_and_takes_no_input() {
        let host = host();
        assert!(host.frame().is_none());
        assert!(host.input_rects().is_empty());
    }

    #[test]
    fn under_a_bottom_bar_it_stands_on_the_bar_below_the_dock() {
        let mut host = SettingsHost::new();
        // Dock at the top (bottom edge 80), Bar's inner edge at 740.
        host.set_geometry_standing(VIEWPORT, 10.0, 10.0, 10.0, 80.0, 740.0);
        host.set_lines(vec![SettingsLine::Header("Bar".into())]);
        assert!(host.open().opened);
        settle(&mut host);
        let frame = host.frame().expect("open");
        assert_eq!(
            frame.panel.y + frame.panel.height,
            VIEWPORT.1 - 107.0,
            "the Agnosix panel sits above the Deck"
        );
        assert!(frame.panel.y >= 80.0, "stays below the Dock");
        assert_eq!((frame.clip_top, frame.clip_bottom), (0.0, VIEWPORT.1));
        assert!(
            frame.hull.is_none(),
            "a floating card, not fused to the Bar"
        );
        assert!(frame.title.y <= frame.page_area.y, "title on the page");
    }

    #[test]
    fn under_a_top_bar_it_extrudes_from_the_bar() {
        let mut host = SettingsHost::new();
        host.set_geometry_on(VIEWPORT, 10.0, 10.0, 10.0, 790.0, 60.0);
        host.set_lines(vec![SettingsLine::Header("Bar".into())]);
        assert!(host.open().opened);
        settle(&mut host);
        let frame = host.frame().expect("open");
        let height = 0.72 * (VIEWPORT.1 - 20.0);
        assert_eq!(frame.panel.y, VIEWPORT.1 - 107.0 - height);
        assert_eq!(frame.clip_top, 0.0);
        assert!(frame.hull.is_none());
        assert_eq!(frame.panel.x, 10.0 + 8.0 + 14.0);
    }

    #[test]
    fn opens_extruded_from_the_top_border_centred_right_of_the_bar() {
        let mut host = host();
        assert!(host.open().opened);
        settle(&mut host);
        let frame = host.frame().expect("open");
        let height = 0.72 * (VIEWPORT.1 - 20.0);
        assert_eq!(frame.panel.y, VIEWPORT.1 - 107.0 - height);
        assert_eq!(frame.panel.width, 934.0);
        assert_eq!(frame.panel.x, 60.0 + 8.0 + 14.0);
        assert!(frame.hull.is_none(), "the floating Agnosix panel");
        assert_eq!(frame.page, PageId::Appearance);
        assert_eq!(
            frame.nav.iter().filter(|n| n.page.is_some()).count(),
            PAGES.len()
        );
        assert_eq!(frame.nav.iter().filter(|n| n.category.is_some()).count(), 6);
        assert!(frame.panel.y + frame.panel.height <= 790.0);
    }

    #[test]
    fn the_panel_stays_above_the_floor_and_the_navigation_compacts_to_fit() {
        let mut host = SettingsHost::new();
        host.set_geometry((1353.0, 693.0), 10.0, 60.0, 10.0, 598.0);
        host.open();
        settle(&mut host);
        let frame = host.frame().unwrap();
        assert!(frame.panel.y + frame.panel.height <= 598.0 - 12.0 + 0.01);
        let last = frame.nav.last().unwrap().rect;
        assert!(last.y + last.height <= frame.panel.y + frame.panel.height - PADDING + 0.5);
        let first = frame.nav.first().unwrap().rect;
        assert!(first.y >= frame.nav_area.y - 0.5);
        // More pages than the column holds even compacted: it scrolls, and
        // the wheel brings the last page into view.
        let shown = frame.nav.iter().filter(|n| n.page.is_some()).count();
        if shown < PAGES.len() {
            assert!(frame.nav_max > 0.0);
            let a = frame.nav_area;
            host.wheel(a.x + 4.0, a.y + 4.0, 100.0);
            let frame = host.frame().unwrap();
            assert_eq!(frame.nav_scroll, frame.nav_max);
            assert_eq!(
                frame.nav.last().unwrap().page,
                Some(PAGES[PAGES.len() - 1].0)
            );
        }
    }

    #[test]
    fn the_keyboard_keeps_the_current_page_in_a_scrolled_navigation() {
        let mut host = SettingsHost::new();
        host.set_geometry((1353.0, 693.0), 10.0, 60.0, 10.0, 420.0);
        host.open();
        settle(&mut host);
        for _ in 0..PAGES.len() {
            host.key(SettingsKey::Down);
        }
        settle(&mut host);
        let frame = host.frame().unwrap();
        assert_eq!(frame.nav_max, 0.0, "the Agnosix nav is a two-column list");
        assert!(
            frame.nav.iter().any(|n| n.current),
            "the current page is marked"
        );
    }

    #[test]
    fn full_motion_slides_out_and_settles_without_input() {
        let mut host = host();
        host.open();
        let t0 = Instant::now();
        let mut frames = 0;
        while host.tick(t0 + std::time::Duration::from_millis(16 * frames), false) {
            frames += 1;
            assert!(frames < 200);
        }
        assert!(frames > 5);
        let height = 0.72 * (VIEWPORT.1 - 20.0);
        assert_eq!(host.frame().unwrap().panel.y, VIEWPORT.1 - 107.0 - height);
    }

    #[test]
    fn keys_move_through_pages_and_escape_closes() {
        let mut host = host();
        host.open();
        assert!(
            !host.key(SettingsKey::Up).changed,
            "clamped at the first page"
        );
        assert!(host.key(SettingsKey::Down).changed);
        assert!(host.key(SettingsKey::Tab).changed);
        // Q13: the catalogue's third page is Network (Connectivity) after Wallpaper.
        assert_eq!(host.page(), PageId::Network);
        host.key(SettingsKey::BackTab);
        assert_eq!(host.page(), PageId::WallpaperAndStyle);
        assert!(host.key(SettingsKey::Escape).closed);
        assert!(
            !host.key(SettingsKey::Down).consumed,
            "keys belong to an open panel"
        );
    }

    #[test]
    fn a_click_selects_a_page_the_close_control_closes_and_outside_closes() {
        let mut host = host();
        host.open();
        settle(&mut host);
        let frame = host.frame().unwrap();
        let bar = frame
            .nav
            .iter()
            .find(|n| n.page == Some(PageId::Bar))
            .unwrap()
            .rect;
        let (x, y) = (bar.x + 20.0, bar.y + 10.0);
        host.pointer_down(x, y);
        assert!(host.pointer_up(x, y).changed);
        assert_eq!(host.page(), PageId::Bar);
        let close = host.frame().unwrap().close;
        host.pointer_down(close.x + 5.0, close.y + 5.0);
        assert!(host.pointer_up(close.x + 5.0, close.y + 5.0).closed);
        let mut host2 = self::host();
        host2.open();
        settle(&mut host2);
        assert!(host2.pointer_down(5.0, 700.0).closed);
    }

    #[test]
    fn a_click_on_a_control_reports_its_action_only() {
        let mut host = host();
        host.set_lines(vec![
            SettingsLine::Choice {
                label: "Always visible".into(),
                value: "Default".into(),
                action: SettingsAction::CyclePersistent,
            },
            SettingsLine::Stepper {
                label: "Workspaces shown".into(),
                value: "5".into(),
                down: SettingsAction::WorkspaceCountDown,
                up: SettingsAction::WorkspaceCountUp,
            },
        ]);
        host.open();
        settle(&mut host);
        let frame = host.frame().unwrap();
        let click = |host: &mut SettingsHost, r: Rect| {
            host.pointer_down(r.x + 4.0, r.y + 4.0);
            host.pointer_up(r.x + 4.0, r.y + 4.0).action
        };
        let choice = frame.lines[0].buttons[0].0;
        assert_eq!(
            click(&mut host, choice),
            Some(SettingsAction::CyclePersistent)
        );
        let up = frame.lines[1].buttons[1].0;
        assert_eq!(click(&mut host, up), Some(SettingsAction::WorkspaceCountUp));
        let label = frame.lines[0].rect;
        assert_eq!(click(&mut host, label), None, "the label is not a control");
    }

    #[test]
    fn a_narrow_panel_keeps_labels_legible() {
        let mut host = SettingsHost::new();
        host.set_geometry((513.0, 933.0), 10.0, 60.0, 10.0, 850.0);
        host.set_lines(vec![SettingsLine::Choice {
            label: "Always visible".into(),
            value: "Default".into(),
            action: SettingsAction::CyclePersistent,
        }]);
        host.open();
        settle(&mut host);
        let frame = host.frame().unwrap();
        let line = &frame.lines[0];
        assert!(line.buttons[0].0.width <= line.rect.width * 0.4 + 0.01);
        assert!(
            frame.nav_area.width <= frame.panel.width,
            "the responsive nav fits the floating panel"
        );
        assert!(frame.page_area.width > 150.0, "{}", frame.page_area.width);
    }

    #[test]
    fn the_keyboard_reaches_and_activates_page_controls() {
        let mut host = host();
        host.set_lines(vec![
            SettingsLine::Choice {
                label: "Always visible".into(),
                value: "Default".into(),
                action: SettingsAction::CyclePersistent,
            },
            SettingsLine::Stepper {
                label: "Workspaces shown".into(),
                value: "5".into(),
                down: SettingsAction::WorkspaceCountDown,
                up: SettingsAction::WorkspaceCountUp,
            },
        ]);
        host.open();
        settle(&mut host);
        assert_eq!(
            host.key(SettingsKey::Activate).action,
            None,
            "Enter on the nav enters the page"
        );
        assert!(host.focus_in_page());
        let frame = host.frame().unwrap();
        assert_eq!(
            frame.focused.map(|f| f.1),
            Some(SettingsAction::CyclePersistent)
        );
        assert_eq!(
            host.key(SettingsKey::Activate).action,
            Some(SettingsAction::CyclePersistent)
        );
        host.key(SettingsKey::Down);
        host.key(SettingsKey::Down);
        assert_eq!(
            host.key(SettingsKey::Activate).action,
            Some(SettingsAction::WorkspaceCountUp)
        );
        // A refresh with the same controls keeps the focus.
        host.set_lines(vec![
            SettingsLine::Choice {
                label: "Always visible".into(),
                value: "On".into(),
                action: SettingsAction::CyclePersistent,
            },
            SettingsLine::Stepper {
                label: "Workspaces shown".into(),
                value: "6".into(),
                down: SettingsAction::WorkspaceCountDown,
                up: SettingsAction::WorkspaceCountUp,
            },
        ]);
        assert_eq!(
            host.key(SettingsKey::Activate).action,
            Some(SettingsAction::WorkspaceCountUp)
        );
        assert!(host.key(SettingsKey::Escape).changed);
        assert!(
            !host.focus_in_page(),
            "Escape in the page returns to the nav"
        );
        assert!(host.is_open());
        assert!(host.key(SettingsKey::Escape).closed);
    }

    #[test]
    fn a_long_page_scrolls_inside_its_area() {
        let mut host = host();
        host.set_lines(
            (0..60)
                .map(|i| SettingsLine::Caption(format!("line {i}")))
                .collect(),
        );
        host.open();
        settle(&mut host);
        let area = host.frame().unwrap().page_area;
        let out = host.wheel(area.x + 10.0, area.y + 10.0, 3.0);
        assert!(out.changed);
        let first = &host.frame().unwrap().lines[0];
        assert!(first.rect.y < area.y + 1.0);
        assert_ne!(first.line.label(), "line 0");
    }

    #[test]
    fn a_fixed_module_place_is_no_button_and_keeps_its_arrows() {
        use crate::deck_modules::DeckModuleId as M;
        let line = |fixed| SettingsLine::Module {
            icon: "settings".into(),
            label: "Settings".into(),
            detail: String::new(),
            place: "Always in the Deck · 1".into(),
            actions: Some([
                SettingsAction::DeckModulePin(M::Settings),
                SettingsAction::DeckModuleOrder(M::Settings, -1),
                SettingsAction::DeckModuleOrder(M::Settings, 1),
            ]),
            fixed,
        };
        let rect = Rect::new(0.0, 0.0, 600.0, 52.0);
        let free: Vec<_> = line_buttons(&line(false), rect)
            .into_iter()
            .map(|(_, a)| a)
            .collect();
        assert_eq!(free.len(), 3);
        assert_eq!(free[0], SettingsAction::DeckModulePin(M::Settings));
        let fixed = line_buttons(&line(true), rect);
        assert_eq!(
            fixed.iter().map(|(_, a)| *a).collect::<Vec<_>>(),
            vec![
                SettingsAction::DeckModuleOrder(M::Settings, -1),
                SettingsAction::DeckModuleOrder(M::Settings, 1),
            ],
            "no place to press and be refused"
        );
        // The arrows stand where they stand on a free line.
        let free_rects = line_buttons(&line(false), rect);
        assert_eq!(fixed[0].0, free_rects[1].0);
        assert_eq!(fixed[1].0, free_rects[2].0);
    }

    #[test]
    fn deck_rows_wrap_like_the_mockups_flex_rows() {
        use crate::settings_pages::{LiveControl, SegmentOption, SettingsAction, SurfaceSetting};
        let action = SettingsAction::CycleDeckHides;
        let option = |label: &str| SegmentOption {
            label: label.to_owned(),
            active: false,
            action,
        };
        let card_form = SettingsLine::Segment {
            label: "Card form".into(),
            hint: Some(
                "A square tile, a playing card, or a tall tarot card bearing its name.".into(),
            ),
            options: vec![option("Tile"), option("Card"), option("Tarot")],
        };
        let row = deck_row(&card_form, 360.0);
        assert!(row.beside, "the card form segment stands beside its label");
        assert!(
            (row.control_x
                + segment_width(match &card_form {
                    SettingsLine::Segment { options, .. } => options,
                    _ => unreachable!(),
                })
                - 360.0)
                .abs()
                < 0.01
        );
        assert!(row.hint.is_some());

        let edge = SettingsLine::Segment {
            label: "Deck edge".into(),
            hint: Some("Here: at the bottom.".into()),
            options: vec![
                option("Auto"),
                option("Bottom"),
                option("Top"),
                option("Left"),
                option("Right"),
            ],
        };
        let row = deck_row(&edge, 360.0);
        assert!(!row.beside, "five edge choices wrap under the label");
        assert_eq!(row.control_x, 0.0);

        let slider = |label: &str, hint: Option<&str>| SettingsLine::Slider {
            label: label.into(),
            hint: hint.map(str::to_owned),
            value: "48 px".into(),
            fraction: 0.3,
            down: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCardSize, -1)),
            up: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCardSize, 1)),
            compact: hint.is_none(),
            disabled: false,
        };
        let card_size = deck_row(&slider("Card size", None), 360.0);
        assert!(card_size.beside);
        assert_eq!(card_size.label_y, 11.0);
        assert_eq!(card_size.control_y, 4.0);
        assert_eq!(card_size.height, 40.0);
        let magnify = deck_row(&slider("Magnification on hover", None), 360.0);
        assert!(!magnify.beside, "a long label wraps the range under it");
        assert!(magnify.height > 40.0);

        let toggle = SettingsLine::Toggle {
            label: "Name on hover".into(),
            hint: Some("A tab of the matter, over the hovered card, carries its name.".into()),
            on: true,
            action,
        };
        let row = deck_row(&toggle, 360.0);
        assert!(row.beside);
        assert_eq!(row.control_x, 360.0 - 48.0);
    }
    #[test]
    fn the_current_nav_row_joins_the_page_card_when_it_touches_it() {
        let page = Rect::new(560.0, 100.0, 300.0, 600.0);
        let gap = 16.0;
        let nav = vec![
            NavPaint {
                category: None,
                page: Some(PageId::Appearance),
                rect: Rect::new(60.0, 120.0, 191.0, 32.0),
                current: false,
            },
            NavPaint {
                category: None,
                page: Some(PageId::Deck),
                rect: Rect::new(60.0, 160.0, 191.0, 32.0),
                current: true,
            },
            NavPaint {
                category: None,
                page: Some(PageId::Controls),
                rect: Rect::new(267.0, 120.0, 191.0, 32.0),
                current: false,
            },
            NavPaint {
                category: None,
                page: Some(PageId::About),
                rect: Rect::new(267.0, 160.0, 191.0, 32.0),
                current: false,
            },
        ];
        // The current row in the first column does not touch the page card.
        assert!(nav_join_for(&nav, page, gap).is_none());
        // In the last column its right edge is 16 px from the page card:
        // the bridge spans exactly that gap at the row's height.
        let mut last_column = nav.clone();
        last_column[1].rect.x = 321.0; // right = 512, page.x - 16 = 544? fix below
        last_column[1].rect.x = 560.0 - gap - 191.0;
        let join = nav_join_for(&last_column, page, gap).expect("join bridge");
        assert_eq!(join.rect.x, 560.0 - gap);
        assert_eq!(join.rect.width, gap);
        assert_eq!(join.rect.y, last_column[1].rect.y);
        assert_eq!(join.rect.height, last_column[1].rect.height);
        // Scrolled out of the page card's vertical span, no bridge.
        last_column[1].rect.y = 700.0;
        assert!(nav_join_for(&last_column, page, gap).is_none());
    }
}
