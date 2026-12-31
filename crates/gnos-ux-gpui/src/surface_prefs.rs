//! SET-02A: the operator's settings for the surfaces.
//!
//! Every value a surface used to hard-code is a setting with that value as
//! its default, in `~/.config/gnosix/surfaces.json`. Surfaces read them
//! through [`current`], which re-reads the file when it changed (checked at
//! most twice a second); tests always see the defaults.

use crate::motion_contracts::{
    ContractPath, ContractTurn, MotionContract, MotionOverride, MotionRegistry,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::RwLock;
use std::time::{Duration, Instant, SystemTime};

/// The OSD's lives a control offers, in milliseconds.
pub const OSD_DWELL_PRESETS: [u32; 6] = [800, 1200, 1600, 2500, 4000, 6000];
/// The holds a control offers, in milliseconds.
pub const HOLD_PRESETS: [u32; 5] = [500, 700, 1000, 1500, 2000];
/// SET-02D: the dashboard's widths a control offers, in pixels.
pub const DASHBOARD_WIDTH_PRESETS: [u32; 5] = [440, 480, 520, 600, 680];
/// SET-02D: the desktop modules' sizes a control offers, in percent.
/// WS-02: how many windows a workspace lists in the workspaces panel.
pub const WORKSPACE_WINDOWS_PRESETS: [u32; 6] = [2, 3, 4, 6, 8, 12];
pub const MODULE_SCALE_PRESETS: [u32; 7] = [50, 75, 100, 125, 150, 175, 200];
/// The shell's opacities a control offers, in percent.
pub const SHELL_OPACITY_PRESETS: [u32; 6] = [40, 55, 70, 85, 95, 100];
/// The module layers' opacities a control offers, in percent.
pub const LAYER_OPACITY_PRESETS: [u32; 6] = [0, 20, 40, 60, 80, 100];

/// SET-02B: the surfaces painted in the shell's material that may take
/// their own opacity, by slug, with their label.
#[rustfmt::skip]
pub const MATERIAL_SURFACES: [(&str, &str); 8] = [
    (
        "popouts",
        "Bar popouts and dashboard", // i18n
    ),
    (
        "utilities",
        "Utilities", // i18n
    ),
    (
        "osd",
        "On-screen display", // i18n
    ),
    (
        "session",
        "Session", // i18n
    ),
    (
        "toasts",
        "Notification toasts", // i18n
    ),
    (
        "centre",
        "Notification centre", // i18n
    ),
    (
        "settings",
        "Settings", // i18n
    ),
    (
        "workspaces",
        "Workspace manager", // i18n
    ),
];

/// SET-02C: the Bar's modules a short edge can hide, by slug, with their
/// label, in the default order they give way.
#[rustfmt::skip]
pub const BAR_MODULES: [(&str, &str); 7] = [
    (
        "active_window",
        "Active window", // i18n
    ),
    (
        "tray",
        "Tray", // i18n
    ),
    (
        "workspaces",
        "Workspaces", // i18n
    ),
    (
        "clock",
        "Clock", // i18n
    ),
    (
        "status_icons",
        "Status icons", // i18n
    ),
    (
        "logo",
        "Logo", // i18n
    ),
    (
        "power",
        "Power", // i18n
    ),
];

/// SET-02C: what the Bar does on an edge too short for its modules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BarFitPrefs {
    /// Hide modules until the rest fit (otherwise they run off the edge).
    pub hide_what_does_not_fit: bool,
    /// The order modules give way in, by slug.
    pub give_way: Vec<String>,
}

impl Default for BarFitPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl BarFitPrefs {
    /// Hide, in the default order (`give_way` empty).
    pub const DEFAULT: Self = Self {
        hide_what_does_not_fit: true,
        give_way: Vec::new(),
    };

    pub fn is_valid(&self) -> bool {
        self.give_way.len() <= BAR_MODULES.len()
            && self
                .give_way
                .iter()
                .all(|s| BAR_MODULES.iter().any(|(slug, _)| slug == s))
            && self.give_way.iter().collect::<BTreeSet<_>>().len() == self.give_way.len()
    }

    /// Every module in order: the operator's, then any they left out.
    pub fn order(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = self
            .give_way
            .iter()
            .filter_map(|s| {
                BAR_MODULES
                    .iter()
                    .find(|(slug, _)| slug == s)
                    .map(|(slug, _)| *slug)
            })
            .collect();
        for (slug, _) in BAR_MODULES {
            if !out.contains(&slug) {
                out.push(slug);
            }
        }
        out
    }

    /// Move a module one place earlier (-1) or later (1) in the order.
    pub fn move_module(&mut self, slug: &str, dir: i8) {
        let mut order: Vec<String> = self.order().into_iter().map(str::to_owned).collect();
        if let Some(at) = order.iter().position(|s| s == slug) {
            let to = (at as isize + isize::from(dir.signum())).clamp(0, order.len() as isize - 1);
            order.swap(at, to as usize);
        }
        self.give_way = order;
    }

    /// The modules in the order they give way.
    pub fn give_way_entries(&self) -> Vec<crate::reference_bar::IdleBarEntry> {
        use crate::reference_bar::IdleBarEntry as E;
        self.order()
            .into_iter()
            .map(|slug| match slug {
                "active_window" => E::ActiveWindow,
                "tray" => E::Tray,
                "workspaces" => E::Workspaces,
                "clock" => E::Clock,
                "status_icons" => E::StatusIcons,
                "logo" => E::Logo,
                _ => E::Power,
            })
            .collect()
    }
}

/// FOCUS-01D: what a surface opened by the pointer does when one opened
/// deliberately (a click, a command) is out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfacesMeeting {
    /// It does not come out over it.
    #[default]
    OneAtATime,
    /// Both stay out; the deliberate one stands back into its edge.
    MakeRoom,
    /// Both stay out; the pointer's one above, with its own outline.
    Layer,
}

impl SurfacesMeeting {
    pub const ALL: [Self; 3] = [Self::OneAtATime, Self::MakeRoom, Self::Layer];

    pub fn label(self) -> &'static str {
        match self {
            Self::OneAtATime => "One at a time", // i18n
            Self::MakeRoom => "Make room",       // i18n
            Self::Layer => "Layer",              // i18n
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|m| *m == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// BEHAVIOUR-01: how long the pointer rests before a surface comes out, and
/// how long it may be away before it goes back in, ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timing {
    pub dwell_ms: u32,
    pub grace_ms: u32,
}

impl Timing {
    pub const fn new(dwell_ms: u32, grace_ms: u32) -> Self {
        Self { dwell_ms, grace_ms }
    }

    fn is_valid(&self) -> bool {
        self.dwell_ms <= 2000 && self.grace_ms <= 2000
    }
}

pub const DWELL_PRESETS: [u32; 9] = [0, 60, 120, 180, 250, 350, 500, 750, 1000];
pub const GRACE_PRESETS: [u32; 7] = [0, 120, 200, 280, 400, 600, 1000];
pub const AIM_SLACK_PRESETS: [u32; 9] = [0, 4, 8, 12, 16, 24, 32, 48, 64];
pub const AIM_SPEED_PRESETS: [u32; 7] = [50, 100, 150, 200, 300, 500, 800];
pub const AIM_WINDOW_PRESETS: [u32; 8] = [40, 60, 80, 100, 140, 200, 300, 400];
pub const LAUNCH_FEEDBACK_PRESETS: [u32; 7] = [0, 5, 10, 15, 20, 30, 60];
/// WS-04: how often a window's live thumbnail may be taken again, ms.
pub const THUMBNAIL_REFRESH_PRESETS: [u32; 6] = [250, 500, 1000, 2000, 5000, 10_000];
/// SET-03: how long a press rests on a Bar module before it lifts, ms.
pub const LIFT_PRESS_PRESETS: [u32; 7] = [100, 200, 350, 500, 750, 1000, 1500];
/// SET-03: how far past the Bar a carried module goes before it hides, px.
pub const HIDE_REACH_PRESETS: [u32; 8] = [0, 16, 32, 48, 64, 96, 128, 240];
/// DECK-01D: how long the pointer rests on a Deck card before its sheet opens, ms.
pub const SHEET_DWELL_PRESETS: [u32; 8] = [0, 150, 250, 350, 450, 600, 800, 1000];
/// BAR-04B: the edge that brings a hidden Deck back, px.
pub const DECK_REVEAL_STRIP_PRESETS: [u32; 10] = [2, 4, 6, 8, 10, 12, 16, 24, 32, 48];
/// BAR-04B: the delay before a hidden Deck comes back, ms.
pub const DECK_REVEAL_DELAY_PRESETS: [u32; 9] = [0, 100, 150, 200, 300, 500, 800, 1000, 1500];
/// BAR-04B: the delay before the Deck hides again, ms.
pub const DECK_HIDE_DELAY_PRESETS: [u32; 8] = [0, 300, 600, 900, 1200, 1800, 2400, 3000];

/// WS-04: live window thumbnails in the workspaces panel.
///
/// The operator's decisions (2026-10-20): on by default; a deny-list whose
/// first entries are the sensitive applications `gnos_thumbnails::policy`
/// names. The operator's changes to that list are kept apart from it
/// (`excluded_added`, `excluded_removed`), so an entry a later Gnosix adds to
/// the default list reaches them too, unless they removed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ThumbnailPrefs {
    pub live: bool,
    pub refresh_ms: u32,
    pub excluded_added: BTreeSet<String>,
    pub excluded_removed: BTreeSet<String>,
}

impl Default for ThumbnailPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl ThumbnailPrefs {
    pub const DEFAULT: Self = Self {
        live: true,
        refresh_ms: 1000,
        excluded_added: BTreeSet::new(),
        excluded_removed: BTreeSet::new(),
    };

    fn is_valid(&self) -> bool {
        let entry_ok =
            |e: &String| !e.trim().is_empty() && e.len() <= 128 && !e.chars().any(char::is_control);
        (250..=10_000).contains(&self.refresh_ms)
            && self.excluded_added.len() <= 128
            && self.excluded_removed.len() <= 128
            && self.excluded_added.iter().all(entry_ok)
            && self.excluded_removed.iter().all(entry_ok)
    }

    pub fn refresh(&self) -> Duration {
        Duration::from_millis(self.refresh_ms.into())
    }

    /// The list in force: the default one, less what the operator removed,
    /// with what they added.
    pub fn excluded(&self) -> Vec<String> {
        let mut list: Vec<String> = gnos_thumbnails::policy::DEFAULT_EXCLUDED
            .iter()
            .filter(|e| !self.excluded_removed.contains(**e))
            .map(|e| (*e).to_owned())
            .collect();
        for e in &self.excluded_added {
            if !list.contains(e) {
                list.push(e.clone());
            }
        }
        list
    }

    /// The entry that keeps a window of this class from being captured.
    pub fn excluded_by(&self, class: &str, initial_class: &str) -> Option<String> {
        gnos_thumbnails::policy::excluded_by(&self.excluded(), class, initial_class)
            .map(str::to_owned)
    }

    /// Exclude `entry` (a class or a pattern) or, when it is in force, let
    /// it go.
    pub fn toggle(&mut self, entry: &str) {
        let default = gnos_thumbnails::policy::DEFAULT_EXCLUDED.contains(&entry);
        let in_force = self.excluded().iter().any(|e| e == entry);
        match (in_force, default) {
            (true, true) => {
                self.excluded_removed.insert(entry.to_owned());
            }
            (true, false) => {
                self.excluded_added.remove(entry);
            }
            (false, true) => {
                self.excluded_removed.remove(entry);
            }
            (false, false) => {
                self.excluded_added.insert(entry.to_owned());
            }
        }
    }
}

/// BEHAVIOUR-01: how the shell's surfaces answer the pointer (Settings ›
/// Shell › Behaviour). The defaults are what the shell did before the
/// operator could choose. Session is not here: it opens on a click only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BehaviourPrefs {
    pub workspaces: Timing,
    pub dashboard: Timing,
    /// Legacy (Q3, 2026-12-29): the per-status popouts were replaced by the
    /// single Utilities panel opened on a click of the status icons. Kept so
    /// an older `surfaces.json` still loads; no surface reads them.
    pub status_on_hover: bool,
    pub status: Timing,
    /// A tray item's menu opens when the pointer rests on it (else on a
    /// click).
    pub tray_on_hover: bool,
    pub tray: Timing,
    /// Sliding along the Bar from an open surface opens the neighbour at
    /// once (no delay).
    pub warm_handoff: bool,
    /// Surfaces read where the pointer is heading.
    pub aim: bool,
    pub aim_slack_px: u32,
    pub aim_min_speed: u32,
    pub aim_window_ms: u32,
    /// CURSOR-01B: how long, at most, the pointer says an application is
    /// starting (0: never), s.
    pub launch_feedback_s: u32,
    /// SET-03: how long a press rests on a Bar module before it lifts, ms.
    pub lift_press_ms: u32,
    /// SET-03: how far past the Bar a carried module may go before it
    /// hides, px.
    pub hide_reach_px: u32,
    /// DECK-01D: how long the pointer rests on a Deck card before its
    /// sheet opens, ms.
    pub sheet_dwell_ms: u32,
    /// BAR-04B: the edge that brings a hidden Deck back, px, and each
    /// direction's delay, ms.
    pub deck_reveal_strip_px: u32,
    pub deck_reveal_delay_ms: u32,
    pub deck_hide_delay_ms: u32,
}

impl Default for BehaviourPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl BehaviourPrefs {
    pub const DEFAULT: Self = Self {
        workspaces: Timing::new(0, 280),
        dashboard: Timing::new(0, 0),
        status_on_hover: true,
        status: Timing::new(0, 0),
        tray_on_hover: true,
        tray: Timing::new(180, 240),
        warm_handoff: true,
        aim: true,
        aim_slack_px: 12,
        aim_min_speed: 150,
        aim_window_ms: 100,
        launch_feedback_s: 15,
        lift_press_ms: 350,
        hide_reach_px: 48,
        sheet_dwell_ms: 450,
        deck_reveal_strip_px: 10,
        deck_reveal_delay_ms: 150,
        deck_hide_delay_ms: 600,
    };

    fn is_valid(&self) -> bool {
        [self.workspaces, self.dashboard, self.status, self.tray]
            .iter()
            .all(Timing::is_valid)
            && self.aim_slack_px <= 128
            && (10..=5000).contains(&self.aim_min_speed)
            && (20..=1000).contains(&self.aim_window_ms)
            && self.launch_feedback_s <= 120
            && (100..=1500).contains(&self.lift_press_ms)
            && self.hide_reach_px <= 240
            && self.sheet_dwell_ms <= 2000
            && (2..=48).contains(&self.deck_reveal_strip_px)
            && self.deck_reveal_delay_ms <= 1500
            && self.deck_hide_delay_ms <= 3000
    }

    /// How long a press rests on a Bar module before it lifts.
    pub fn lift_press(&self) -> Duration {
        Duration::from_millis(self.lift_press_ms.into())
    }

    /// How long the pointer rests on a Deck card before its sheet opens.
    pub fn sheet_dwell(&self) -> Duration {
        Duration::from_millis(self.sheet_dwell_ms.into())
    }

    /// The timing of one of the modules the page lists (0 workspaces, 1
    /// dashboard, 2 status popouts, 3 tray menus).
    pub fn timing_mut(&mut self, module: u8) -> Option<&mut Timing> {
        match module {
            0 => Some(&mut self.workspaces),
            1 => Some(&mut self.dashboard),
            2 => Some(&mut self.status),
            3 => Some(&mut self.tray),
            _ => None,
        }
    }

    pub fn timing(&self, module: u8) -> Option<Timing> {
        match module {
            0 => Some(self.workspaces),
            1 => Some(self.dashboard),
            2 => Some(self.status),
            3 => Some(self.tray),
            _ => None,
        }
    }
}

/// WS-03: how the workspaces panel shows the workspaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspacesView {
    /// Each workspace's miniature, its windows where they stand, in a grid.
    #[default]
    Map,
    /// The miniatures side by side, in one row.
    Strip,
    /// Each workspace and its windows, as a list.
    List,
}

impl WorkspacesView {
    pub const ALL: [Self; 3] = [Self::Map, Self::Strip, Self::List];

    pub fn label(self) -> &'static str {
        match self {
            Self::Map => "Map",     // i18n
            Self::Strip => "Strip", // i18n
            Self::List => "List",   // i18n
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|v| *v == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// WS-03: a miniature's height, px.
pub const WORKSPACE_TILE_PRESETS: [u32; 5] = [80, 100, 120, 160, 200];

/// WS-02: what brings the workspaces panel out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelOpening {
    /// The pointer resting on the module.
    #[default]
    Hover,
    /// A click on the workspace already shown (a click on another one
    /// still goes there).
    Click,
    /// Never: the module only switches workspaces.
    Never,
}

impl PanelOpening {
    pub const ALL: [Self; 3] = [Self::Hover, Self::Click, Self::Never];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hover => "When the pointer rests on the module", // i18n
            Self::Click => "On a click on the current workspace",  // i18n
            Self::Never => "Never",                                // i18n
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|o| *o == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// SET-02B: the shell's tint, as its two palette roles (surface, container).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tint {
    #[default]
    Neutral,
    Slate,
    Warm,
    Violet,
    Black,
    /// The mockup's light « Ivory » theme (Appearance › Tint).
    Ivory,
}

impl Tint {
    pub const ALL: [Self; 6] = [
        Self::Neutral,
        Self::Slate,
        Self::Warm,
        Self::Violet,
        Self::Black,
        Self::Ivory,
    ];

    /// The three choices the Appearance page offers (Agnosix M6).
    pub const APPEARANCE: [Self; 3] = [Self::Neutral, Self::Slate, Self::Ivory];

    pub fn appearance_label(self) -> &'static str {
        match self {
            Self::Neutral => "Graphite",    // i18n
            Self::Slate => "Product slate", // i18n
            Self::Ivory => "Ivory",         // i18n
            Self::Warm => "Warm",           // i18n
            Self::Violet => "Violet",       // i18n
            Self::Black => "Black",         // i18n
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral", // i18n
            Self::Slate => "Slate",     // i18n
            Self::Warm => "Warm",       // i18n
            Self::Violet => "Violet",   // i18n
            Self::Black => "Black",     // i18n
            Self::Ivory => "Ivory",     // i18n
        }
    }

    /// (surface, surface container), opaque. Neutral is the Agnosix
    /// dark tokens (`surface #191d22`, `surface-2 #252b31`), the maquette's
    /// `graphite` matter; the other tints keep their tinted roles.
    pub fn palette(self) -> ([u8; 3], [u8; 3]) {
        match self {
            Self::Neutral => ([0x19, 0x1d, 0x22], [0x25, 0x2b, 0x31]),
            Self::Slate => ([0x0d, 0x12, 0x18], [0x25, 0x2b, 0x31]),
            Self::Warm => ([0x18, 0x14, 0x12], [0x26, 0x20, 0x1d]),
            Self::Violet => ([0x16, 0x12, 0x1d], [0x23, 0x1e, 0x2d]),
            Self::Black => ([0x08, 0x08, 0x0a], [0x14, 0x14, 0x17]),
            Self::Ivory => ([0xf4, 0xef, 0xe6], [0xe4, 0xdd, 0xd0]),
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|t| *t == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// SET-02B: the shell's material: the Bar, the frame and every surface
/// fused to them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct MaterialPrefs {
    /// Translucent (the observed reference) or opaque.
    pub translucent: bool,
    /// The shell's opacity when translucent, in percent.
    pub shell_opacity_pct: u32,
    /// The module containers' opacity over it, in percent.
    pub layer_opacity_pct: u32,
    pub tint: Tint,
    /// Ask the compositor to blur what lies behind the shell.
    pub blur: bool,
    /// How the blur is bounded to what the shell paints.
    pub blur_mask: BlurMask,
    /// A surface's own opacity, by slug (absent: the shell's).
    pub surface_opacity_pct: BTreeMap<String, u32>,
    /// SHELL-FIELD-01: the frame, the Bar and the revealed surfaces are
    /// painted as one shape.
    pub shell_field: bool,
    /// Agnosix M6 Appearance: the wallpaper blur radius in pixels (0–48).
    pub blur_radius_px: u32,
    /// The material's edge light, in hundredths (0–100, shown 0.36).
    pub edge_light_bp: u32,
    /// The material's light, in percent (0–100, shown 0.00–1.00).
    pub light_pct: u32,
    /// The light's direction in degrees (0–360, step 15).
    pub light_angle_deg: u32,
    /// The material's grain, in hundredths (0–12, shown 0.00–0.12).
    pub grain_bp: u32,
    /// The material's glass thickness in pixels (0–24).
    pub glass_px: u32,
}

/// SHELL-FIELD-01: how the blur behind the shell is bounded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlurMask {
    /// The compositor masks the blur with the alpha the shell paints, pixel
    /// for pixel and in the same frame (Hyprland's `ignore_alpha` on the
    /// scene's layer, asserted by Gnosix).
    #[default]
    Pixels,
    /// Gnosix sends rectangles inside each surface's shape (the blur
    /// protocol): a staircase within 2 px of the curved edges.
    Regions,
}

impl BlurMask {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pixels => "Painted pixels", // i18n
            Self::Regions => "Rectangles",    // i18n
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Pixels => Self::Regions,
            Self::Regions => Self::Pixels,
        }
    }
}

impl Default for MaterialPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl MaterialPrefs {
    /// The Agnosix material: translucent, 84 % shell
    /// (`matOpacity` in `gnu6/desk`), 40 % layers.
    pub const DEFAULT: Self = Self {
        translucent: true,
        shell_opacity_pct: 84,
        layer_opacity_pct: 40,
        tint: Tint::Neutral,
        blur: true,
        blur_mask: BlurMask::Pixels,
        surface_opacity_pct: BTreeMap::new(),
        shell_field: true,
        blur_radius_px: 22,
        edge_light_bp: 36,
        light_pct: 0,
        light_angle_deg: 315,
        grain_bp: 0,
        glass_px: 0,
    };

    pub fn is_valid(&self) -> bool {
        (20..=100).contains(&self.shell_opacity_pct)
            && self.layer_opacity_pct <= 100
            && self.blur_radius_px <= 48
            && self.edge_light_bp <= 100
            && self.light_pct <= 100
            && self.light_angle_deg <= 360
            && self.grain_bp <= 12
            && self.glass_px <= 24
            && self.surface_opacity_pct.len() <= MATERIAL_SURFACES.len()
            && self.surface_opacity_pct.iter().all(|(k, v)| {
                MATERIAL_SURFACES.iter().any(|(slug, _)| slug == k) && (20..=100).contains(v)
            })
    }

    /// A surface's opacity (0–1), when it differs from the shell's.
    pub fn surface_alpha(&self, slug: &str) -> Option<f32> {
        if !self.translucent {
            return None;
        }
        self.surface_opacity_pct
            .get(slug)
            .map(|pct| *pct as f32 / 100.0)
    }

    /// The next step of a surface's opacity: the shell's, then each preset.
    pub fn step_surface(&mut self, slug: &str, dir: i8) {
        let current = self.surface_opacity_pct.get(slug).copied();
        let next = match (current, dir.signum()) {
            (None, 1) => Some(SHELL_OPACITY_PRESETS[0]),
            (None, _) => None,
            (Some(p), -1) if p <= SHELL_OPACITY_PRESETS[0] => None,
            (Some(p), _) => Some(step_preset(&SHELL_OPACITY_PRESETS, p, dir)),
        };
        match next {
            Some(p) => self.surface_opacity_pct.insert(slug.to_owned(), p),
            None => self.surface_opacity_pct.remove(slug),
        };
    }
}

/// SET-03/ADR-001: the shell's material spring, on the Advanced page. The
/// presets are the mockup's (Agnosix M6), in the shell's units; `Regle`
/// (Réglé) uses the stored stiffness, damping and mass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialSpring {
    Net,
    Souple,
    Vif,
    Lourd,
    #[default]
    Regle,
}

impl MaterialSpring {
    pub const ALL: [Self; 5] = [Self::Net, Self::Souple, Self::Vif, Self::Lourd, Self::Regle];

    pub fn label(self) -> &'static str {
        match self {
            Self::Net => "Crisp",     // i18n
            Self::Souple => "Supple", // i18n
            Self::Vif => "Brisk",     // i18n
            Self::Lourd => "Heavy",   // i18n
            Self::Regle => "Custom",  // i18n
        }
    }

    /// The preset's (stiffness, damping tenths, mass tenths).
    pub const fn preset(self) -> Option<(u32, u32, u32)> {
        match self {
            Self::Net => Some((600, 490, 10)),
            Self::Souple => Some((380, 312, 10)),
            Self::Vif => Some((900, 420, 10)),
            Self::Lourd => Some((500, 632, 20)),
            Self::Regle => None,
        }
    }

    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }
}

/// ADR-001 (Advanced › Cadre › Coins du trou): the hole's corner curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoleCorner {
    #[default]
    Circular,
    Continuous,
}

impl HoleCorner {
    pub fn label(self) -> &'static str {
        match self {
            Self::Circular => "Circular",     // i18n
            Self::Continuous => "Continuous", // i18n
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Circular => Self::Continuous,
            Self::Continuous => Self::Circular,
        }
    }

    pub fn shape(self) -> gnos_ux_surface::grammar::shell_field::CornerShape {
        match self {
            Self::Circular => gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
            Self::Continuous => gnos_ux_surface::grammar::shell_field::CornerShape::Continuous,
        }
    }
}

/// Agnosix (Bar › Spread): the modules in the three zones or spaced evenly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarSpread {
    #[default]
    Zones,
    Justify,
}

impl BarSpread {
    pub const ALL: [Self; 2] = [Self::Zones, Self::Justify];

    pub fn label(self) -> &'static str {
        match self {
            Self::Zones => "In zones",    // i18n
            Self::Justify => "Justified", // i18n
        }
    }
}

/// Agnosix (Bar › Display): the Bar always out, or revealed on hover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarRevealMode {
    #[default]
    Hover,
    Always,
}

impl BarRevealMode {
    pub const ALL: [Self; 2] = [Self::Hover, Self::Always];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hover => "On hover", // i18n
            Self::Always => "Always",  // i18n
        }
    }
}

/// Agnosix (Bar › Panels): one envelope following the modules, or one panel
/// per module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarPanelsMode {
    #[default]
    Envelope,
    PerModule,
}

impl BarPanelsMode {
    pub const ALL: [Self; 2] = [Self::Envelope, Self::PerModule];

    pub fn label(self) -> &'static str {
        match self {
            Self::Envelope => "One envelope",    // i18n
            Self::PerModule => "One per module", // i18n
        }
    }
}

/// Agnosix (Bar › Panels): a module's panel opens on hover or on click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarPanelOpenMode {
    #[default]
    Hover,
    Click,
}

impl BarPanelOpenMode {
    pub const ALL: [Self; 2] = [Self::Hover, Self::Click];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hover => "On hover", // i18n
            Self::Click => "On click", // i18n
        }
    }
}

/// Agnosix (Bar › Beyond the v2): the Session cube's entrance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogoAnim {
    #[default]
    Lid,
    Spin,
    None,
}

impl LogoAnim {
    pub const ALL: [Self; 3] = [Self::Lid, Self::Spin, Self::None];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lid => "Lid",   // i18n
            Self::Spin => "Spin", // i18n
            Self::None => "None", // i18n
        }
    }
}

/// Agnosix (Réglages › Bar): the Bar's display, panels and beyond-v2 tracks.
/// The modules' places stay in the profile's Bar layout and the Deck store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BarPrefs {
    pub spread: BarSpread,
    pub thickness_px: u32,
    pub reveal: BarRevealMode,
    pub reveal_reserves: bool,
    pub hide_ms: u32,
    pub panels: BarPanelsMode,
    pub panel_open: BarPanelOpenMode,
    pub panel_dwell_ms: u32,
    pub corner_snap: bool,
    pub corner_snap_px: u32,
    pub env_glide: bool,
    pub bumps: bool,
    pub direct: bool,
    pub bud: bool,
    pub drops: bool,
    pub logo_anim: LogoAnim,
}

impl Default for BarPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl BarPrefs {
    pub const DEFAULT: Self = Self {
        spread: BarSpread::Zones,
        thickness_px: 60,
        reveal: BarRevealMode::Hover,
        reveal_reserves: false,
        hide_ms: 450,
        panels: BarPanelsMode::Envelope,
        panel_open: BarPanelOpenMode::Hover,
        panel_dwell_ms: 180,
        corner_snap: true,
        corner_snap_px: 40,
        env_glide: true,
        bumps: false,
        direct: false,
        bud: false,
        drops: false,
        logo_anim: LogoAnim::Lid,
    };

    pub fn is_valid(&self) -> bool {
        (40..=72).contains(&self.thickness_px)
            && self.hide_ms <= 2000
            && self.panel_dwell_ms <= 800
            && self.corner_snap_px <= 120
    }
}

/// Agnosix (Advanced › Extrusion): how a surface comes out of its module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtrudeStyle {
    #[default]
    Pousse,
    Tige,
    Nappe,
}

impl ExtrudeStyle {
    pub const ALL: [Self; 3] = [Self::Pousse, Self::Tige, Self::Nappe];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pousse => "Push", // i18n
            Self::Tige => "Stem",   // i18n
            Self::Nappe => "Sheet", // i18n
        }
    }
}

/// Agnosix (Advanced › Extrusion): how the content rides the growing matter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtrudeContent {
    #[default]
    Porte,
    Decouvre,
}

impl ExtrudeContent {
    pub const ALL: [Self; 2] = [Self::Porte, Self::Decouvre];

    pub fn label(self) -> &'static str {
        match self {
            Self::Porte => "Carried",      // i18n
            Self::Decouvre => "Uncovered", // i18n
        }
    }
}

/// Agnosix (Advanced › Cadre): how the matter is painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatterRender {
    #[default]
    Webgl,
    Svg,
}

impl MatterRender {
    pub const ALL: [Self; 2] = [Self::Webgl, Self::Svg];

    pub fn label(self) -> &'static str {
        match self {
            Self::Webgl => "WebGL",
            Self::Svg => "SVG",
        }
    }
}

/// ADR-001 (Advanced › Matière and Cadre): the shell's shape around the
/// screen. Every value is the native constant it replaces, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ShapePrefs {
    /// Congé (the joint fillet), 16..=32, default 30 (`JOINT_FILLET`).
    pub joint_fillet_px: u32,
    /// Épaisseur du cadre, 4..=24, default 10 (`BORDER_THICKNESS`).
    pub frame_thickness_px: u32,
    /// Arrondi du cadre, 8..=40, default 25 (`BORDER_ROUNDING`).
    pub frame_rounding_px: u32,
    /// Marge autour des cartes, 4..=10, default 10 (the mockup's Deck gap).
    pub deck_gap_px: u32,
    /// Retrait des cartes du bord, 4..=24, default 10 (`deck::PAD`).
    pub deck_pad_px: u32,
    /// Coins du trou, default `Circular`.
    pub hole_corner: HoleCorner,
    /// Arrondi (bosses: rail entries and module tiles), 6..=12, default 10
    /// (`panel_rail::RADIUS`, the tiles' 10 px corners).
    pub round_px: u32,
}

impl Default for ShapePrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl ShapePrefs {
    pub const DEFAULT: Self = Self {
        joint_fillet_px: 30,
        frame_thickness_px: 10,
        frame_rounding_px: 25,
        deck_gap_px: 10,
        deck_pad_px: 10,
        hole_corner: HoleCorner::Circular,
        round_px: 10,
    };

    pub const fn is_valid(&self) -> bool {
        self.joint_fillet_px >= 16
            && self.joint_fillet_px <= 32
            && self.frame_thickness_px >= 4
            && self.frame_thickness_px <= 24
            && self.frame_rounding_px >= 8
            && self.frame_rounding_px <= 40
            && self.deck_gap_px >= 4
            && self.deck_gap_px <= 10
            && self.deck_pad_px >= 4
            && self.deck_pad_px <= 24
            && self.round_px >= 6
            && self.round_px <= 12
    }

    fn step(value: &mut u32, dir: i8, min: u32, max: u32) {
        let next = *value as i32 + i32::from(dir.signum());
        *value = next.clamp(min as i32, max as i32) as u32;
    }

    pub fn step_joint_fillet(&mut self, dir: i8) {
        Self::step(&mut self.joint_fillet_px, dir, 16, 32);
    }

    pub fn step_frame_thickness(&mut self, dir: i8) {
        Self::step(&mut self.frame_thickness_px, dir, 4, 24);
    }

    pub fn step_frame_rounding(&mut self, dir: i8) {
        Self::step(&mut self.frame_rounding_px, dir, 8, 40);
    }

    pub fn step_deck_gap(&mut self, dir: i8) {
        Self::step(&mut self.deck_gap_px, dir, 4, 10);
    }

    pub fn step_deck_pad(&mut self, dir: i8) {
        Self::step(&mut self.deck_pad_px, dir, 4, 24);
    }

    pub fn step_hole_corner(&mut self) {
        self.hole_corner = self.hole_corner.toggled();
    }

    pub fn step_round(&mut self, dir: i8) {
        Self::step(&mut self.round_px, dir, 6, 12);
    }
}

/// ADR-001: the shell material spring. The defaults are what the shared
/// envelope did before it was a choice: critically damped, ω0 = 20 s⁻¹
/// (stiffness 400, damping 40, mass 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct MaterialSpringPrefs {
    pub preset: MaterialSpring,
    /// Stiffness, 50..=1500 by 10.
    pub stiffness: u32,
    /// Damping × 10, 0..=1200 by 5 (0..=120 by 0.5).
    pub damping_tenths: u32,
    /// Mass × 10, 2..=50 by 1 (0.2..=5 by 0.1).
    pub mass_tenths: u32,
}

impl Default for MaterialSpringPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl MaterialSpringPrefs {
    pub const DEFAULT: Self = Self {
        preset: MaterialSpring::Regle,
        stiffness: 400,
        damping_tenths: 400,
        mass_tenths: 10,
    };

    pub const fn is_valid(&self) -> bool {
        self.stiffness >= 50
            && self.stiffness <= 1500
            && self.stiffness.is_multiple_of(10)
            && self.damping_tenths <= 1200
            && self.damping_tenths.is_multiple_of(5)
            && self.mass_tenths >= 2
            && self.mass_tenths <= 50
    }

    /// The (stiffness, damping tenths, mass tenths) in force: the preset's
    /// or the stored custom values.
    pub const fn effective(&self) -> (u32, u32, u32) {
        match self.preset.preset() {
            Some(values) => values,
            None => (self.stiffness, self.damping_tenths, self.mass_tenths),
        }
    }

    pub fn spring_config(&self) -> in_gnu6_core::SpringConfig {
        let (stiffness, damping_tenths, mass_tenths) = self.effective();
        in_gnu6_core::SpringConfig {
            stiffness: f64::from(stiffness),
            damping: f64::from(damping_tenths) / 10.0,
            mass: f64::from(mass_tenths) / 10.0,
        }
    }

    /// The three custom values start from what was in force, then move by
    /// one step inside the bounds.
    fn custom(&mut self) -> (u32, u32, u32) {
        let (k, c, m) = self.effective();
        self.preset = MaterialSpring::Regle;
        self.stiffness = k;
        self.damping_tenths = c;
        self.mass_tenths = m;
        (k, c, m)
    }

    pub fn step_preset(&mut self) {
        self.preset = self.preset.next();
    }

    pub fn step_stiffness(&mut self, dir: i8) {
        let (k, _, _) = self.custom();
        let step = 10 * i32::from(dir.signum());
        self.stiffness = (k as i32 + step).clamp(50, 1500) as u32;
        self.stiffness -= self.stiffness % 10;
    }

    pub fn step_damping(&mut self, dir: i8) {
        let (_, c, _) = self.custom();
        let step = 5 * i32::from(dir.signum());
        self.damping_tenths = (c as i32 + step).clamp(0, 1200) as u32;
        self.damping_tenths -= self.damping_tenths % 5;
    }

    pub fn step_mass(&mut self, dir: i8) {
        let (_, _, m) = self.custom();
        let step = i32::from(dir.signum());
        self.mass_tenths = (m as i32 + step).clamp(2, 50) as u32;
    }
}

/// Agnosix M6 (Deck › Cartes and Composition): the card's form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardForm {
    Tile,
    #[default]
    Playing,
    Tarot,
}

impl CardForm {
    pub const ALL: [Self; 3] = [Self::Tile, Self::Playing, Self::Tarot];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Tile => "tile",
            Self::Playing => "playing",
            Self::Tarot => "tarot",
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// Agnosix M6: the card's face (the tile form has no face).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardFace {
    #[default]
    Ivory,
    Dark,
}

impl CardFace {
    pub const ALL: [Self; 2] = [Self::Ivory, Self::Dark];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Ivory => "ivory",
            Self::Dark => "dark",
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// Agnosix M6: the hand's composition (a row, or the fan).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckComposition {
    #[default]
    Row,
    Fan,
}

impl DeckComposition {
    pub const ALL: [Self; 2] = [Self::Row, Self::Fan];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Fan => "fan",
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// Agnosix M6: the modules' form in the Deck row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleForm {
    #[default]
    Tokens,
    Cards,
    /// One « Modules » token that lists the modules in its sheet.
    Menu,
    /// Tokens while the hand leaves room, the menu once the hand and the
    /// cache take more than `DeckLookPrefs::ctx_share_bp` of the Deck band.
    Context,
}

impl ModuleForm {
    pub const ALL: [Self; 4] = [Self::Tokens, Self::Cards, Self::Menu, Self::Context];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Tokens => "tokens",
            Self::Cards => "cards",
            Self::Menu => "menu",
            Self::Context => "context",
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// Agnosix M6 (Deck › Groupes): what separates the hand, the modules and the
/// cache: a wider space, or a groove in the matter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckGroups {
    #[default]
    Space,
    Groove,
}

impl DeckGroups {
    pub const ALL: [Self; 2] = [Self::Space, Self::Groove];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Space => "space",
            Self::Groove => "groove",
        }
    }

    pub fn step(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|g| *g == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// Agnosix M6 (Deck › Cartes, Composition, Modules): the stored Deck look
/// beyond the wave's profile controls: card form/face/size, fan parameters,
/// the modules' form and the hover name tab.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DeckLookPrefs {
    pub card_form: CardForm,
    pub card_face: CardFace,
    pub card_size_px: u32,
    pub composition: DeckComposition,
    /// The fan's arc, in hundredths (0–100, shown 0.00–1.00).
    pub fan_arc_bp: u32,
    /// The fan's maximum rotation at the ends, in degrees (0–20).
    pub fan_rotation_deg: u32,
    /// The fan's centre lift, in pixels (0–30).
    pub fan_lift_px: u32,
    pub module_form: ModuleForm,
    /// A module token's side as a share of the card's smaller side, in
    /// hundredths (40–100; the 32 px minimum target still applies).
    pub module_scale_bp: u32,
    /// The hover name tab over a card.
    pub card_tab: bool,
    /// Its height, in pixels (18–40).
    pub tab_height_px: u32,
    /// ADR-017: windows leave the Deck its band along its edge.
    pub reserve_deck: bool,
    /// Tokens lie overlapped at rest until the pointer approaches them.
    pub tok_stack: bool,
    /// `ModuleForm::Context`: the share of the Deck band, in hundredths,
    /// the hand and the cache may take before the modules become the menu.
    pub ctx_share_bp: u32,
    /// What separates the Deck's groups.
    pub deck_groups: DeckGroups,
}

impl Default for DeckLookPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl DeckLookPrefs {
    pub const DEFAULT: Self = Self {
        card_form: CardForm::Playing,
        card_face: CardFace::Ivory,
        card_size_px: 48,
        composition: DeckComposition::Row,
        fan_arc_bp: 60,
        fan_rotation_deg: 9,
        fan_lift_px: 12,
        module_form: ModuleForm::Tokens,
        module_scale_bp: 66,
        card_tab: true,
        tab_height_px: 26,
        reserve_deck: false,
        tok_stack: true,
        ctx_share_bp: 55,
        deck_groups: DeckGroups::Space,
    };

    pub fn is_valid(&self) -> bool {
        (36..=72).contains(&self.card_size_px)
            && self.fan_arc_bp <= 100
            && self.fan_rotation_deg <= 20
            && self.fan_lift_px <= 30
            && (40..=100).contains(&self.module_scale_bp)
            && (18..=40).contains(&self.tab_height_px)
            && (30..=90).contains(&self.ctx_share_bp)
    }

    pub fn is_default(&self) -> bool {
        self == &Self::DEFAULT
    }
}

/// Q4 (M6): the AppStack's behaviour, set from the Deck page. The defaults
/// are what the mockup and the native shell did before they were choices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AppStackPrefs {
    /// Close the AppStack after a successful launch.
    pub close_on_launch: bool,
    /// A press on the Deck's hand keeps the AppStack open.
    pub keep_on_hand: bool,
    /// Mark the applications that have a window open.
    pub show_open: bool,
    /// Entry ids hidden from the AppStack.
    pub hidden_apps: BTreeSet<String>,
}

impl Default for AppStackPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl AppStackPrefs {
    pub const DEFAULT: Self = Self {
        close_on_launch: true,
        keep_on_hand: true,
        show_open: false,
        hidden_apps: BTreeSet::new(),
    };

    pub fn is_valid(&self) -> bool {
        self.hidden_apps.len() <= 256
            && self
                .hidden_apps
                .iter()
                .all(|id| !id.is_empty() && id.len() <= 256)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SurfacePrefs {
    /// The OSD shows volume, microphone and brightness changes.
    pub osd_shown: bool,
    /// How long it stays after the last change.
    pub osd_dwell_ms: u32,
    /// How long log out, reboot and power off are held.
    pub session_hold_ms: u32,
    /// Hovering the clock opens the dashboard (else a click does).
    pub dashboard_on_hover: bool,
    pub desktop_clock: bool,
    /// The desktop visualiser; off also stops its audio capture.
    pub desktop_visualiser: bool,
    /// The Utilities tiles hidden, by name (`wifi`, `bluetooth`, `mic`,
    /// `dnd`, `awake`).
    pub hidden_tiles: BTreeSet<String>,
    /// SET-02B: the shell's material.
    pub material: MaterialPrefs,
    /// SET-02C: the Bar on a short edge.
    pub bar_fit: BarFitPrefs,
    /// SET-02D: the dashboard's width, in pixels.
    pub dashboard_width: u32,
    /// The dashboard's tabs hidden, by slug (`dash`, `media`, `resources`);
    /// one always stays.
    pub dashboard_hidden_tabs: BTreeSet<String>,
    /// The desktop clock module's size, in percent, and its date line.
    pub clock_scale_pct: u32,
    pub clock_date: bool,
    /// Seconds on the desktop clock (the scene then wakes once a second).
    pub clock_seconds: bool,
    /// The desktop visualiser module's size, in percent.
    pub visualiser_scale_pct: u32,
    /// DICTATION-UX-02: the dictation bubble's form (0 companion, 1 on the
    /// microphone card, 2 screen corner) and the companion's distance from
    /// the pointer, px.
    pub dictation_bubble: u32,
    pub dictation_companion_gap_px: u32,
    /// WS-02: what brings the workspaces panel out, and how many windows
    /// each workspace lists there.
    pub workspaces_open: PanelOpening,
    pub workspaces_windows: u32,
    /// WS-03: how the panel shows them, and a miniature's height.
    pub workspaces_view: WorkspacesView,
    pub workspaces_tile_px: u32,
    /// FOCUS-01D: when a surface opened by the pointer meets one opened
    /// deliberately.
    pub surfaces_meeting: SurfacesMeeting,
    /// BEHAVIOUR-01: how the surfaces answer the pointer.
    pub behaviour: BehaviourPrefs,
    /// WS-04: live window thumbnails in the workspaces panel.
    pub thumbnails: ThumbnailPrefs,
    /// ADR-001: the shell's shape (Advanced › Matière and Cadre).
    pub shape: ShapePrefs,
    /// ADR-001: the shell's material spring (Advanced › Extrusion).
    pub material_spring: MaterialSpringPrefs,
    /// Agnosix (Réglages › Bar): spread, thickness, reveal, panels, beyond v2.
    pub bar: BarPrefs,
    /// Agnosix (Advanced › Extrusion): the extrusion style and content.
    pub extrude_style: ExtrudeStyle,
    pub extrude_content: ExtrudeContent,
    /// Agnosix (Advanced › Cadre): the matter's renderer.
    pub matter_render: MatterRender,
    /// Q4 (M6): the AppStack's behaviour, set from the Deck page.
    pub appstack: AppStackPrefs,
    /// Agnosix M6: the Deck's card forms, composition and modules.
    pub deck_look: DeckLookPrefs,
    /// ADR-025: the retile at launch, in ms (0 = jump), 0..=200 by 10.
    pub motion_retile_ms: u32,
    /// ADR-025: operator overrides of the declared motion contracts, keyed
    /// `from->to`; absent = declared defaults.
    pub motion: BTreeMap<String, MotionOverride>,
    /// ADR-025: the shortcut registry edited on Contrôles; absent = the
    /// declared default table (81 actions, 79 binds). The signed block of
    /// `hyprland.conf` is not written from here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcuts: Option<crate::shortcuts::ShortcutRegistry>,
    /// ADR-025: macros whose Joker sits in the Deck hand.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub shortcut_jokers: BTreeSet<String>,
    /// ADR-025: the last receipts of signed-block writes/rollbacks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shortcut_receipts: Vec<crate::shortcuts::Receipt>,
    /// Wave 3: the Bar's layout is locked (no drag, no Shift+arrows move).
    pub bar_layout_locked: bool,
    /// SET-03's former `advanced` map: accepted on read so an older
    /// `surfaces.json` still loads, and dropped on the next save. Each of
    /// its values went where its decision belongs: a design default, the
    /// Behaviour page, the Dictation page, or the shell's material.
    #[serde(default, skip_serializing, rename = "advanced")]
    pub former_advanced: BTreeMap<String, u32>,
}

impl Default for SurfacePrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl SurfacePrefs {
    /// The values the surfaces used to hard-code.
    pub const DEFAULT: Self = Self {
        osd_shown: true,
        osd_dwell_ms: 1600,
        session_hold_ms: 1000,
        dashboard_on_hover: true,
        desktop_clock: true,
        desktop_visualiser: true,
        hidden_tiles: BTreeSet::new(),
        material: MaterialPrefs::DEFAULT,
        bar_fit: BarFitPrefs::DEFAULT,
        dashboard_width: 520,
        dashboard_hidden_tabs: BTreeSet::new(),
        clock_scale_pct: 100,
        clock_date: true,
        clock_seconds: false,
        visualiser_scale_pct: 100,
        dictation_bubble: 0,
        dictation_companion_gap_px: 20,
        workspaces_open: PanelOpening::Hover,
        workspaces_windows: 6,
        workspaces_view: WorkspacesView::Map,
        workspaces_tile_px: 120,
        surfaces_meeting: SurfacesMeeting::OneAtATime,
        behaviour: BehaviourPrefs::DEFAULT,
        thumbnails: ThumbnailPrefs::DEFAULT,
        shape: ShapePrefs::DEFAULT,
        material_spring: MaterialSpringPrefs::DEFAULT,
        bar: BarPrefs::DEFAULT,
        extrude_style: ExtrudeStyle::Pousse,
        extrude_content: ExtrudeContent::Porte,
        matter_render: MatterRender::Webgl,
        appstack: AppStackPrefs::DEFAULT,
        deck_look: DeckLookPrefs::DEFAULT,
        motion_retile_ms: crate::motion_contracts::RETILE_DEFAULT_MS,
        motion: BTreeMap::new(),
        shortcuts: None,
        shortcut_jokers: BTreeSet::new(),
        shortcut_receipts: Vec::new(),
        bar_layout_locked: false,
        former_advanced: BTreeMap::new(),
    };

    pub fn is_valid(&self) -> bool {
        (300..=10_000).contains(&self.osd_dwell_ms)
            && (200..=5_000).contains(&self.session_hold_ms)
            && self.hidden_tiles.len() <= 16
            && self.hidden_tiles.iter().all(|t| t.len() <= 32)
            && self.material.is_valid()
            && self.bar_fit.is_valid()
            && (400..=800).contains(&self.dashboard_width)
            && self.dashboard_hidden_tabs.len() < 3
            && self
                .dashboard_hidden_tabs
                .iter()
                .all(|t| ["dash", "media", "resources"].contains(&t.as_str()))
            && (50..=200).contains(&self.clock_scale_pct)
            && (50..=200).contains(&self.visualiser_scale_pct)
            && (1..=24).contains(&self.workspaces_windows)
            && (40..=400).contains(&self.workspaces_tile_px)
            && self.behaviour.is_valid()
            && self.thumbnails.is_valid()
            && self.shape.is_valid()
            && self.bar.is_valid()
            && self.material_spring.is_valid()
            && self.appstack.is_valid()
            && self.deck_look.is_valid()
            && self.motion_retile_ms <= crate::motion_contracts::RETILE_MAX_MS
            && self
                .motion_retile_ms
                .is_multiple_of(crate::motion_contracts::RETILE_STEP_MS)
            && crate::motion_contracts::overrides_valid(&self.motion)
            && self
                .shortcuts
                .as_ref()
                .is_none_or(|r| crate::shortcuts::registry_errors(r).is_empty())
            && self.shortcut_jokers.len() <= 16
            && self.shortcut_receipts.len() <= crate::shortcuts::RECEIPTS_KEPT
            && self.dictation_bubble <= 2
            && (8..=48).contains(&self.dictation_companion_gap_px)
    }

    /// ADR-025: the shortcut table in force: the stored registry when valid,
    /// the declared defaults otherwise.
    pub fn shortcut_registry(&self) -> crate::shortcuts::ShortcutRegistry {
        self.shortcuts
            .clone()
            .unwrap_or_else(crate::shortcuts::default_registry)
    }

    /// Mutate the stored shortcut table; the result is kept only while it
    /// still checks clean (`registry_errors`), so a refused edit changes
    /// nothing and returns false.
    fn edit_shortcuts(
        &mut self,
        f: impl FnOnce(&mut crate::shortcuts::ShortcutRegistry) -> bool,
    ) -> bool {
        let mut reg = self.shortcut_registry();
        if !f(&mut reg) {
            return false;
        }
        if !crate::shortcuts::registry_errors(&reg).is_empty() {
            return false;
        }
        self.shortcuts = Some(reg);
        true
    }

    /// ADR-025: whether the macro's Joker sits in the Deck hand.
    pub fn shortcut_joker(&self, macro_id: &str) -> bool {
        self.shortcut_jokers.contains(macro_id)
    }

    /// ADR-025: toggle a macro's Deck Joker; refused for an unknown macro.
    pub fn toggle_shortcut_joker(&mut self, macro_id: &str) -> bool {
        if self
            .shortcut_registry()
            .actions
            .get(macro_id)
            .is_none_or(|a| a.kind != crate::shortcuts::ActionKind::Macro)
        {
            return false;
        }
        if !self.shortcut_jokers.remove(macro_id) {
            self.shortcut_jokers.insert(macro_id.to_owned());
        }
        true
    }

    /// Contrôles: back to the declared table.
    pub fn reset_shortcuts(&mut self) {
        self.shortcuts = None;
        self.shortcut_jokers.clear();
    }

    /// Contrôles: retire the shortcut at `index` (the action stays in the
    /// table, unbound, as a free action).
    pub fn unbind_shortcut(&mut self, index: usize) -> bool {
        self.edit_shortcuts(|reg| {
            if index >= reg.binds.len() {
                return false;
            }
            reg.binds.remove(index);
            true
        })
    }

    /// Contrôles: record a new chord for the bind at `index`; refused when
    /// the chord is already taken or the action unknown.
    pub fn rebind_shortcut(
        &mut self,
        index: usize,
        mods: &[crate::shortcuts::Mod],
        key: &str,
    ) -> bool {
        if key.is_empty() {
            return false;
        }
        self.edit_shortcuts(|reg| {
            if index >= reg.binds.len() {
                return false;
            }
            let array = reg
                .binds
                .iter()
                .enumerate()
                .filter(|(i, b)| {
                    *i != index
                        && crate::shortcuts::chord_key(&b.mods, &b.key)
                            == crate::shortcuts::chord_key(mods, key)
                })
                .map(|(i, _)| i)
                .next();
            if array.is_some() {
                return false;
            }
            reg.binds[index].mods = mods.to_vec();
            reg.binds[index].key = key.to_owned();
            true
        })
    }

    /// Contrôles: bind a free action to `mods + key`; refused for an unknown
    /// action, a macro step, or a chord already taken.
    pub fn add_shortcut(
        &mut self,
        action: &str,
        mods: &[crate::shortcuts::Mod],
        key: &str,
    ) -> bool {
        if key.is_empty() {
            return false;
        }
        self.edit_shortcuts(|reg| {
            if !reg.actions.contains_key(action)
                || crate::shortcuts::bind_for(reg, mods, key).is_some()
            {
                return false;
            }
            reg.binds.push(crate::shortcuts::bind(mods, key, action));
            true
        })
    }

    /// Contrôles: rename a macro or a command.
    pub fn set_shortcut_name(&mut self, action: &str, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        self.edit_shortcuts(|reg| {
            let Some(a) = reg.actions.get_mut(action) else {
                return false;
            };
            if !matches!(
                a.kind,
                crate::shortcuts::ActionKind::Macro | crate::shortcuts::ActionKind::Command
            ) {
                return false;
            }
            a.name = name.to_owned();
            true
        })
    }

    /// Contrôles: set a command's shell line (one line; newlines become
    /// spaces so the block stays one line per bind).
    pub fn set_command_line(&mut self, action: &str, cmd: &str) -> bool {
        let cmd = crate::shortcuts::one_line(cmd);
        self.edit_shortcuts(|reg| {
            let Some(a) = reg.actions.get_mut(action) else {
                return false;
            };
            if a.kind != crate::shortcuts::ActionKind::Command {
                return false;
            }
            a.cmd = cmd.clone();
            true
        })
    }

    /// Contrôles: set a launcher's fallback shell command.
    pub fn set_launcher_command(&mut self, action: &str, cmd: &str) -> bool {
        let cmd = crate::shortcuts::one_line(cmd);
        self.edit_shortcuts(|reg| {
            let Some(a) = reg.actions.get_mut(action) else {
                return false;
            };
            if a.kind != crate::shortcuts::ActionKind::Launch {
                return false;
            }
            a.cmd = cmd.clone();
            true
        })
    }

    /// Contrôles: append a step to a macro; refused for an unknown step, a
    /// macro inside a macro, or a non-macro action.
    pub fn add_macro_step(&mut self, macro_id: &str, step: &str) -> bool {
        self.edit_shortcuts(|reg| {
            let Some(kind) = reg.actions.get(step).map(|a| a.kind) else {
                return false;
            };
            if kind == crate::shortcuts::ActionKind::Macro {
                return false;
            }
            let Some(a) = reg.actions.get_mut(macro_id) else {
                return false;
            };
            if a.kind != crate::shortcuts::ActionKind::Macro {
                return false;
            }
            a.steps.push(step.to_owned());
            true
        })
    }

    /// Contrôles: remove one step of a macro by index.
    pub fn remove_macro_step(&mut self, macro_id: &str, step_index: usize) -> bool {
        self.edit_shortcuts(|reg| {
            let Some(a) = reg.actions.get_mut(macro_id) else {
                return false;
            };
            if a.kind != crate::shortcuts::ActionKind::Macro || step_index >= a.steps.len() {
                return false;
            }
            a.steps.remove(step_index);
            true
        })
    }

    /// Contrôles: a new macro (`macro.custom`, `macro.custom.2`, …) with a
    /// default name and no step yet; returns its id.
    pub fn new_macro(&mut self) -> Option<String> {
        let mut created = None;
        let ok = self.edit_shortcuts(|reg| {
            let mut n = 1u32;
            let id = loop {
                let candidate = if n == 1 {
                    "macro.custom".to_owned()
                } else {
                    format!("macro.custom.{n}")
                };
                if !reg.actions.contains_key(&candidate) {
                    break candidate;
                }
                n += 1;
            };
            reg.actions.insert(
                id.clone(),
                crate::shortcuts::Action::macro_("macros", "Nouvelle macro", "target", &[]),
            );
            created = Some(id);
            true
        });
        if ok { created } else { None }
    }

    /// Contrôles: a new command (`cmd.custom`, `cmd.custom.2`, …) with an
    /// empty line; returns its id.
    pub fn new_command(&mut self) -> Option<String> {
        let mut created = None;
        let ok = self.edit_shortcuts(|reg| {
            let mut n = 1u32;
            let id = loop {
                let candidate = if n == 1 {
                    "cmd.custom".to_owned()
                } else {
                    format!("cmd.custom.{n}")
                };
                if !reg.actions.contains_key(&candidate) {
                    break candidate;
                }
                n += 1;
            };
            reg.actions.insert(
                id.clone(),
                crate::shortcuts::Action::command("commands", "Nouvelle commande", ""),
            );
            created = Some(id);
            true
        });
        if ok { created } else { None }
    }

    /// Contrôles: delete a macro or a command and every bind that called it.
    pub fn delete_custom_action(&mut self, action: &str) -> bool {
        self.edit_shortcuts(|reg| {
            let Some(a) = reg.actions.get(action) else {
                return false;
            };
            if !matches!(
                a.kind,
                crate::shortcuts::ActionKind::Macro | crate::shortcuts::ActionKind::Command
            ) {
                return false;
            }
            reg.actions.remove(action);
            reg.binds.retain(|b| b.action != action);
            true
        })
    }

    /// ADR-025: replace the whole shortcut table when it checks clean.
    pub fn replace_shortcut_registry(&mut self, reg: crate::shortcuts::ShortcutRegistry) -> bool {
        if !crate::shortcuts::registry_errors(&reg).is_empty() {
            return false;
        }
        self.shortcuts = Some(reg);
        true
    }

    /// ADR-025: the last receipts of signed-block writes/rollbacks.
    pub fn shortcut_receipts(&self) -> &[crate::shortcuts::Receipt] {
        &self.shortcut_receipts
    }

    /// ADR-025: write the signed block into the dedicated
    /// `~/.config/hypr/gnosix.conf` (never `hyprland.conf`), on an explicit
    /// action: backup the previous file, refuse to overwrite a hand edit,
    /// move the revision only when the body changed, and keep a receipt.
    pub fn write_shortcuts_block(
        &mut self,
        why: &str,
        at: &str,
    ) -> crate::shortcuts::BlockWriteOutcome {
        let Some(dir) = shortcuts_host_dir() else {
            return crate::shortcuts::BlockWriteOutcome::failed("no config directory");
        };
        self.write_shortcuts_block_in(&dir, why, at)
    }

    fn write_shortcuts_block_in(
        &mut self,
        dir: &std::path::Path,
        why: &str,
        at: &str,
    ) -> crate::shortcuts::BlockWriteOutcome {
        let path = dir.join("gnosix.conf");
        let backup = dir.join("gnosix.conf.bak");
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        if existing.contains("# gnosix:begin") && !crate::shortcuts::read_block(&existing).found {
            return crate::shortcuts::BlockWriteOutcome::blocked("malformed block");
        }
        let mut reg = self.shortcut_registry();
        let config = crate::shortcuts::window_card_config();
        let outcome = crate::shortcuts::sync_block(&mut reg, &existing, &config);
        if outcome.blocked {
            return crate::shortcuts::BlockWriteOutcome::blocked("hand edit");
        }
        if !outcome.written {
            return crate::shortcuts::BlockWriteOutcome {
                written: false,
                blocked: false,
                rev: crate::shortcuts::read_block(&existing).rev,
                backup: false,
                detail: "unchanged".to_owned(),
            };
        }
        let made_backup = if path.exists() {
            std::fs::write(&backup, &existing).is_ok()
        } else {
            false
        };
        if let Err(e) = std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::write(dir.join("gnosix.conf.tmp"), &outcome.conf))
            .and_then(|()| std::fs::rename(dir.join("gnosix.conf.tmp"), &path))
        {
            return crate::shortcuts::BlockWriteOutcome::failed(&e.to_string());
        }
        let rev = crate::shortcuts::read_block(&outcome.conf).rev;
        self.shortcuts = Some(reg.clone());
        let receipt = crate::shortcuts::receipt_of(&reg, &outcome.conf, why, at);
        self.shortcut_receipts = crate::shortcuts::add_receipt(&self.shortcut_receipts, receipt);
        crate::shortcuts::BlockWriteOutcome {
            written: true,
            blocked: false,
            rev,
            backup: made_backup,
            detail: String::new(),
        }
    }

    /// ADR-025: simulate a hand edit inside the dedicated `gnosix.conf`'s
    /// signed block (breaks the signature without touching any other line);
    /// if there is no block yet, write it first. The next write must refuse.
    pub fn simulate_shortcut_hand_edit(&mut self) -> bool {
        let Some(dir) = shortcuts_host_dir() else {
            return false;
        };
        self.simulate_shortcut_hand_edit_in(&dir)
    }

    fn simulate_shortcut_hand_edit_in(&mut self, dir: &std::path::Path) -> bool {
        let path = dir.join("gnosix.conf");
        let mut conf = std::fs::read_to_string(&path).unwrap_or_default();
        if !crate::shortcuts::read_block(&conf).found {
            let out = self.write_shortcuts_block_in(dir, "simulate", "");
            if !out.written && out.blocked {
                return false;
            }
            conf = std::fs::read_to_string(&path).unwrap_or_default();
        }
        let blk = crate::shortcuts::read_block(&conf);
        if !blk.found || !blk.intact {
            return false;
        }
        let edited = conf.replacen("# gnosix:end", "# hand edit\n# gnosix:end", 1);
        if edited == conf {
            return false;
        }
        std::fs::write(&path, edited).is_ok()
    }

    /// ADR-025: restore the backup of the dedicated `gnosix.conf` over the
    /// current file and drop the backup (one rollback per write).
    pub fn rollback_shortcuts_block(&mut self, at: &str) -> bool {
        let Some(dir) = shortcuts_host_dir() else {
            return false;
        };
        self.rollback_shortcuts_block_in(&dir, at)
    }

    fn rollback_shortcuts_block_in(&mut self, dir: &std::path::Path, at: &str) -> bool {
        let path = dir.join("gnosix.conf");
        let backup = dir.join("gnosix.conf.bak");
        let Ok(contents) = std::fs::read_to_string(&backup) else {
            return false;
        };
        if std::fs::write(dir.join("gnosix.conf.tmp"), &contents)
            .and_then(|()| std::fs::rename(dir.join("gnosix.conf.tmp"), &path))
            .is_err()
        {
            return false;
        }
        let _ = std::fs::remove_file(&backup);
        let block = crate::shortcuts::read_block(&contents);
        let reg = self.shortcut_registry();
        let receipt = crate::shortcuts::receipt_of(&reg, &contents, "rollback", at);
        self.shortcut_receipts = crate::shortcuts::add_receipt(&self.shortcut_receipts, receipt);
        let _ = block;
        true
    }

    pub fn osd_dwell(&self) -> Duration {
        Duration::from_millis(self.osd_dwell_ms.into())
    }

    pub fn session_hold(&self) -> Duration {
        Duration::from_millis(self.session_hold_ms.into())
    }

    pub fn tile_shown(&self, slug: &str) -> bool {
        !self.hidden_tiles.contains(slug)
    }

    /// ADR-025: the default flight contract at `index` (Mouvements order).
    pub fn flight_contract(index: u8) -> Option<MotionContract> {
        MotionRegistry::defaults()
            .flights()
            .nth(usize::from(index))
            .cloned()
    }

    /// The resolved contract for one movement between two places: the most
    /// specific declared contract with its stored override laid over it.
    pub fn motion_for(&self, from: &str, to: &str) -> Option<MotionContract> {
        MotionRegistry::defaults().resolve(from, to, &self.motion)
    }

    /// The resolved flight contracts shown on Mouvements, in order.
    pub fn resolved_flights(&self) -> Vec<MotionContract> {
        let registry = MotionRegistry::defaults();
        registry
            .flights()
            .filter_map(|c| registry.resolve(c.from, c.to, &self.motion))
            .collect()
    }

    /// Whether `key` has a stored override (drives the per-contract reset).
    pub fn motion_overridden(&self, key: &str) -> bool {
        self.motion.get(key).is_some_and(|o| !o.is_empty())
    }

    pub fn step_motion_retile(&mut self, dir: i8) {
        let step = i32::from(dir.signum()) * crate::motion_contracts::RETILE_STEP_MS as i32;
        self.motion_retile_ms = (self.motion_retile_ms as i32 + step)
            .clamp(0, crate::motion_contracts::RETILE_MAX_MS as i32)
            as u32;
    }

    /// One duration step (±10 ms, 60..=1200) on the flight contract at
    /// `index`; returns false for an unknown index.
    pub fn step_motion_duration(&mut self, index: u8, dir: i8) -> bool {
        let Some(base) = Self::flight_contract(index) else {
            return false;
        };
        let key = base.key();
        let current = self
            .motion
            .get(&key)
            .and_then(|o| o.dur_ms)
            .unwrap_or(base.dur_ms);
        let step = f32::from(dir.signum()) * crate::motion_contracts::DURATION_STEP_MS;
        let next = (current + step).clamp(
            crate::motion_contracts::DURATION_MIN_MS,
            crate::motion_contracts::DURATION_MAX_MS,
        );
        self.motion.entry(key).or_default().dur_ms = Some(next);
        true
    }

    /// Set the path (0 straight, 1 arc) of the flight contract at `index`.
    pub fn set_motion_path(&mut self, index: u8, choice: u8) -> bool {
        let Some(base) = Self::flight_contract(index) else {
            return false;
        };
        let Some(path) = ContractPath::from_index(choice) else {
            return false;
        };
        self.motion.entry(base.key()).or_default().path = Some(path);
        true
    }

    /// Set the turn (0 none, 1 flipX, 2 flipY, 3 fold) of the flight contract
    /// at `index`.
    pub fn set_motion_turn(&mut self, index: u8, choice: u8) -> bool {
        let Some(base) = Self::flight_contract(index) else {
            return false;
        };
        let Some(turn) = ContractTurn::from_index(choice) else {
            return false;
        };
        self.motion.entry(base.key()).or_default().turn = Some(turn);
        true
    }

    /// Remove the override of the flight contract at `index`.
    pub fn reset_motion(&mut self, index: u8) -> bool {
        let Some(base) = Self::flight_contract(index) else {
            return false;
        };
        self.motion.remove(&base.key());
        true
    }
}

/// The preset one step from `current` (the nearest when off a preset).
pub fn step_preset(presets: &[u32], current: u32, dir: i8) -> u32 {
    let at = presets
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| p.abs_diff(current))
        .map_or(0, |(i, _)| i);
    let next = (at as isize + isize::from(dir.signum())).clamp(0, presets.len() as isize - 1);
    presets[next as usize]
}

pub fn path() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))
        .map(|c| c.join("gnosix").join("surfaces.json"))
}

fn read() -> SurfacePrefs {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse_surfaces(&t))
        .unwrap_or_default()
}

/// What an older or edited `surfaces.json` still says, field by field: an
/// unknown entry, a wrong type or a value out of bounds loses only its own
/// field (or its section for a nested one), never every other setting. A
/// valid value takes the place of the default it replaces.
pub(crate) fn parse_surfaces(text: &str) -> SurfacePrefs {
    let Ok(serde_json::Value::Object(incoming)) = serde_json::from_str(text) else {
        return SurfacePrefs::default();
    };
    let serde_json::Value::Object(mut kept) =
        serde_json::to_value(SurfacePrefs::default()).unwrap_or_default()
    else {
        return SurfacePrefs::default();
    };
    for (key, value) in incoming {
        // SET-03's former map is let go; its values went elsewhere.
        if key == "advanced" {
            continue;
        }
        let mut one = serde_json::Map::new();
        one.insert(key.clone(), value);
        let Ok(parsed) = serde_json::from_value::<SurfacePrefs>(serde_json::Value::Object(one))
        else {
            continue;
        };
        if !parsed.is_valid() {
            continue;
        }
        if let Ok(serde_json::Value::Object(parsed_map)) = serde_json::to_value(&parsed)
            && let Some(valid) = parsed_map.get(&key)
        {
            kept.insert(key, valid.clone());
        }
    }
    serde_json::from_value(serde_json::Value::Object(kept)).unwrap_or_default()
}

struct Cache {
    prefs: SurfacePrefs,
    modified: Option<SystemTime>,
    checked: Option<Instant>,
}

static CACHE: RwLock<Option<Cache>> = RwLock::new(None);

/// ADR-025: the host's Hyprland configuration directory (`$XDG_CONFIG_HOME`
/// or `~/.config`, then `hypr`).
pub fn shortcuts_host_dir() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("hypr"))
}

/// ADR-025: one of the host's Hyprland configuration files, read as text
/// (missing or unreadable reads as empty). The dedicated `gnosix.conf` is
/// the one Gnosix may write; `hyprland.conf` is only read for the drift.
pub fn read_shortcuts_host(name: &str) -> String {
    let Some(dir) = shortcuts_host_dir() else {
        return String::new();
    };
    std::fs::read_to_string(dir.join(name)).unwrap_or_default()
}

/// The settings now (the defaults in tests).
pub fn current() -> SurfacePrefs {
    if cfg!(test) {
        return SurfacePrefs::default();
    }
    if let Ok(cache) = CACHE.read()
        && let Some(c) = cache.as_ref()
        && c.checked
            .is_some_and(|t| t.elapsed() < Duration::from_millis(500))
    {
        return c.prefs.clone();
    }
    let modified = path().and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    let mut cache = CACHE.write().unwrap_or_else(|e| e.into_inner());
    let fresh = match cache.as_ref() {
        Some(c) if c.modified == modified => c.prefs.clone(),
        _ => read(),
    };
    *cache = Some(Cache {
        prefs: fresh.clone(),
        modified,
        checked: Some(Instant::now()),
    });
    fresh
}

/// One per process. Every output's scene observes it, so a setting changed
/// from one output's Settings reaches every output at once, even one that
/// is not redrawing (LIVE-02: nothing redraws at rest).
pub struct SettingsChanged {
    pub generation: u64,
}

struct SettingsChangedGlobal(gpui::Entity<SettingsChanged>);
impl gpui::Global for SettingsChangedGlobal {}

impl SettingsChanged {
    pub fn shared(cx: &mut gpui::App) -> gpui::Entity<Self> {
        if let Some(global) = cx.try_global::<SettingsChangedGlobal>() {
            return global.0.clone();
        }
        let entity = gpui::AppContext::new(cx, |_| Self { generation: 0 });
        cx.set_global(SettingsChangedGlobal(entity.clone()));
        entity
    }

    /// Tell every output that a setting changed.
    pub fn announce(cx: &mut gpui::App) {
        Self::shared(cx).update(cx, |this, cx| {
            this.generation += 1;
            cx.notify();
        });
    }
}

/// Store the settings (atomically) and use them at once.
pub fn save(prefs: &SurfacePrefs) -> std::io::Result<()> {
    if !prefs.is_valid() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid settings",
        ));
    }
    let path = path()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no config directory"))?;
    let dir = path.parent().expect("a file in a directory");
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".surfaces.json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(prefs)?)?;
    std::fs::rename(&tmp, &path)?;
    if let Ok(mut cache) = CACHE.write() {
        *cache = None;
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    #[test]
    fn thumbnails_are_on_and_the_sensitive_list_is_in_force_by_default() {
        let t = SurfacePrefs::default().thumbnails;
        assert!(t.live);
        assert_eq!(t.refresh_ms, 1000);
        assert!(t.excluded_by("org.keepassxc.KeePassXC", "").is_some());
        assert!(t.excluded_by("pinentry-qt", "").is_some());
        assert!(t.excluded_by("kitty", "kitty").is_none());
    }

    #[test]
    fn the_operator_edits_the_list_without_freezing_the_default_one() {
        let mut t = ThumbnailPrefs::default();
        // Letting a default entry go is remembered as such.
        t.toggle("veracrypt");
        assert!(t.excluded_removed.contains("veracrypt"));
        assert!(t.excluded_by("veracrypt", "").is_none());
        // And taking it back forgets the removal.
        t.toggle("veracrypt");
        assert!(t.excluded_removed.is_empty());
        assert!(t.excluded_by("veracrypt", "").is_some());
        // An application of their own is added, then let go.
        t.toggle("org.example.Bank");
        assert_eq!(
            t.excluded_by("org.example.bank", ""),
            Some("org.example.Bank".to_owned())
        );
        t.toggle("org.example.Bank");
        assert!(t.excluded_added.is_empty());
        // Only the changes are stored: every default entry stays in force.
        assert_eq!(
            t.excluded().len(),
            gnos_thumbnails::policy::DEFAULT_EXCLUDED.len()
        );
    }

    #[test]
    fn thumbnail_settings_out_of_bounds_are_refused() {
        let mut p = SurfacePrefs::default();
        p.thumbnails.refresh_ms = 100;
        assert!(!p.is_valid());
        let mut p = SurfacePrefs::default();
        p.thumbnails.excluded_added.insert("bad\nentry".to_owned());
        assert!(!p.is_valid());
        let mut p = SurfacePrefs::default();
        p.thumbnails.excluded_added.insert("  ".to_owned());
        assert!(!p.is_valid());
    }

    use super::*;

    #[test]
    fn the_deck_look_defaults_match_the_mockup_and_rejects_out_of_range_values() {
        let d = DeckLookPrefs::DEFAULT;
        assert_eq!(d.card_form, CardForm::Playing);
        assert_eq!(d.card_face, CardFace::Ivory);
        assert_eq!(d.card_size_px, 48);
        assert_eq!(d.composition, DeckComposition::Row);
        assert_eq!(
            (d.fan_arc_bp, d.fan_rotation_deg, d.fan_lift_px),
            (60, 9, 12)
        );
        assert_eq!(d.module_form, ModuleForm::Tokens);
        assert_eq!(d.module_scale_bp, 66);
        assert!(d.card_tab && d.tab_height_px == 26);
        assert!(d.tok_stack && d.ctx_share_bp == 55 && d.deck_groups == DeckGroups::Space);
        assert!(d.is_valid() && d.is_default());
        let mut bad = d.clone();
        bad.card_size_px = 35;
        assert!(!bad.is_valid());
        let mut bad = d.clone();
        bad.tab_height_px = 41;
        assert!(!bad.is_valid());
        let mut bad = d.clone();
        bad.ctx_share_bp = 29;
        assert!(!bad.is_valid());
        let good = DeckLookPrefs {
            card_form: CardForm::Tarot,
            card_face: CardFace::Dark,
            card_size_px: 60,
            composition: DeckComposition::Fan,
            fan_arc_bp: 80,
            fan_rotation_deg: 14,
            fan_lift_px: 20,
            module_form: ModuleForm::Cards,
            module_scale_bp: 80,
            card_tab: false,
            tab_height_px: 32,
            reserve_deck: true,
            tok_stack: false,
            ctx_share_bp: 70,
            deck_groups: DeckGroups::Groove,
        };
        assert!(good.is_valid());
        let parsed: SurfacePrefs = serde_json::from_str(
            r#"{"deck_look":{"card_form":"tarot","card_face":"dark","card_size_px":60,"composition":"fan","fan_arc_bp":80,"fan_rotation_deg":14,"fan_lift_px":20,"module_form":"cards","module_scale_bp":80,"card_tab":false,"tab_height_px":32,"reserve_deck":true,"tok_stack":false,"ctx_share_bp":70,"deck_groups":"groove"}}"#,
        )
        .unwrap();
        assert_eq!(parsed.deck_look, good);
        let partial: SurfacePrefs =
            serde_json::from_str(r#"{"deck_look":{"card_form":"tile"}}"#).unwrap();
        assert_eq!(partial.deck_look.card_form, CardForm::Tile);
        assert_eq!(partial.deck_look.card_size_px, 48);
    }

    #[test]
    fn a_surface_setting_survives_a_save_reload_and_an_invalid_value_leaves_the_default() {
        // S-004: set → serialise → parse (the restart path) → same value;
        // S-005: an out-of-range value falls back to the default, not to a
        // neighbouring setting.
        let mut p = SurfacePrefs::default();
        p.shape.round_px = 7;
        p.bar_layout_locked = true;
        p.dictation_bubble = 1;
        p.material_spring.preset = MaterialSpring::Regle;
        p.material_spring.stiffness = 640;
        assert!(p.is_valid());
        let text = serde_json::to_string(&p).expect("serialisable");
        let reloaded = parse_surfaces(&text);
        assert_eq!(reloaded, p, "a valid preference set round-trips unchanged");
        assert_eq!(
            crate::panel_rail::radius_for(&reloaded),
            7.0,
            "the restored Arrondi is the radius the surfaces read"
        );
        assert_eq!(
            crate::product_design::ProductRadius::control_for(&reloaded),
            7.0
        );

        let mut out_of_range = serde_json::to_value(SurfacePrefs::default()).unwrap();
        out_of_range["shape"]["round_px"] = serde_json::json!(99);
        let parsed = parse_surfaces(&out_of_range.to_string());
        assert_eq!(
            parsed.shape.round_px,
            SurfacePrefs::default().shape.round_px,
            "an invalid Arrondi keeps the default, not 99"
        );
        assert_eq!(
            crate::product_design::ProductRadius::control_for(&parsed),
            10.0
        );

        // Back to defaults: the same parse path returns the canonical default.
        let back = parse_surfaces(&serde_json::to_string(&SurfacePrefs::default()).unwrap());
        assert_eq!(back, SurfacePrefs::default());
        assert_eq!(
            crate::product_design::ProductRadius::control_for(&back),
            SurfacePrefs::default().shape.round_px as f32
        );
    }

    #[test]
    fn the_defaults_are_the_former_hard_coded_values_and_valid() {
        let p = SurfacePrefs::default();
        assert!(p.is_valid());
        assert_eq!(p.osd_dwell(), Duration::from_millis(1600));
        assert_eq!(p.session_hold(), Duration::from_millis(1000));
        assert!(p.dashboard_on_hover && p.desktop_clock && p.desktop_visualiser && p.osd_shown);
        assert_eq!(
            (p.workspaces_open, p.workspaces_windows as usize),
            (PanelOpening::Hover, crate::workspace_panel::MAX_WINDOWS)
        );
        assert_eq!(
            p.surfaces_meeting,
            SurfacesMeeting::OneAtATime,
            "one at a time"
        );
        assert!(p.tile_shown("wifi"));
        assert_eq!(current(), p, "tests never read the operator's file");
    }

    #[test]
    fn behaviour_defaults_are_what_the_shell_did_before() {
        let b = SurfacePrefs::default().behaviour;
        assert_eq!(
            (b.workspaces, b.dashboard, b.status, b.tray),
            (
                Timing::new(0, 280),
                Timing::new(0, 0),
                Timing::new(0, 0),
                Timing::new(180, 240)
            )
        );
        assert!(b.status_on_hover && b.tray_on_hover && b.warm_handoff && b.aim);
        assert_eq!(
            (b.aim_slack_px, b.aim_min_speed, b.aim_window_ms),
            (12, 150, 100)
        );
        assert_eq!(
            (b.lift_press_ms, b.hide_reach_px, b.sheet_dwell_ms),
            (350, 48, 450)
        );
        assert_eq!(
            (
                b.deck_reveal_strip_px,
                b.deck_reveal_delay_ms,
                b.deck_hide_delay_ms
            ),
            (10, 150, 600)
        );
        assert_eq!(b.lift_press(), Duration::from_millis(350));
        assert_eq!(b.sheet_dwell(), Duration::from_millis(450));
        let mut b = b;
        b.lift_press_ms = 99;
        assert!(!b.is_valid());
        b.lift_press_ms = 350;
        b.hide_reach_px = 241;
        assert!(!b.is_valid());
        b.hide_reach_px = 48;
        b.sheet_dwell_ms = 2001;
        assert!(!b.is_valid());
        b.sheet_dwell_ms = 450;
        b.deck_reveal_strip_px = 1;
        assert!(!b.is_valid());
        let stepped = step_preset(&LIFT_PRESS_PRESETS, 350, 1);
        assert_eq!(stepped, 500);
        assert_eq!(step_preset(&HIDE_REACH_PRESETS, 48, -1), 32);
        assert_eq!(step_preset(&SHEET_DWELL_PRESETS, 450, 1), 600);
        assert_eq!(step_preset(&DECK_REVEAL_STRIP_PRESETS, 10, 1), 12);
        assert_eq!(step_preset(&DECK_REVEAL_DELAY_PRESETS, 150, 1), 200);
        assert_eq!(step_preset(&DECK_HIDE_DELAY_PRESETS, 600, 1), 900);
    }

    #[test]
    fn the_dictation_preferences_keep_their_bounds() {
        let p = SurfacePrefs::default();
        assert_eq!((p.dictation_bubble, p.dictation_companion_gap_px), (0, 20));
        let bad = SurfacePrefs {
            dictation_bubble: 3,
            ..SurfacePrefs::default()
        };
        assert!(!bad.is_valid());
        let bad = SurfacePrefs {
            dictation_companion_gap_px: 4,
            ..SurfacePrefs::default()
        };
        assert!(!bad.is_valid());
    }

    #[test]
    fn a_surfaces_file_with_the_former_advanced_map_still_loads_and_lets_it_go() {
        // A file from before SET-03's values went to design defaults, the
        // Behaviour page, the Dictation page and the material.
        let p: SurfacePrefs = serde_json::from_str(
            r#"{"osd_dwell_ms": 2500, "advanced": {"lift_press_ms": 500, "sheet_row_px": 36}}"#,
        )
        .unwrap();
        assert!(p.is_valid());
        assert_eq!(p.osd_dwell_ms, 2500, "the operator's other values kept");
        let written = serde_json::to_string(&p).unwrap();
        assert!(!written.contains("advanced"), "dropped on the next save");
    }

    #[test]
    fn a_bad_entry_loses_only_its_own_field() {
        let p = parse_surfaces(
            r#"{
                "osd_dwell_ms": 2500,
                "session_hold_ms": 9000,
                "dashboard_width": 600,
                "unknown": 1,
                "osd_shown": "yes",
                "material": {"shell_opacity_pct": 5, "shell_field": false},
                "behaviour": {"lift_press_ms": 50, "aim_slack_px": 20},
                "dictation_bubble": 2
            }"#,
        );
        assert_eq!(p.osd_dwell_ms, 2500, "a valid value is kept");
        assert_eq!(p.dashboard_width, 600);
        assert_eq!(p.dictation_bubble, 2);
        assert_eq!(
            p.session_hold_ms, 1000,
            "out of bounds falls to its default"
        );
        assert!(p.osd_shown, "a wrong type falls to its default");
        assert_eq!(
            p.material,
            MaterialPrefs::DEFAULT,
            "an invalid section falls to its default"
        );
        assert_eq!(p.behaviour, BehaviourPrefs::DEFAULT);
        assert!(p.is_valid());
        // The next save writes the defaults back for the losable fields.
        let written = serde_json::to_string(&p).unwrap();
        assert!(!written.contains("unknown") && !written.contains("advanced"));
    }

    #[test]
    fn steps_move_through_presets_and_bounds_are_enforced() {
        assert_eq!(step_preset(&OSD_DWELL_PRESETS, 1600, 1), 2500);
        assert_eq!(step_preset(&OSD_DWELL_PRESETS, 800, -1), 800);
        assert_eq!(step_preset(&HOLD_PRESETS, 1000, -1), 700);
        assert_eq!(step_preset(&HOLD_PRESETS, 1100, 1), 1500);
        let bad = SurfacePrefs {
            osd_dwell_ms: 100,
            ..SurfacePrefs::default()
        };
        assert!(!bad.is_valid());
        let bad = SurfacePrefs {
            session_hold_ms: 9000,
            ..SurfacePrefs::default()
        };
        assert!(!bad.is_valid());
        assert!(serde_json::from_str::<SurfacePrefs>(r#"{"x": 1}"#).is_err());
        let partial: SurfacePrefs = serde_json::from_str(r#"{"osd_shown": false}"#).unwrap();
        assert!(!partial.osd_shown && partial.osd_dwell_ms == 1600);
    }

    #[test]
    fn the_dashboard_and_desktop_modules_keep_their_sizes_by_default() {
        let p = SurfacePrefs::default();
        assert_eq!(p.dashboard_width, 520);
        assert!(p.dashboard_hidden_tabs.is_empty() && p.clock_date);
        assert_eq!((p.clock_scale_pct, p.visualiser_scale_pct), (100, 100));
        let all_hidden = SurfacePrefs {
            dashboard_hidden_tabs: ["dash", "media", "resources"].map(String::from).into(),
            ..SurfacePrefs::default()
        };
        assert!(!all_hidden.is_valid(), "one tab always stays");
        let wide = SurfacePrefs {
            dashboard_width: 900,
            ..SurfacePrefs::default()
        };
        assert!(!wide.is_valid());
    }

    #[test]
    fn the_bar_gives_way_in_an_order_the_operator_moves() {
        use crate::reference_bar::IdleBarEntry as E;
        let mut f = BarFitPrefs::default();
        assert!(f.hide_what_does_not_fit && f.is_valid());
        assert_eq!(f.give_way_entries()[..2], [E::ActiveWindow, E::Tray]);
        f.move_module("clock", -1);
        assert_eq!(
            f.order()[..4],
            ["active_window", "tray", "clock", "workspaces"]
        );
        f.move_module("active_window", -1);
        assert_eq!(f.order()[0], "active_window", "the first stays first");
        assert!(f.is_valid());
        let dup = BarFitPrefs {
            give_way: vec!["tray".into(), "tray".into()],
            ..BarFitPrefs::default()
        };
        assert!(!dup.is_valid());
        let partial: BarFitPrefs = serde_json::from_str(r#"{"give_way": ["power"]}"#).unwrap();
        assert_eq!(partial.order()[0], "power");
        assert_eq!(partial.order().len(), 7);
    }

    #[test]
    fn the_material_defaults_to_the_observed_reference_and_steps_per_surface() {
        let mut m = MaterialPrefs::default();
        assert!(m.translucent && m.blur && m.shell_field && m.is_valid());
        assert_eq!((m.shell_opacity_pct, m.layer_opacity_pct), (84, 40));
        assert_eq!(m.tint.palette().0, [0x19, 0x1d, 0x22]);
        assert_eq!(m.tint.palette().1, [0x25, 0x2b, 0x31]);
        assert_eq!(m.surface_alpha("utilities"), None, "the shell's by default");
        m.step_surface("utilities", 1);
        assert_eq!(m.surface_alpha("utilities"), Some(0.4));
        m.step_surface("utilities", 1);
        assert_eq!(m.surface_alpha("utilities"), Some(0.55));
        m.step_surface("utilities", -1);
        m.step_surface("utilities", -1);
        assert_eq!(m.surface_alpha("utilities"), None, "back to the shell's");
        m.step_surface("osd", 1);
        m.translucent = false;
        assert_eq!(m.surface_alpha("osd"), None, "opaque everywhere");
        assert_eq!(Tint::Black.step(1), Tint::Ivory);
        assert_eq!(Tint::Ivory.step(1), Tint::Neutral);
        let bad = MaterialPrefs {
            surface_opacity_pct: [("nowhere".to_owned(), 50)].into(),
            ..MaterialPrefs::default()
        };
        assert!(!bad.is_valid());
        let partial: SurfacePrefs =
            serde_json::from_str(r#"{"material": {"tint": "warm"}}"#).unwrap();
        assert_eq!(partial.material.tint, Tint::Warm);
        assert_eq!(partial.material.shell_opacity_pct, 84);
    }

    #[test]
    fn appstack_behaviour_defaults_and_keeps_old_files() {
        let old: SurfacePrefs = serde_json::from_str(r#"{"material": {"tint": "warm"}}"#).unwrap();
        assert_eq!(old.appstack, AppStackPrefs::DEFAULT);
        assert!(old.appstack.close_on_launch);
        assert!(old.appstack.keep_on_hand);
        assert!(!old.appstack.show_open);
        assert!(old.appstack.hidden_apps.is_empty());
        assert!(!old.bar_layout_locked);
        assert!(old.is_valid());

        let bad = AppStackPrefs {
            hidden_apps: [String::new()].into(),
            ..AppStackPrefs::DEFAULT
        };
        assert!(!bad.is_valid());

        let edited: SurfacePrefs = serde_json::from_str(
            r#"{"appstack":{"close_on_launch":false,"show_open":true,"hidden_apps":["alpha.desktop"]}}"#,
        )
        .unwrap();
        assert!(!edited.appstack.close_on_launch);
        assert!(edited.appstack.keep_on_hand);
        assert!(edited.appstack.show_open);
        assert!(edited.appstack.hidden_apps.contains("alpha.desktop"));
        assert!(edited.is_valid());
    }

    #[test]
    fn shape_prefs_default_to_the_native_constants_and_step_within_bounds() {
        let mut shape = ShapePrefs::DEFAULT;
        assert_eq!(shape.joint_fillet_px, 30);
        assert_eq!(shape.frame_thickness_px, 10);
        assert_eq!(shape.frame_rounding_px, 25);
        assert_eq!(shape.deck_gap_px, 10);
        assert_eq!(shape.deck_pad_px, 10);
        assert_eq!(shape.hole_corner, HoleCorner::Circular);
        assert_eq!(shape.round_px, 10);
        assert!(shape.is_valid());
        shape.step_hole_corner();
        assert_eq!(shape.hole_corner, HoleCorner::Continuous);
        shape.step_hole_corner();
        assert_eq!(shape.hole_corner, HoleCorner::Circular);
        shape.step_round(1);
        assert_eq!(shape.round_px, 11);
        shape.step_round(-1);
        shape.step_round(-1);
        assert_eq!(shape.round_px, 9);
        for _ in 0..10 {
            shape.step_round(1);
        }
        assert_eq!(shape.round_px, 12);
        for _ in 0..10 {
            shape.step_round(-1);
        }
        assert_eq!(shape.round_px, 6);
        assert!(shape.is_valid());
        assert!(
            !ShapePrefs {
                round_px: 13,
                ..ShapePrefs::DEFAULT
            }
            .is_valid()
        );
        shape.step_joint_fillet(1);
        shape.step_frame_thickness(-1);
        shape.step_frame_rounding(1);
        shape.step_deck_gap(1);
        shape.step_deck_pad(-1);
        assert_eq!(shape.joint_fillet_px, 31);
        assert_eq!(shape.frame_thickness_px, 9);
        assert_eq!(shape.frame_rounding_px, 26);
        assert_eq!(shape.deck_gap_px, 10);
        assert_eq!(shape.deck_pad_px, 9);
        for _ in 0..100 {
            shape.step_joint_fillet(-1);
            shape.step_frame_thickness(-1);
            shape.step_frame_rounding(1);
            shape.step_deck_gap(-1);
            shape.step_deck_pad(-1);
        }
        assert_eq!(shape.joint_fillet_px, 16);
        assert_eq!(shape.frame_thickness_px, 4);
        assert_eq!(shape.frame_rounding_px, 40);
        assert_eq!(shape.deck_gap_px, 4);
        assert_eq!(shape.deck_pad_px, 4);
        for _ in 0..100 {
            shape.step_joint_fillet(1);
            shape.step_frame_thickness(1);
            shape.step_frame_rounding(-1);
            shape.step_deck_gap(1);
            shape.step_deck_pad(1);
        }
        assert_eq!(shape.joint_fillet_px, 32);
        assert_eq!(shape.frame_thickness_px, 24);
        assert_eq!(shape.frame_rounding_px, 8);
        assert_eq!(shape.deck_gap_px, 10);
        assert_eq!(shape.deck_pad_px, 24);
        assert!(shape.is_valid());
        assert!(
            !ShapePrefs {
                joint_fillet_px: 15,
                ..ShapePrefs::DEFAULT
            }
            .is_valid()
        );
        assert!(
            !ShapePrefs {
                frame_thickness_px: 25,
                ..ShapePrefs::DEFAULT
            }
            .is_valid()
        );
        assert!(
            !ShapePrefs {
                frame_rounding_px: 41,
                ..ShapePrefs::DEFAULT
            }
            .is_valid()
        );
        let old: SurfacePrefs = serde_json::from_str(r#"{"material": {"tint": "warm"}}"#).unwrap();
        assert_eq!(old.shape, ShapePrefs::DEFAULT);
    }

    #[test]
    fn material_spring_defaults_to_the_native_critical_law_and_steps_within_bounds() {
        let mut spring = MaterialSpringPrefs::DEFAULT;
        assert_eq!(spring.preset, MaterialSpring::Regle);
        assert_eq!(
            spring.spring_config(),
            in_gnu6_core::SpringConfig {
                stiffness: 400.0,
                damping: 40.0,
                mass: 1.0
            }
        );
        assert!(spring.is_valid());
        spring.step_preset();
        assert_eq!(spring.preset, MaterialSpring::Net);
        assert_eq!(
            spring.spring_config(),
            in_gnu6_core::SpringConfig {
                stiffness: 600.0,
                damping: 49.0,
                mass: 1.0
            }
        );
        spring.step_preset();
        assert_eq!(spring.preset, MaterialSpring::Souple);
        assert_eq!(spring.effective(), (380, 312, 10));
        for _ in 0..3 {
            spring.step_preset();
        }
        assert_eq!(spring.preset, MaterialSpring::Regle);
        // Stepping a value from a preset starts from that preset, then
        // moves inside the bounds and switches to the custom choice.
        spring.step_preset();
        assert_eq!(spring.preset, MaterialSpring::Net);
        spring.step_stiffness(1);
        assert_eq!(spring.preset, MaterialSpring::Regle);
        assert_eq!(spring.stiffness, 610);
        spring.step_damping(-1);
        assert_eq!(spring.damping_tenths, 485);
        spring.step_mass(1);
        assert_eq!(spring.mass_tenths, 11);
        for _ in 0..300 {
            spring.step_stiffness(1);
            spring.step_damping(1);
            spring.step_mass(1);
        }
        assert_eq!(spring.stiffness, 1500);
        assert_eq!(spring.damping_tenths, 1200);
        assert_eq!(spring.mass_tenths, 50);
        assert!(spring.is_valid());
        let bad = MaterialSpringPrefs {
            stiffness: 405,
            ..MaterialSpringPrefs::DEFAULT
        };
        assert!(!bad.is_valid());
        let old_file: SurfacePrefs =
            serde_json::from_str(r#"{"material": {"tint": "warm"}}"#).unwrap();
        assert_eq!(old_file.material_spring, MaterialSpringPrefs::DEFAULT);
    }

    #[test]
    fn motion_overrides_persist_step_and_reset_through_the_surface_preferences() {
        use crate::motion_contracts::{ContractPath, ContractTurn};
        let mut p = SurfacePrefs::default();
        assert_eq!(p.motion_retile_ms, 140);
        assert!(p.motion.is_empty());
        assert!(p.is_valid());
        p.step_motion_retile(1);
        assert_eq!(p.motion_retile_ms, 150);
        for _ in 0..30 {
            p.step_motion_retile(1);
        }
        assert_eq!(p.motion_retile_ms, 200);
        for _ in 0..30 {
            p.step_motion_retile(-1);
        }
        assert_eq!(p.motion_retile_ms, 0);
        // Duration: 340 -> 350, clamped to 60..=1200.
        assert!(p.step_motion_duration(0, 1));
        assert_eq!(
            p.motion
                .get("desktop.window->deck.stash.card")
                .and_then(|o| o.dur_ms),
            Some(350.0)
        );
        assert!(p.set_motion_path(0, 0));
        assert!(p.set_motion_turn(0, 1));
        let resolved = p.resolved_flights();
        assert_eq!(resolved[0].dur_ms, 350.0);
        assert_eq!(resolved[0].path, ContractPath::Straight);
        assert_eq!(resolved[0].turn, ContractTurn::FlipX);
        assert!(p.motion_overridden("desktop.window->deck.stash.card"));
        assert!(!p.motion_overridden("deck.*->desktop.window"));
        // A carried card dropped on the Deck resolves held.card->deck.*, and
        // an override of it is what a native flight path reads.
        let base = p
            .motion_for("held.card", "deck.stash.card")
            .expect("held.card->deck.* resolves");
        assert_eq!(base.key(), "held.card->deck.*");
        assert_eq!(base.dur_ms, 240.0);
        assert_eq!(
            p.motion_for("appstack.card", "deck.*").unwrap().key(),
            "*->*"
        );
        // A card or tile dropped on the desktop resolves its own launch
        // contract and reads an override of it.
        assert_eq!(
            p.motion_for("held.card", "desktop.window").unwrap().key(),
            "held.card->desktop.window"
        );
        assert_eq!(
            p.motion_for("appstack.card", "desktop.window")
                .unwrap()
                .key(),
            "appstack.card->desktop.window"
        );
        p.motion.insert(
            "held.card->desktop.window".to_owned(),
            crate::motion_contracts::MotionOverride {
                dur_ms: Some(650.0),
                path: Some(crate::motion_contracts::ContractPath::Arc),
                turn: Some(crate::motion_contracts::ContractTurn::FlipY),
                ..Default::default()
            },
        );
        assert_eq!(
            p.motion_for("deck.stash.card", "desktop.window")
                .unwrap()
                .key(),
            "deck.stash.card->desktop.window"
        );
        p.motion.insert(
            "deck.stash.card->desktop.window".to_owned(),
            crate::motion_contracts::MotionOverride {
                dur_ms: Some(680.0),
                path: Some(crate::motion_contracts::ContractPath::Arc),
                turn: Some(crate::motion_contracts::ContractTurn::Fold),
                ..Default::default()
            },
        );
        let restored = p.motion_for("deck.stash.card", "desktop.window").unwrap();
        assert_eq!(
            (restored.dur_ms, restored.path, restored.turn),
            (
                680.0,
                crate::motion_contracts::ContractPath::Arc,
                crate::motion_contracts::ContractTurn::Fold
            )
        );
        assert_eq!(
            p.motion_for("held.card", "bar.ws").unwrap().key(),
            "held.card->bar.ws"
        );
        p.motion.insert(
            "held.card->bar.ws".to_owned(),
            crate::motion_contracts::MotionOverride {
                dur_ms: Some(520.0),
                path: Some(crate::motion_contracts::ContractPath::Arc),
                ..Default::default()
            },
        );
        let to_bar = p.motion_for("held.card", "bar.ws").unwrap();
        assert_eq!(
            (to_bar.dur_ms, to_bar.path),
            (520.0, crate::motion_contracts::ContractPath::Arc)
        );
        let launched = p.motion_for("held.card", "desktop.window").unwrap();
        assert_eq!(
            (launched.dur_ms, launched.path, launched.turn),
            (
                650.0,
                crate::motion_contracts::ContractPath::Arc,
                crate::motion_contracts::ContractTurn::FlipY
            )
        );
        assert!(p.set_motion_path(10, 1));
        assert!(p.step_motion_duration(10, 1));
        let tuned = p
            .motion_for("held.card", "deck.stash.card")
            .expect("tuned held.card->deck.*");
        assert_eq!(tuned.path, ContractPath::Arc);
        assert_eq!(tuned.dur_ms, 250.0);
        assert!(p.is_valid());
        // Round trip through the field-by-field parser.
        let text = serde_json::to_string(&p).unwrap();
        let back = parse_surfaces(&text);
        assert_eq!(back.motion, p.motion);
        assert_eq!(back.motion_retile_ms, 0);
        // An invalid override loses only the motion section.
        let mut bad = serde_json::to_value(SurfacePrefs::default()).unwrap();
        bad["motion"] = serde_json::json!({
            "desktop.window->deck.stash.card": {"dur_ms": 0.0}
        });
        let parsed = parse_surfaces(&bad.to_string());
        assert!(parsed.motion.is_empty());
        assert_eq!(parsed.motion_retile_ms, 140);
        // Unknown index or option is refused; reset drops the override.
        assert!(!p.step_motion_duration(12, 1));
        assert!(!p.set_motion_path(0, 2));
        assert!(!p.set_motion_turn(0, 4));
        assert!(p.reset_motion(0));
        assert!(p.resolved_flights()[0].dur_ms == 340.0);
        for _ in 0..500 {
            p.step_motion_duration(0, 1);
        }
        assert_eq!(p.resolved_flights()[0].dur_ms, 1200.0);
        for _ in 0..500 {
            p.step_motion_duration(0, -1);
        }
        assert_eq!(p.resolved_flights()[0].dur_ms, 60.0);
    }

    #[test]
    fn the_shortcut_registry_persists_edits_and_round_trips_through_surfaces_json() {
        let mut p = SurfacePrefs::default();
        assert!(p.shortcuts.is_none());
        assert_eq!(p.shortcut_registry().binds.len(), 79);
        assert!(p.is_valid());
        // Rename a macro, change a command line, unbind one shortcut.
        assert!(p.set_shortcut_name("macro.morning", "Rituel"));
        assert!(p.set_command_line("cmd.colorpick", "hyprpicker -a\n true "));
        assert!(p.unbind_shortcut(0));
        let id = p.new_command().expect("a new command");
        assert_eq!(id, "cmd.custom");
        assert!(p.set_command_line(&id, "notify-send ok"));
        let macro_id = p.new_macro().expect("a new macro");
        assert_eq!(macro_id, "macro.custom");
        assert!(p.add_macro_step(&macro_id, "settings.open"));
        assert!(p.set_launcher_command("launch.files", "skwir --new"));
        assert!(!p.set_launcher_command("bogus", "x"));
        assert_eq!(
            p.shortcut_registry().actions["launch.files"].cmd,
            "skwir --new"
        );
        assert!(!p.add_macro_step(&macro_id, "macro.morning"));
        assert!(!p.add_macro_step(&macro_id, "ghost.action"));
        assert!(p.is_valid());
        let reg = p.shortcut_registry();
        assert_eq!(reg.actions["macro.morning"].name, "Rituel");
        assert_eq!(reg.actions["cmd.colorpick"].cmd, "hyprpicker -a  true");
        assert_eq!(reg.binds.len(), 78);
        assert_eq!(reg.actions["cmd.custom"].cmd, "notify-send ok");
        assert_eq!(
            reg.actions["macro.custom"].steps,
            vec!["settings.open".to_owned()]
        );
        // Serialise → parse (the restart path) → same registry.
        let text = serde_json::to_string(&p).unwrap();
        let back = parse_surfaces(&text);
        assert_eq!(back.shortcut_registry(), reg);
        assert!(back.is_valid());
        // A reset drops the stored table and returns to the declared defaults.
        let mut r = back;
        r.reset_shortcuts();
        assert_eq!(r.shortcut_registry().binds.len(), 79);
        assert!(r.shortcuts.is_none());
    }

    #[test]
    fn a_shortcut_edit_is_refused_whole_when_it_would_break_the_registry() {
        let mut p = SurfacePrefs::default();
        // A chord already taken is refused: Super+Space is appstack.toggle.
        assert!(!p.add_shortcut("settings.open", &[crate::shortcuts::Mod::Super], "Space"));
        assert!(!p.rebind_shortcut(1, &[crate::shortcuts::Mod::Super], "Space"));
        assert!(
            p.shortcuts.is_none(),
            "a refused edit leaves no partial state"
        );
        // A free chord is accepted.
        assert!(p.rebind_shortcut(
            1,
            &[crate::shortcuts::Mod::Super, crate::shortcuts::Mod::Alt],
            "comma"
        ));
        assert_eq!(
            crate::shortcuts::bind_for(
                &p.shortcut_registry(),
                &[crate::shortcuts::Mod::Super, crate::shortcuts::Mod::Alt],
                "comma"
            )
            .unwrap()
            .action,
            "settings.open"
        );
        // A stored registry with a duplicate chord is invalid: the field falls
        // back to the default without losing the other preferences.
        let mut bad = p.shortcut_registry();
        let mut dup = bad.binds[1].clone();
        dup.mods = vec![crate::shortcuts::Mod::Super];
        dup.key = "Space".to_owned();
        bad.binds.push(dup);
        assert!(!crate::shortcuts::registry_errors(&bad).is_empty());
        let json = serde_json::json!({
            "osd_dwell_ms": 2500,
            "shortcuts": bad,
        });
        let parsed = parse_surfaces(&json.to_string());
        assert!(parsed.shortcuts.is_none(), "invalid shortcuts dropped");
        assert_eq!(parsed.osd_dwell_ms, 2500, "other fields kept");
        assert!(
            parsed.is_valid(),
            "the dropped field leaves a valid profile"
        );
        // Deleting a custom command removes its binds too.
        let mut q = SurfacePrefs::default();
        let id = q.new_command().unwrap();
        assert!(q.add_shortcut(
            &id,
            &[crate::shortcuts::Mod::Super, crate::shortcuts::Mod::Alt],
            "F8"
        ));
        assert!(q.delete_custom_action(&id));
        assert!(!q.shortcut_registry().actions.contains_key(&id));
        assert!(
            crate::shortcuts::bind_for(
                &q.shortcut_registry(),
                &[crate::shortcuts::Mod::Super, crate::shortcuts::Mod::Alt],
                "F8"
            )
            .is_none()
        );
    }

    #[test]
    fn the_signed_block_writes_backs_up_refuses_hand_edits_and_rolls_back() {
        let dir = std::env::temp_dir().join(format!("gnosix-shortcuts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = SurfacePrefs::default();
        // First write creates the dedicated file, rev 1, no backup yet.
        let out = p.write_shortcuts_block_in(&dir, "first write", "12:00:00");
        assert!(
            out.written && !out.blocked && out.rev == 1 && !out.backup,
            "{out:?}"
        );
        let first = std::fs::read_to_string(dir.join("gnosix.conf")).unwrap();
        let blk = crate::shortcuts::read_block(&first);
        assert!(blk.found && blk.intact && blk.rev == 1);
        assert_eq!(p.shortcut_receipts().len(), 1);
        assert_eq!(p.shortcut_receipts()[0].why, "first write");
        // Writing the same body writes nothing and adds no receipt.
        let out = p.write_shortcuts_block_in(&dir, "again", "12:00:01");
        assert!(!out.written && !out.blocked && out.detail == "unchanged");
        assert_eq!(p.shortcut_receipts().len(), 1);
        // Changing the table rewrites, backs the previous file up, moves rev.
        assert!(p.unbind_shortcut(0));
        let out = p.write_shortcuts_block_in(&dir, "unbind", "12:00:02");
        assert!(out.written && out.rev == 2 && out.backup, "{out:?}");
        let second = std::fs::read_to_string(dir.join("gnosix.conf")).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("gnosix.conf.bak")).unwrap(),
            first
        );
        assert_eq!(p.shortcut_receipts().len(), 2);
        // A hand edit breaks the signature: the write refuses, the file and
        // the backup stay as they were.
        let edited = second.replace(
            "bind = SUPER, Q, killactive,",
            "bind = SUPER, Q, exec, killall kitty",
        );
        assert_ne!(edited, second);
        std::fs::write(dir.join("gnosix.conf"), &edited).unwrap();
        let out = p.write_shortcuts_block_in(&dir, "refused", "12:00:03");
        assert!(out.blocked && !out.written, "{out:?}");
        assert_eq!(
            std::fs::read_to_string(dir.join("gnosix.conf")).unwrap(),
            edited
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("gnosix.conf.bak")).unwrap(),
            first
        );
        assert_eq!(p.shortcut_receipts().len(), 2);
        // Simulate a hand edit: the signature breaks and the next write is
        // refused, leaving the file as the hand left it.
        std::fs::write(dir.join("gnosix.conf"), &second).unwrap();
        assert!(p.simulate_shortcut_hand_edit_in(&dir));
        let hand = std::fs::read_to_string(dir.join("gnosix.conf")).unwrap();
        let blk = crate::shortcuts::read_block(&hand);
        assert!(blk.found && !blk.intact);
        let out = p.write_shortcuts_block_in(&dir, "after simulate", "12:00:035");
        assert!(out.blocked && !out.written, "{out:?}");
        assert_eq!(
            std::fs::read_to_string(dir.join("gnosix.conf")).unwrap(),
            hand
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("gnosix.conf.bak")).unwrap(),
            first
        );
        // Rollback restores the backup over the file and drops it.
        assert!(p.rollback_shortcuts_block_in(&dir, "12:00:04"));
        assert_eq!(
            std::fs::read_to_string(dir.join("gnosix.conf")).unwrap(),
            first
        );
        assert!(!dir.join("gnosix.conf.bak").exists());
        assert_eq!(p.shortcut_receipts().first().unwrap().why, "rollback");
        assert!(!p.rollback_shortcuts_block_in(&dir, "12:00:05"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_bar_and_extrusion_preferences_keep_the_mockups_defaults_and_bounds() {
        use self::{
            BarPanelOpenMode, BarPanelsMode, BarRevealMode, BarSpread, ExtrudeContent,
            ExtrudeStyle, LogoAnim, MaterialSpring, MatterRender,
        };
        let p = SurfacePrefs::default();
        assert_eq!(p.bar, BarPrefs::DEFAULT);
        assert_eq!(p.bar.spread, BarSpread::Zones);
        assert_eq!(p.bar.thickness_px, 60);
        assert_eq!(p.bar.reveal, BarRevealMode::Hover);
        assert!(!p.bar.reveal_reserves && p.bar.corner_snap && p.bar.env_glide);
        assert_eq!(p.bar.hide_ms, 450);
        assert_eq!(p.bar.panels, BarPanelsMode::Envelope);
        assert_eq!(p.bar.panel_open, BarPanelOpenMode::Hover);
        assert_eq!(p.bar.panel_dwell_ms, 180);
        assert_eq!(p.bar.corner_snap_px, 40);
        assert_eq!(p.bar.logo_anim, LogoAnim::Lid);
        assert_eq!(p.extrude_style, ExtrudeStyle::Pousse);
        assert_eq!(p.extrude_content, ExtrudeContent::Porte);
        assert_eq!(p.matter_render, MatterRender::Webgl);
        assert!(p.bar.is_valid() && p.is_valid());
        for bad in [
            BarPrefs {
                thickness_px: 39,
                ..BarPrefs::DEFAULT
            },
            BarPrefs {
                thickness_px: 73,
                ..BarPrefs::DEFAULT
            },
            BarPrefs {
                hide_ms: 2001,
                ..BarPrefs::DEFAULT
            },
            BarPrefs {
                panel_dwell_ms: 801,
                ..BarPrefs::DEFAULT
            },
            BarPrefs {
                corner_snap_px: 121,
                ..BarPrefs::DEFAULT
            },
        ] {
            assert!(!bad.is_valid(), "{bad:?}");
        }
        let mut q = SurfacePrefs::default();
        q.bar.thickness_px = 72;
        q.bar.reveal = BarRevealMode::Always;
        q.bar.panels = BarPanelsMode::PerModule;
        q.bar.panel_open = BarPanelOpenMode::Click;
        q.bar.logo_anim = LogoAnim::Spin;
        q.extrude_style = ExtrudeStyle::Tige;
        q.extrude_content = ExtrudeContent::Decouvre;
        q.matter_render = MatterRender::Svg;
        let back = parse_surfaces(&serde_json::to_string(&q).unwrap());
        assert_eq!(back.bar, q.bar);
        assert_eq!(back.extrude_style, ExtrudeStyle::Tige);
        assert_eq!(back.extrude_content, ExtrudeContent::Decouvre);
        assert_eq!(back.matter_render, MatterRender::Svg);
        assert_eq!(MaterialSpring::Souple.label(), "Supple");
        assert_eq!(MaterialSpring::Souple.preset(), Some((380, 312, 10)));
    }
}
