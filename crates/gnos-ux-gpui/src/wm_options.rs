//! S-006 / ADR-006: the compositor's window options, typed.
//!
//! The eleven options the mockup's Réglages › Fenêtres page offers are one
//! table: the typed domain, the stored preference and the Hyprland Lua
//! projection (`hl.config`). The values live in `~/.config/gnosix/wm.json`;
//! an unknown key or a value out of its domain loses only its own field.
//! A change is projected to Hyprland by `project` (the `hyprctl eval` call),
//! which keeps Gnosix the writer and Hyprland the engine.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::RwLock;
use std::time::{Duration, Instant, SystemTime};

pub const GAPS_IN_MIN: u8 = 0;
pub const GAPS_IN_MAX: u8 = 20;
pub const GAPS_OUT_MIN: u8 = 0;
pub const GAPS_OUT_MAX: u8 = 40;
pub const MFACT_MIN: f32 = 0.2;
pub const MFACT_MAX: f32 = 0.8;
pub const DIM_STRENGTH_MIN: f32 = 0.0;
pub const DIM_STRENGTH_MAX: f32 = 0.8;

/// The window layout (`general:layout`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    #[default]
    Dwindle,
    Master,
}

impl Layout {
    pub const ALL: [Self; 2] = [Self::Dwindle, Self::Master];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dwindle => "Dwindle", // i18n
            Self::Master => "Master",   // i18n
        }
    }

    fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|x| *x == self).unwrap_or(0) + 1) % Self::ALL.len()]
    }
}

/// Which side a new window opens on (`dwindle:force_split`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceSplit {
    #[default]
    Cursor,
    Left,
    Right,
}

impl ForceSplit {
    pub const ALL: [Self; 3] = [Self::Cursor, Self::Left, Self::Right];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cursor => "Cursor", // i18n
            Self::Left => "Left",     // i18n
            Self::Right => "Right",   // i18n
        }
    }

    const fn value(self) -> u8 {
        match self {
            Self::Cursor => 0,
            Self::Left => 1,
            Self::Right => 2,
        }
    }

    fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|x| *x == self).unwrap_or(0) + 1) % Self::ALL.len()]
    }
}

/// Where the master window stands (`master:orientation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    #[default]
    Left,
    Top,
    Right,
    Bottom,
    Center,
}

impl Orientation {
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Top,
        Self::Right,
        Self::Bottom,
        Self::Center,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",     // i18n
            Self::Top => "Top",       // i18n
            Self::Right => "Right",   // i18n
            Self::Bottom => "Bottom", // i18n
            Self::Center => "Center", // i18n
        }
    }

    const fn value(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Center => "center",
        }
    }

    fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|x| *x == self).unwrap_or(0) + 1) % Self::ALL.len()]
    }
}

/// How the keyboard and the pointer share focus (`input:follow_mouse`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FollowMouse {
    Click,
    #[default]
    Follow,
    Hover,
    Separate,
}

impl FollowMouse {
    pub const ALL: [Self; 4] = [Self::Click, Self::Follow, Self::Hover, Self::Separate];

    pub fn label(self) -> &'static str {
        match self {
            Self::Click => "0 · Click",                      // i18n
            Self::Follow => "1 · Follows the pointer",       // i18n
            Self::Hover => "2 · Pointer hovers",             // i18n
            Self::Separate => "3 · Click gives no keyboard", // i18n
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Click => "Only a click gives the keyboard.", // i18n
            Self::Follow => "The keyboard follows the pointer.", // i18n
            Self::Hover => "The pointer hovers; a click gives the keyboard.", // i18n
            Self::Separate => {
                "Keyboard and pointer separate: a click on a window does not give it the keyboard." // i18n
            }
        }
    }

    const fn value(self) -> u8 {
        match self {
            Self::Click => 0,
            Self::Follow => 1,
            Self::Hover => 2,
            Self::Separate => 3,
        }
    }

    fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|x| *x == self).unwrap_or(0) + 1) % Self::ALL.len()]
    }
}

/// The eleven options of Réglages › Fenêtres (the mockup's `WM_OPTIONS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WmOption {
    Layout,
    GapsIn,
    GapsOut,
    PreserveSplit,
    SmartSplit,
    ForceSplit,
    Mfact,
    Orientation,
    FollowMouse,
    DimInactive,
    DimStrength,
}

impl WmOption {
    pub const ALL: [Self; 11] = [
        Self::Layout,
        Self::GapsIn,
        Self::GapsOut,
        Self::PreserveSplit,
        Self::SmartSplit,
        Self::ForceSplit,
        Self::Mfact,
        Self::Orientation,
        Self::FollowMouse,
        Self::DimInactive,
        Self::DimStrength,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Layout => "layout",
            Self::GapsIn => "gaps_in",
            Self::GapsOut => "gaps_out",
            Self::PreserveSplit => "preserve_split",
            Self::SmartSplit => "smart_split",
            Self::ForceSplit => "force_split",
            Self::Mfact => "mfact",
            Self::Orientation => "orientation",
            Self::FollowMouse => "follow_mouse",
            Self::DimInactive => "dim_inactive",
            Self::DimStrength => "dim_strength",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Layout => "Layout",                        // i18n
            Self::GapsIn => "Gap between windows",           // i18n
            Self::GapsOut => "Screen margin",                // i18n
            Self::PreserveSplit => "Keep split directions",  // i18n
            Self::SmartSplit => "Split nearest the pointer", // i18n
            Self::ForceSplit => "New window side",           // i18n
            Self::Mfact => "Master window share",            // i18n
            Self::Orientation => "Master placement",         // i18n
            Self::FollowMouse => "Keyboard and pointer",     // i18n
            Self::DimInactive => "Veil inactive windows",    // i18n
            Self::DimStrength => "Veil strength",            // i18n
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            Self::Layout | Self::GapsIn | Self::GapsOut => "Layout", // i18n
            Self::PreserveSplit | Self::SmartSplit | Self::ForceSplit => "Dwindle", // i18n
            Self::Mfact | Self::Orientation => "Master",             // i18n
            Self::FollowMouse => "Input",                            // i18n
            Self::DimInactive | Self::DimStrength => "Decoration",   // i18n
        }
    }

    /// Whether the control is a stepper (a bounded number) or a choice.
    pub fn is_stepper(self) -> bool {
        matches!(
            self,
            Self::GapsIn | Self::GapsOut | Self::Mfact | Self::DimStrength
        )
    }

    /// The Hyprland config path the option is read back from.
    pub fn hyprland_path(self) -> &'static str {
        match self {
            Self::Layout => "general:layout",
            Self::GapsIn => "general:gaps_in",
            Self::GapsOut => "general:gaps_out",
            Self::PreserveSplit => "dwindle:preserve_split",
            Self::SmartSplit => "dwindle:smart_split",
            Self::ForceSplit => "dwindle:force_split",
            Self::Mfact => "master:mfact",
            Self::Orientation => "master:orientation",
            Self::FollowMouse => "input:follow_mouse",
            Self::DimInactive => "decoration:dim_inactive",
            Self::DimStrength => "decoration:dim_strength",
        }
    }
}

/// The stored window options; the defaults are the mockup's `WM_DEFAULTS`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WmOptions {
    pub layout: Layout,
    pub gaps_in: u8,
    pub gaps_out: u8,
    pub preserve_split: bool,
    pub smart_split: bool,
    pub force_split: ForceSplit,
    pub mfact: f32,
    pub orientation: Orientation,
    pub follow_mouse: FollowMouse,
    pub dim_inactive: bool,
    pub dim_strength: f32,
}

impl Default for WmOptions {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl WmOptions {
    pub const DEFAULT: Self = Self {
        layout: Layout::Dwindle,
        gaps_in: 5,
        gaps_out: 10,
        preserve_split: false,
        smart_split: false,
        force_split: ForceSplit::Cursor,
        mfact: 0.55,
        orientation: Orientation::Left,
        follow_mouse: FollowMouse::Follow,
        dim_inactive: false,
        dim_strength: 0.2,
    };

    pub fn is_valid(&self) -> bool {
        (GAPS_IN_MIN..=GAPS_IN_MAX).contains(&self.gaps_in)
            && (GAPS_OUT_MIN..=GAPS_OUT_MAX).contains(&self.gaps_out)
            && self.mfact.is_finite()
            && (MFACT_MIN..=MFACT_MAX).contains(&self.mfact)
            && self.dim_strength.is_finite()
            && (DIM_STRENGTH_MIN..=DIM_STRENGTH_MAX).contains(&self.dim_strength)
    }

    fn field_valid(&self, key: &str) -> bool {
        match key {
            "layout" | "preserveSplit" | "smartSplit" | "forceSplit" | "orientation"
            | "followMouse" | "dimInactive" => true,
            "gapsIn" => (GAPS_IN_MIN..=GAPS_IN_MAX).contains(&self.gaps_in),
            "gapsOut" => (GAPS_OUT_MIN..=GAPS_OUT_MAX).contains(&self.gaps_out),
            "mfact" => self.mfact.is_finite() && (MFACT_MIN..=MFACT_MAX).contains(&self.mfact),
            "dimStrength" => {
                self.dim_strength.is_finite()
                    && (DIM_STRENGTH_MIN..=DIM_STRENGTH_MAX).contains(&self.dim_strength)
            }
            _ => false,
        }
    }

    fn copy_field(&mut self, key: &str, from: &Self) {
        match key {
            "layout" => self.layout = from.layout,
            "gapsIn" => self.gaps_in = from.gaps_in,
            "gapsOut" => self.gaps_out = from.gaps_out,
            "preserveSplit" => self.preserve_split = from.preserve_split,
            "smartSplit" => self.smart_split = from.smart_split,
            "forceSplit" => self.force_split = from.force_split,
            "mfact" => self.mfact = from.mfact,
            "orientation" => self.orientation = from.orientation,
            "followMouse" => self.follow_mouse = from.follow_mouse,
            "dimInactive" => self.dim_inactive = from.dim_inactive,
            "dimStrength" => self.dim_strength = from.dim_strength,
            _ => {}
        }
    }

    /// One step of a control; a switch toggles, a choice cycles its domain
    /// and a number moves by its increment within its bounds. Returns
    /// whether the value changed.
    pub fn step(&mut self, option: WmOption, dir: i8) -> bool {
        let before = self.clone();
        let sign = dir.signum();
        match option {
            WmOption::Layout => self.layout = self.layout.next(),
            WmOption::GapsIn => {
                self.gaps_in = self
                    .gaps_in
                    .saturating_add_signed(sign)
                    .clamp(GAPS_IN_MIN, GAPS_IN_MAX);
            }
            WmOption::GapsOut => {
                self.gaps_out = self
                    .gaps_out
                    .saturating_add_signed(sign)
                    .clamp(GAPS_OUT_MIN, GAPS_OUT_MAX);
            }
            WmOption::PreserveSplit => self.preserve_split = !self.preserve_split,
            WmOption::SmartSplit => self.smart_split = !self.smart_split,
            WmOption::ForceSplit => self.force_split = self.force_split.next(),
            WmOption::Mfact => {
                self.mfact = stepped_f32(self.mfact, 0.01, MFACT_MIN, MFACT_MAX, sign);
            }
            WmOption::Orientation => self.orientation = self.orientation.next(),
            WmOption::FollowMouse => self.follow_mouse = self.follow_mouse.next(),
            WmOption::DimInactive => self.dim_inactive = !self.dim_inactive,
            WmOption::DimStrength => {
                self.dim_strength = stepped_f32(
                    self.dim_strength,
                    0.02,
                    DIM_STRENGTH_MIN,
                    DIM_STRENGTH_MAX,
                    sign,
                );
            }
        }
        *self != before
    }

    /// The value a row shows.
    pub fn display(&self, option: WmOption) -> String {
        match option {
            WmOption::Layout => self.layout.label().to_owned(),
            WmOption::GapsIn => format!("{} px", self.gaps_in),
            WmOption::GapsOut => format!("{} px", self.gaps_out),
            WmOption::PreserveSplit => on_off(self.preserve_split),
            WmOption::SmartSplit => on_off(self.smart_split),
            WmOption::ForceSplit => self.force_split.label().to_owned(),
            WmOption::Mfact => format!("{:.2}", self.mfact),
            WmOption::Orientation => self.orientation.label().to_owned(),
            WmOption::FollowMouse => self.follow_mouse.label().to_owned(),
            WmOption::DimInactive => on_off(self.dim_inactive),
            WmOption::DimStrength => format!("{:.2}", self.dim_strength),
        }
    }

    /// The Lua read of one option, for an observation or a receipt.
    pub fn observe_lua(option: WmOption) -> String {
        format!(
            "local v=hl.get_config(\"{}\"); if type(v)==\"table\" then v=v.top or v[1] else v=v end; return tostring(v)",
            option.hyprland_path()
        )
    }
}

pub const FRAME_ANGLE_MAX: u16 = 360;
pub const FRAME_ANGLE_STEP: u16 = 5;

/// ADR-007: the focus frame's colours are the product's tokens: the native
/// form of the mockup's colour picker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameColor {
    #[default]
    Primary,
    Ink,
    Tertiary,
    Error,
    SecondaryInk,
    Outline,
}

impl FrameColor {
    pub const ALL: [Self; 6] = [
        Self::Primary,
        Self::Ink,
        Self::Tertiary,
        Self::Error,
        Self::SecondaryInk,
        Self::Outline,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary",            // i18n
            Self::Ink => "Ink",                    // i18n
            Self::Tertiary => "Tertiary",          // i18n
            Self::Error => "Error",                // i18n
            Self::SecondaryInk => "Secondary ink", // i18n
            Self::Outline => "Outline",            // i18n
        }
    }

    pub const fn hex(self) -> &'static str {
        match self {
            Self::Primary => "#ff6a00",
            Self::Ink => "#f7f3ed",
            Self::Tertiary => "#8da982",
            Self::Error => "#f26367",
            Self::SecondaryInk => "#a1a6ad",
            Self::Outline => "#30373e",
        }
    }

    fn next(self, dir: i8) -> Self {
        let at = Self::ALL.iter().position(|c| *c == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

/// ADR-007: the focus frame and the edge's resize switch (`general:col.*`,
/// `general:resize_on_border`), on the Fenêtres page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FramePrefs {
    pub resize_on_border: bool,
    pub active_a: FrameColor,
    pub active_b: FrameColor,
    pub angle: u16,
    pub inactive: FrameColor,
}

impl Default for FramePrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl FramePrefs {
    pub const DEFAULT: Self = Self {
        resize_on_border: true,
        active_a: FrameColor::Primary,
        active_b: FrameColor::Primary,
        angle: 45,
        inactive: FrameColor::Outline,
    };

    pub fn is_valid(&self) -> bool {
        self.angle <= FRAME_ANGLE_MAX
    }

    fn field_valid(&self, key: &str) -> bool {
        match key {
            "resize_on_border" | "active_a" | "active_b" | "inactive" => true,
            "angle" => self.angle <= FRAME_ANGLE_MAX,
            _ => false,
        }
    }

    fn copy_field(&mut self, key: &str, from: &Self) {
        match key {
            "resize_on_border" => self.resize_on_border = from.resize_on_border,
            "active_a" => self.active_a = from.active_a,
            "active_b" => self.active_b = from.active_b,
            "angle" => self.angle = from.angle,
            "inactive" => self.inactive = from.inactive,
            _ => {}
        }
    }

    /// Parse one edited `frame` object field by field.
    fn parse_object(value: serde_json::Value) -> Self {
        let mut out = Self::default();
        let serde_json::Value::Object(incoming) = value else {
            return out;
        };
        let mut ordered: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        ordered.extend(incoming);
        for (key, value) in ordered {
            let mut one = serde_json::Map::new();
            one.insert(key.clone(), value);
            let Ok(parsed) = serde_json::from_value::<Self>(serde_json::Value::Object(one)) else {
                continue;
            };
            if parsed.field_valid(&key) {
                out.copy_field(&key, &parsed);
            }
        }
        out
    }

    pub fn step(&mut self, field: FrameField, dir: i8) -> bool {
        let before = *self;
        match field {
            FrameField::ResizeOnBorder => self.resize_on_border = !self.resize_on_border,
            FrameField::ActiveA => self.active_a = self.active_a.next(dir),
            FrameField::ActiveB => self.active_b = self.active_b.next(dir),
            FrameField::Inactive => self.inactive = self.inactive.next(dir),
            FrameField::Angle => {
                let next =
                    i32::from(self.angle) + i32::from(dir.signum()) * i32::from(FRAME_ANGLE_STEP);
                self.angle = next.clamp(0, i32::from(FRAME_ANGLE_MAX)) as u16;
            }
        }
        *self != before
    }

    pub fn display(&self, field: FrameField) -> String {
        let colour = |c: FrameColor| format!("{} · {}", c.label(), c.hex());
        match field {
            FrameField::ResizeOnBorder => on_off(self.resize_on_border),
            FrameField::ActiveA => colour(self.active_a),
            FrameField::ActiveB => colour(self.active_b),
            FrameField::Inactive => colour(self.inactive),
            FrameField::Angle => format!("{}°", self.angle),
        }
    }
}

/// ADR-007: one control of the focus frame or the edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameField {
    ResizeOnBorder,
    ActiveA,
    ActiveB,
    Angle,
    Inactive,
}

impl FrameField {
    pub const ALL: [Self; 5] = [
        Self::ResizeOnBorder,
        Self::ActiveA,
        Self::ActiveB,
        Self::Angle,
        Self::Inactive,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::ResizeOnBorder => "resize_on_border",
            Self::ActiveA => "active_a",
            Self::ActiveB => "active_b",
            Self::Angle => "angle",
            Self::Inactive => "inactive",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ResizeOnBorder => "Resize at the edge", // i18n
            Self::ActiveA => "Active, first colour",      // i18n
            Self::ActiveB => "Active, second colour",     // i18n
            Self::Angle => "Gradient angle",              // i18n
            Self::Inactive => "Inactive",                 // i18n
        }
    }

    pub fn is_stepper(self) -> bool {
        matches!(self, Self::Angle)
    }
}

/// ADR-006/ADR-007: what `wm.json` holds: the eleven window options flat,
/// and the focus frame / edge preferences under `frame`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WmPrefs {
    #[serde(flatten)]
    pub options: WmOptions,
    #[serde(default)]
    pub frame: FramePrefs,
}

impl Default for WmPrefs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl WmPrefs {
    pub const DEFAULT: Self = Self {
        options: WmOptions::DEFAULT,
        frame: FramePrefs::DEFAULT,
    };

    pub fn is_valid(&self) -> bool {
        self.options.is_valid() && self.frame.is_valid()
    }

    /// The Hyprland Lua table that puts every stored option, the resize
    /// switch and the focus frame in force.
    pub fn lua_config(&self) -> String {
        let o = &self.options;
        let f = &self.frame;
        format!(
            concat!(
                "hl.config({{",
                "general={{layout=\"{}\",gaps_in={},gaps_out={},resize_on_border={},",
                "col={{active_border={{{}}},inactive_border=\"{}\"}}}},",
                "dwindle={{preserve_split={},smart_split={},force_split={}}},",
                "master={{mfact={},orientation=\"{}\"}},",
                "input={{follow_mouse={}}},",
                "decoration={{dim_inactive={},dim_strength={}}}",
                "}})"
            ),
            o.layout.label().to_lowercase(),
            o.gaps_in,
            o.gaps_out,
            f.resize_on_border,
            active_border(f),
            hypr_color(f.inactive),
            o.preserve_split,
            o.smart_split,
            o.force_split.value(),
            float(o.mfact),
            o.orientation.value(),
            o.follow_mouse.value(),
            o.dim_inactive,
            float(o.dim_strength),
        )
    }
}

fn hypr_color(colour: FrameColor) -> String {
    format!("rgba({}ee)", colour.hex().trim_start_matches('#'))
}

fn active_border(frame: &FramePrefs) -> String {
    format!(
        "colors={{\"{}\",\"{}\"}},angle={}",
        hypr_color(frame.active_a),
        hypr_color(frame.active_b),
        frame.angle
    )
}

fn on_off(on: bool) -> String {
    if on {
        "On".to_owned() // i18n
    } else {
        "Off".to_owned() // i18n
    }
}

fn float(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn stepped_f32(value: f32, step: f32, min: f32, max: f32, dir: i8) -> f32 {
    let steps = ((value - min) / step).round() as i32;
    let max_steps = ((max - min) / step).round() as i32;
    let next = (steps + i32::from(dir)).clamp(0, max_steps);
    ((min + next as f32 * step) * 100.0).round() / 100.0
}

/// What an edited `wm.json` still says, field by field: an unknown key, a
/// wrong type or a value out of its domain loses only its own field.
pub fn parse_prefs(text: &str) -> WmPrefs {
    let Ok(serde_json::Value::Object(incoming)) = serde_json::from_str(text) else {
        return WmPrefs::default();
    };
    let mut out = WmPrefs::default();
    let mut ordered: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    ordered.extend(incoming);
    for (key, value) in ordered {
        if key == "frame" {
            out.frame = FramePrefs::parse_object(value);
            continue;
        }
        let mut one = serde_json::Map::new();
        one.insert(key.clone(), value);
        let Ok(parsed) = serde_json::from_value::<WmOptions>(serde_json::Value::Object(one)) else {
            continue;
        };
        if parsed.field_valid(&key) {
            out.options.copy_field(&key, &parsed);
        }
    }
    out
}

/// The options alone, as ADR-006 exposed them.
pub fn parse_wm(text: &str) -> WmOptions {
    parse_prefs(text).options
}

pub fn path() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))
        .map(|c| c.join("gnosix").join("wm.json"))
}

fn read() -> WmPrefs {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse_prefs(&t))
        .unwrap_or_default()
}

struct Cache {
    prefs: WmPrefs,
    modified: Option<SystemTime>,
    checked: Option<Instant>,
}

static CACHE: RwLock<Option<Cache>> = RwLock::new(None);

/// The window preferences now (the defaults in tests).
pub fn current() -> WmPrefs {
    if cfg!(test) {
        return WmPrefs::default();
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

/// Store the preferences (atomically); invalid values are refused.
pub fn save(prefs: &WmPrefs) -> std::io::Result<()> {
    if !prefs.is_valid() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid window options",
        ));
    }
    let path = path()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no config directory"))?;
    let dir = path.parent().expect("a file in a directory");
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".wm.json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(prefs)?)?;
    std::fs::rename(&tmp, &path)?;
    if let Ok(mut cache) = CACHE.write() {
        *cache = None;
    }
    Ok(())
}

/// Put the stored preferences in force in Hyprland (the compositor stays
/// the engine; `hyprctl eval` runs the Lua table through the active instance).
pub fn project(prefs: &WmPrefs) -> Result<(), String> {
    let out = std::process::Command::new("hyprctl")
        .args(["eval", &prefs.lua_config()])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if said.is_empty() && err.is_empty() {
            "refused".to_owned()
        } else {
            format!("{said} {err}").trim().to_owned()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_mockup_wm_defaults_and_valid() {
        let d = WmOptions::default();
        assert_eq!(d, WmOptions::DEFAULT);
        assert!(d.is_valid());
        assert_eq!(d.layout, Layout::Dwindle);
        assert_eq!((d.gaps_in, d.gaps_out), (5, 10));
        assert!(!d.preserve_split && !d.smart_split);
        assert_eq!(d.force_split, ForceSplit::Cursor);
        assert_eq!((d.mfact, d.orientation), (0.55, Orientation::Left));
        assert_eq!(d.follow_mouse, FollowMouse::Follow);
        assert!(!d.dim_inactive);
        assert_eq!(d.dim_strength, 0.2);
    }

    #[test]
    fn steps_stay_in_their_domain_and_quantize() {
        let mut o = WmOptions::default();
        assert!(o.step(WmOption::Layout, 1));
        assert_eq!(o.layout, Layout::Master);
        assert!(o.step(WmOption::Layout, 1));
        assert_eq!(o.layout, Layout::Dwindle);
        for _ in 0..50 {
            o.step(WmOption::GapsIn, 1);
        }
        assert_eq!(o.gaps_in, GAPS_IN_MAX);
        for _ in 0..50 {
            o.step(WmOption::GapsOut, -1);
        }
        assert_eq!(o.gaps_out, GAPS_OUT_MIN);
        o.mfact = 0.55;
        assert!(o.step(WmOption::Mfact, -1));
        assert_eq!(o.mfact, 0.54);
        for _ in 0..100 {
            o.step(WmOption::Mfact, 1);
        }
        assert_eq!(o.mfact, MFACT_MAX);
        o.dim_strength = 0.0;
        for _ in 0..100 {
            o.step(WmOption::DimStrength, -1);
        }
        assert_eq!(o.dim_strength, DIM_STRENGTH_MIN);
        assert!(o.step(WmOption::DimInactive, 1));
        assert!(o.dim_inactive);
        // A choice cycles its whole domain.
        let mut seen = 0;
        for _ in 0..Orientation::ALL.len() {
            if o.orientation == Orientation::Left {
                seen += 1;
            }
            o.step(WmOption::Orientation, 1);
        }
        assert_eq!(seen, 1);
        assert_eq!(o.orientation, Orientation::Left);
        assert!(o.is_valid());
    }

    #[test]
    fn an_edited_file_loses_only_its_bad_fields() {
        let o = parse_wm(
            r#"{"layout":"master","gapsIn":99,"gapsOut":22,"preserveSplit":true,
                "mfact":0.4,"orientation":"bogus","followMouse":"separate",
                "dimInactive":true,"dimStrength":1.5,"extra":"gone"}"#,
        );
        assert_eq!(o.layout, Layout::Master);
        assert_eq!(o.gaps_in, 5, "out of range falls back to the default");
        assert_eq!(o.gaps_out, 22);
        assert!(o.preserve_split);
        assert_eq!(o.mfact, 0.4);
        assert_eq!(o.orientation, Orientation::Left);
        assert_eq!(o.follow_mouse, FollowMouse::Separate);
        assert!(o.dim_inactive);
        assert_eq!(o.dim_strength, 0.2);
        assert!(o.is_valid());
        assert_eq!(parse_wm("not json"), WmOptions::default());
    }

    #[test]
    fn frame_defaults_step_within_their_domain_and_parse_field_by_field() {
        let mut f = FramePrefs::default();
        assert_eq!(f, FramePrefs::DEFAULT);
        assert!(f.is_valid());
        assert!(f.resize_on_border);
        assert_eq!(
            (f.active_a, f.active_b, f.inactive),
            (
                FrameColor::Primary,
                FrameColor::Primary,
                FrameColor::Outline
            )
        );
        assert_eq!(f.angle, 45);
        assert!(f.step(FrameField::ResizeOnBorder, 1));
        assert!(!f.resize_on_border);
        assert!(f.step(FrameField::ActiveA, 1));
        assert_eq!(f.active_a, FrameColor::Ink);
        assert!(f.step(FrameField::ActiveA, -1));
        assert_eq!(f.active_a, FrameColor::Primary);
        assert!(f.step(FrameField::Inactive, 1));
        assert_eq!(f.inactive, FrameColor::Primary);
        assert!(f.step(FrameField::Angle, 1));
        assert_eq!(f.angle, 50);
        for _ in 0..100 {
            f.step(FrameField::Angle, 1);
        }
        assert_eq!(f.angle, FRAME_ANGLE_MAX);
        for _ in 0..100 {
            f.step(FrameField::Angle, -1);
        }
        assert_eq!(f.angle, 0);
        assert!(f.is_valid());
        let parsed = parse_prefs(
            r#"{"frame":{"resize_on_border":false,"active_a":"tertiary",
                "active_b":"bogus","angle":999,"inactive":"error","extra":1}}"#,
        );
        assert!(!parsed.frame.resize_on_border);
        assert_eq!(parsed.frame.active_a, FrameColor::Tertiary);
        assert_eq!(
            parsed.frame.active_b,
            FrameColor::Primary,
            "bad field keeps default"
        );
        assert_eq!(parsed.frame.angle, 45, "out of range keeps default");
        assert_eq!(parsed.frame.inactive, FrameColor::Error);
        // An older ADR-006 file without `frame` keeps the frame defaults and
        // still reads its options.
        let old = parse_prefs(r#"{"layout":"master","gapsIn":7}"#);
        assert_eq!(old.options.layout, Layout::Master);
        assert_eq!(old.options.gaps_in, 7);
        assert_eq!(old.frame, FramePrefs::DEFAULT);
    }

    #[test]
    fn the_lua_projection_names_every_option_at_its_hyprland_path() {
        let mut p = WmPrefs::default();
        assert_eq!(
            p.lua_config(),
            "hl.config({general={layout=\"dwindle\",gaps_in=5,gaps_out=10,resize_on_border=true,\
             col={active_border={colors={\"rgba(ff6a00ee)\",\"rgba(ff6a00ee)\"},angle=45},inactive_border=\"rgba(30373eee)\"}},\
             dwindle={preserve_split=false,smart_split=false,force_split=0},\
             master={mfact=0.55,orientation=\"left\"},\
             input={follow_mouse=1},\
             decoration={dim_inactive=false,dim_strength=0.2}})"
        );
        p.options.layout = Layout::Master;
        p.options.gaps_in = 0;
        p.options.gaps_out = 40;
        p.options.preserve_split = true;
        p.options.smart_split = true;
        p.options.force_split = ForceSplit::Right;
        p.options.mfact = MFACT_MAX;
        p.options.orientation = Orientation::Center;
        p.options.follow_mouse = FollowMouse::Separate;
        p.options.dim_inactive = true;
        p.options.dim_strength = DIM_STRENGTH_MAX;
        p.frame.resize_on_border = false;
        p.frame.active_a = FrameColor::Ink;
        p.frame.active_b = FrameColor::Error;
        p.frame.angle = 0;
        p.frame.inactive = FrameColor::Primary;
        assert_eq!(
            p.lua_config(),
            "hl.config({general={layout=\"master\",gaps_in=0,gaps_out=40,resize_on_border=false,\
             col={active_border={colors={\"rgba(f7f3edee)\",\"rgba(f26367ee)\"},angle=0},inactive_border=\"rgba(ff6a00ee)\"}},\
             dwindle={preserve_split=true,smart_split=true,force_split=2},\
             master={mfact=0.8,orientation=\"center\"},\
             input={follow_mouse=3},\
             decoration={dim_inactive=true,dim_strength=0.8}})"
        );
        let mut paths = std::collections::BTreeSet::new();
        for option in WmOption::ALL {
            assert!(paths.insert(option.hyprland_path()));
            assert!(WmOptions::observe_lua(option).contains(option.hyprland_path()));
            assert!(p.options.display(option).chars().count() >= 2);
        }
        assert_eq!(paths.len(), WmOption::ALL.len());
        for field in FrameField::ALL {
            assert!(!p.frame.display(field).is_empty());
            assert!(!field.slug().is_empty());
        }
        for colour in FrameColor::ALL {
            assert!(colour.hex().starts_with('#'));
            assert!(!colour.label().is_empty());
        }
    }

    #[test]
    fn save_refuses_an_out_of_range_value() {
        let bad = WmPrefs {
            options: WmOptions {
                gaps_in: 21,
                ..WmOptions::default()
            },
            ..WmPrefs::default()
        };
        assert!(!bad.is_valid());
        assert!(save(&bad).is_err());
        let bad_angle = WmPrefs {
            frame: FramePrefs {
                angle: FRAME_ANGLE_MAX + 1,
                ..FramePrefs::default()
            },
            ..WmPrefs::default()
        };
        assert!(!bad_angle.is_valid());
        assert!(save(&bad_angle).is_err());
    }
}
