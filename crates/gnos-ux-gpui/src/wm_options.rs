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

/// ADR-007/ADR-009: the focus frame's colours. The mockup's colour picker is a
/// text entry here: either a product token or any `#rrggbb`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameColor {
    #[default]
    Primary,
    Ink,
    Tertiary,
    Error,
    SecondaryInk,
    Outline,
    Custom(u32),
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
            Self::Custom(_) => "Custom",           // i18n
        }
    }

    fn token_name(self) -> Option<&'static str> {
        match self {
            Self::Primary => Some("primary"),
            Self::Ink => Some("ink"),
            Self::Tertiary => Some("tertiary"),
            Self::Error => Some("error"),
            Self::SecondaryInk => Some("secondary_ink"),
            Self::Outline => Some("outline"),
            Self::Custom(_) => None,
        }
    }

    pub fn hex(self) -> String {
        match self {
            Self::Primary => "#ff6a00".to_owned(),
            Self::Ink => "#f7f3ed".to_owned(),
            Self::Tertiary => "#8da982".to_owned(),
            Self::Error => "#f26367".to_owned(),
            Self::SecondaryInk => "#a1a6ad".to_owned(),
            Self::Outline => "#30373e".to_owned(),
            Self::Custom(value) => format!("#{value:06x}"),
        }
    }

    /// A token's name or any `#rrggbb` (a missing `#` is accepted).
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim();
        let normalised = trimmed.to_ascii_lowercase();
        let token = match normalised.as_str() {
            "primary" => Some(Self::Primary),
            "ink" => Some(Self::Ink),
            "tertiary" => Some(Self::Tertiary),
            "error" => Some(Self::Error),
            "secondary_ink" | "secondary ink" | "secondaryink" => Some(Self::SecondaryInk),
            "outline" => Some(Self::Outline),
            _ => None,
        };
        if let Some(colour) = token {
            return Some(colour);
        }
        let digits = normalised.strip_prefix('#').unwrap_or(&normalised);
        if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()) {
            u32::from_str_radix(digits, 16).ok().map(Self::Custom)
        } else {
            None
        }
    }

    fn next(self, dir: i8) -> Self {
        if matches!(self, Self::Custom(_)) {
            return if dir.signum() >= 0 {
                Self::Primary
            } else {
                Self::Outline
            };
        }
        let at = Self::ALL.iter().position(|c| *c == self).unwrap_or(0) as isize;
        let n = Self::ALL.len() as isize;
        Self::ALL[(at + isize::from(dir.signum())).rem_euclid(n) as usize]
    }
}

impl Serialize for FrameColor {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.token_name() {
            Some(name) => serializer.serialize_str(name),
            None => serializer.serialize_str(&self.hex()),
        }
    }
}

impl<'de> Deserialize<'de> for FrameColor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown frame colour {text:?}")))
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

    /// ADR-009: apply a typed colour (token or custom hex) to one of the
    /// three frame colours.
    pub fn set_color(&mut self, field: FrameField, colour: FrameColor) -> bool {
        let target = match field {
            FrameField::ActiveA => &mut self.active_a,
            FrameField::ActiveB => &mut self.active_b,
            FrameField::Inactive => &mut self.inactive,
            FrameField::ResizeOnBorder | FrameField::Angle => return false,
        };
        if *target == colour {
            return false;
        }
        *target = colour;
        true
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

pub const RULE_SIZE_MIN: u16 = 200;
pub const RULE_SIZE_MAX: u16 = 1600;
pub const RULE_SIZE_STEP: u16 = 20;
pub const RULE_WIDTH_DEFAULT: u16 = 800;
pub const RULE_HEIGHT_DEFAULT: u16 = 560;
pub const RULE_WORKSPACE_MAX: u8 = 10;
pub const RULE_LIMIT: usize = 128;

/// Where a rule sends the application's windows: any, a numbered workspace,
/// or the special workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleWorkspace {
    Number(u8),
    Special,
}

impl Serialize for RuleWorkspace {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Number(n) => serializer.serialize_u8(*n),
            Self::Special => serializer.serialize_str("special"),
        }
    }
}

impl<'de> Deserialize<'de> for RuleWorkspace {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = RuleWorkspace;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a workspace number or \"special\"")
            }
            fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Self::Value, E> {
                u8::try_from(value)
                    .map(RuleWorkspace::Number)
                    .map_err(|_| E::custom("workspace out of range"))
            }
            fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Self::Value, E> {
                u8::try_from(value)
                    .map(RuleWorkspace::Number)
                    .map_err(|_| E::custom("workspace out of range"))
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                if value == "special" {
                    Ok(RuleWorkspace::Special)
                } else {
                    Err(E::custom("unknown workspace"))
                }
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

/// The rule fields the page controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleField {
    Float,
    Width,
    Height,
    Pin,
    Workspace,
    Silent,
}

impl RuleField {
    pub const ALL: [Self; 6] = [
        Self::Float,
        Self::Width,
        Self::Height,
        Self::Pin,
        Self::Workspace,
        Self::Silent,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Width => "width",
            Self::Height => "height",
            Self::Pin => "pin",
            Self::Workspace => "workspace",
            Self::Silent => "silent",
        }
    }

    pub fn is_stepper(self) -> bool {
        matches!(self, Self::Width | Self::Height)
    }
}

/// ADR-008: one application's window rule (the mockup's `wm.rules` row).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WmRule {
    pub app: String,
    /// The window class the rule matches; derived from the installed
    /// application when the rule is added.
    pub class: String,
    #[serde(rename = "float")]
    pub float: bool,
    pub width: u16,
    pub height: u16,
    pub pin: bool,
    pub ws: Option<RuleWorkspace>,
    pub silent: bool,
}

impl Default for WmRule {
    fn default() -> Self {
        Self {
            app: String::new(),
            class: String::new(),
            float: false,
            width: RULE_WIDTH_DEFAULT,
            height: RULE_HEIGHT_DEFAULT,
            pin: false,
            ws: None,
            silent: false,
        }
    }
}

impl WmRule {
    pub fn new(app: &str, class: &str) -> Self {
        Self {
            app: app.to_owned(),
            class: class.to_owned(),
            ..Self::default()
        }
    }

    pub fn is_valid(&self) -> bool {
        let text_ok = |s: &str, max: usize| {
            !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
        };
        text_ok(&self.app, 128)
            && text_ok(&self.class, 256)
            && (RULE_SIZE_MIN..=RULE_SIZE_MAX).contains(&self.width)
            && (RULE_SIZE_MIN..=RULE_SIZE_MAX).contains(&self.height)
            && (!self.pin || self.float)
            && self
                .ws
                .is_none_or(|ws| !matches!(ws, RuleWorkspace::Number(n) if !(1..=RULE_WORKSPACE_MAX).contains(&n)))
    }

    pub fn step(&mut self, field: RuleField, dir: i8) -> bool {
        let before = self.clone();
        match field {
            RuleField::Float => {
                self.float = !self.float;
                if !self.float {
                    self.pin = false;
                }
            }
            RuleField::Width => {
                self.width = stepped_u16(
                    self.width,
                    RULE_SIZE_STEP,
                    RULE_SIZE_MIN,
                    RULE_SIZE_MAX,
                    dir,
                );
            }
            RuleField::Height => {
                self.height = stepped_u16(
                    self.height,
                    RULE_SIZE_STEP,
                    RULE_SIZE_MIN,
                    RULE_SIZE_MAX,
                    dir,
                );
            }
            RuleField::Pin => {
                if self.float {
                    self.pin = !self.pin;
                }
            }
            RuleField::Workspace => {
                self.ws = next_workspace(self.ws, dir);
                if self.ws.is_none() {
                    self.silent = false;
                }
            }
            RuleField::Silent => {
                if self.ws.is_some() {
                    self.silent = !self.silent;
                }
            }
        }
        *self != before
    }

    /// The Hyprland class regex the rule matches, built from its class.
    fn class_pattern(&self) -> String {
        format!("^({})$", regex_escape(&self.class))
    }

    fn canonical(&self) -> String {
        let ws = match self.ws {
            None => "none".to_owned(),
            Some(RuleWorkspace::Number(n)) => n.to_string(),
            Some(RuleWorkspace::Special) => "special".to_owned(),
        };
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.app, self.class, self.float, self.width, self.height, self.pin, ws, self.silent
        )
    }

    /// The stable named rule: a new value is a new name, so the previous
    /// declaration is neutralised instead of merged with the new one.
    pub fn lua_name(&self) -> String {
        format!("gnosix.wm.{:016x}", fnv1a64(&self.canonical()))
    }

    /// One `hl.window_rule` declaration for this rule.
    pub fn lua_declaration(&self) -> String {
        let mut fields = vec![
            format!("name = \"{}\"", self.lua_name()),
            format!(
                "match = {{ class = \"{}\" }}",
                lua_escape(&self.class_pattern())
            ),
            format!("float = {}", self.float),
        ];
        if self.float {
            fields.push(format!("size = \"{} {}\"", self.width, self.height));
            fields.push(format!("pin = {}", self.pin));
        }
        if let Some(ws) = self.ws {
            let target = match ws {
                RuleWorkspace::Number(n) => n.to_string(),
                RuleWorkspace::Special => "special".to_owned(),
            };
            fields.push(format!(
                "workspace = \"{}{}\"",
                target,
                if self.silent { " silent" } else { "" }
            ));
        }
        format!("hl.window_rule({{ {} }})", fields.join(", "))
    }
}

/// A declaration that keeps a previous rule name while matching nothing: the
/// named rule stays in Hyprland's table but no window answers it.
pub fn neutralize_lua(name: &str) -> String {
    format!(
        "hl.window_rule({{ name = \"{}\", match = {{ class = \"^$\" }} }})",
        lua_escape(name)
    )
}

fn stepped_u16(value: u16, step: u16, min: u16, max: u16, dir: i8) -> u16 {
    let steps = i32::from(value.saturating_sub(min)) / i32::from(step);
    let max_steps = i32::from(max - min) / i32::from(step);
    let next = (steps + i32::from(dir.signum())).clamp(0, max_steps);
    (min + next as u16 * step).clamp(min, max)
}

fn next_workspace(current: Option<RuleWorkspace>, dir: i8) -> Option<RuleWorkspace> {
    // 0 = none, 1..=10 = numbered workspaces, 11 = special.
    let at: i32 = match current {
        None => 0,
        Some(RuleWorkspace::Number(n)) => i32::from(n),
        Some(RuleWorkspace::Special) => i32::from(RULE_WORKSPACE_MAX) + 1,
    };
    let count = i32::from(RULE_WORKSPACE_MAX) + 2;
    let next = (at + i32::from(dir.signum())).rem_euclid(count);
    match next {
        0 => None,
        1..=10 => Some(RuleWorkspace::Number(next as u8)),
        _ => Some(RuleWorkspace::Special),
    }
}

/// The workspace a rule names, for the page and receipts.
pub fn workspace_label(ws: Option<RuleWorkspace>) -> String {
    match ws {
        None => "None".to_owned(), // i18n
        Some(RuleWorkspace::Number(n)) => n.to_string(),
        Some(RuleWorkspace::Special) => "Special".to_owned(), // i18n
    }
}

fn fnv1a64(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn regex_escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if matches!(
            c,
            '\\' | '.' | '+' | '*' | '?' | '(' | ')' | '|' | '[' | ']' | '{' | '}' | '^' | '$'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn lua_escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

/// One installed application the rule list can name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WmAppInfo {
    pub id: String,
    pub name: String,
    pub class: String,
}

/// ADR-006/ADR-007: what `wm.json` holds: the eleven window options flat,
/// and the focus frame / edge preferences under `frame`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WmPrefs {
    #[serde(flatten)]
    pub options: WmOptions,
    #[serde(default)]
    pub frame: FramePrefs,
    #[serde(default)]
    pub rules: Vec<WmRule>,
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
        rules: Vec::new(),
    };

    pub fn is_valid(&self) -> bool {
        self.options.is_valid()
            && self.frame.is_valid()
            && self.rules.len() <= RULE_LIMIT
            && self.rules.iter().all(WmRule::is_valid)
            && self
                .rules
                .iter()
                .map(|r| r.app.as_str())
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == self.rules.len()
    }

    pub fn add_rule(&mut self, app: &str, class: &str) -> bool {
        if self.rules.len() >= RULE_LIMIT || self.rules.iter().any(|r| r.app == app) {
            return false;
        }
        let rule = WmRule::new(app, class);
        if !rule.is_valid() {
            return false;
        }
        self.rules.push(rule);
        true
    }

    pub fn remove_rule(&mut self, index: usize) -> bool {
        if index >= self.rules.len() {
            return false;
        }
        self.rules.remove(index);
        true
    }

    pub fn step_rule(&mut self, index: usize, field: RuleField, dir: i8) -> bool {
        let Some(rule) = self.rules.get_mut(index) else {
            return false;
        };
        rule.step(field, dir)
    }

    /// The full Lua code for a projection: the configuration, each active
    /// rule, and the neutralisation of previously named rules that are gone.
    pub fn projection(&self, neutralized: &[String]) -> String {
        let mut code = self.lua_config();
        for rule in &self.rules {
            code.push('\n');
            code.push_str(&rule.lua_declaration());
        }
        for name in neutralized {
            code.push('\n');
            code.push_str(&neutralize_lua(name));
        }
        code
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
        if key == "rules" {
            let mut rules = Vec::new();
            if let serde_json::Value::Array(items) = value {
                for item in items {
                    if rules.len() >= RULE_LIMIT {
                        break;
                    }
                    let Ok(rule) = serde_json::from_value::<WmRule>(item) else {
                        continue;
                    };
                    if rule.is_valid() && !rules.iter().any(|r: &WmRule| r.app == rule.app) {
                        rules.push(rule);
                    }
                }
            }
            out.rules = rules;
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

/// Where the names of the last projected Lua rules are kept, outside the
/// user's preferences: `$XDG_STATE_HOME/gnosix/wm-projected.json`.
pub fn projected_state_path() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".local").join("state"))
        })
        .map(|s| s.join("gnosix").join("wm-projected.json"))
}

fn read_projected_from(path: &std::path::Path) -> std::collections::BTreeSet<String> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .map(|names| names.into_iter().collect())
        .unwrap_or_default()
}

fn write_projected_to(
    path: &std::path::Path,
    names: &std::collections::BTreeSet<String>,
) -> std::io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "no parent"))?;
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".wm-projected.json.{}.tmp", std::process::id()));
    let list: Vec<&String> = names.iter().collect();
    std::fs::write(&tmp, serde_json::to_string(&list)?)?;
    std::fs::rename(&tmp, path)
}

/// The Lua to send next and the set of names to remember, given the names
/// projected last time. Any previous name absent from `prefs.rules` is
/// neutralised by a rule that matches no window.
pub fn projection_after(
    previous: &std::collections::BTreeSet<String>,
    prefs: &WmPrefs,
) -> (String, std::collections::BTreeSet<String>) {
    let current: std::collections::BTreeSet<String> =
        prefs.rules.iter().map(WmRule::lua_name).collect();
    let gone: Vec<String> = previous.difference(&current).cloned().collect();
    (prefs.projection(&gone), current)
}

/// Put the stored preferences in force in Hyprland (the compositor stays
/// the engine; `hyprctl eval` runs the Lua table through the active instance).
/// A rule that disappeared since the last projection has its named
/// declaration neutralised, even across a Gnosix restart or a hand edit.
pub fn project(prefs: &WmPrefs) -> Result<(), String> {
    let state_path = projected_state_path();
    let previous = state_path
        .as_deref()
        .map(read_projected_from)
        .unwrap_or_default();
    let (code, current) = projection_after(&previous, prefs);
    let out = std::process::Command::new("hyprctl")
        .args(["eval", &code])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        if let Some(path) = state_path.as_deref() {
            let _ = write_projected_to(path, &current);
        }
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
    #[test]
    fn rules_add_step_validate_and_parse() {
        let mut p = WmPrefs::default();
        assert!(p.add_rule("files.desktop", "files"));
        assert!(!p.add_rule("files.desktop", "other"), "one rule per app");
        assert!(p.add_rule("org.mozilla.firefox.desktop", "firefox"));
        assert_eq!(p.rules.len(), 2);
        assert!(p.is_valid());

        // Floating, size, pin: pin leaves with floating.
        assert!(p.step_rule(0, RuleField::Float, 1));
        assert!(p.rules[0].float);
        assert!(
            p.step_rule(0, RuleField::Pin, 1),
            "pin joins while floating"
        );
        assert!(p.rules[0].pin);
        assert!(p.step_rule(0, RuleField::Width, 1));
        assert_eq!(p.rules[0].width, RULE_WIDTH_DEFAULT + RULE_SIZE_STEP);
        assert!(p.step_rule(0, RuleField::Height, -1));
        assert_eq!(p.rules[0].height, RULE_HEIGHT_DEFAULT - RULE_SIZE_STEP);
        assert!(p.step_rule(0, RuleField::Float, 1));
        assert!(!p.rules[0].float);
        assert!(!p.rules[0].pin, "turning floating off clears pin");
        assert!(
            !p.step_rule(0, RuleField::Pin, 1),
            "no pin without floating"
        );

        // Workspace cycles none, 1..=10, special; silent follows.
        assert_eq!(p.rules[0].ws, None);
        assert!(!p.step_rule(0, RuleField::Silent, 1));
        for expected in 1..=RULE_WORKSPACE_MAX {
            assert!(p.step_rule(0, RuleField::Workspace, 1));
            assert_eq!(p.rules[0].ws, Some(RuleWorkspace::Number(expected)));
        }
        assert!(p.step_rule(0, RuleField::Workspace, 1));
        assert_eq!(p.rules[0].ws, Some(RuleWorkspace::Special));
        assert!(p.step_rule(0, RuleField::Silent, 1));
        assert!(p.rules[0].silent);
        assert!(p.step_rule(0, RuleField::Workspace, 1));
        assert_eq!(p.rules[0].ws, None);
        assert!(!p.rules[0].silent, "no silent launch without a workspace");

        // Size bounds.
        for _ in 0..100 {
            p.step_rule(0, RuleField::Width, -1);
        }
        assert_eq!(p.rules[0].width, RULE_SIZE_MIN);
        for _ in 0..200 {
            p.step_rule(0, RuleField::Width, 1);
        }
        assert_eq!(p.rules[0].width, RULE_SIZE_MAX);

        // Removal and parse: invalid or duplicate rules lose only themselves.
        assert!(p.remove_rule(0));
        assert_eq!(p.rules.len(), 1);
        assert!(!p.remove_rule(9));
        let parsed = parse_prefs(
            r#"{"rules":[
                {"app":"a.desktop","class":"a","float":true,"width":900,"height":500,
                 "pin":true,"ws":2,"silent":true},
                {"app":"a.desktop","class":"again","float":true},
                {"app":"b.desktop","class":"b","width":50},
                {"app":"c.desktop","class":"c","pin":true},
                {"app":"d.desktop","class":"d","ws":11},
                {"app":"e.desktop","class":"e","ws":"special","float":false}
            ]}"#,
        );
        assert_eq!(
            parsed.rules.len(),
            2,
            "only a.desktop and e.desktop are valid"
        );
        assert_eq!(parsed.rules[0].app, "a.desktop");
        assert_eq!(parsed.rules[0].ws, Some(RuleWorkspace::Number(2)));
        assert!(parsed.rules[0].silent && parsed.rules[0].pin);
        assert_eq!(parsed.rules[1].app, "e.desktop");
        assert_eq!(parsed.rules[1].ws, Some(RuleWorkspace::Special));
        assert!(parse_prefs(r#"{"layout":"master"}"#).rules.is_empty());
    }

    #[test]
    fn rule_lua_declarations_are_named_and_escaped() {
        let mut rule = WmRule::new("org.mozilla.firefox.desktop", "firefox.app");
        assert!(rule.is_valid());
        let plain = rule.lua_name();
        assert!(plain.starts_with("gnosix.wm."));
        let decl = rule.lua_declaration();
        assert!(decl.contains(&format!("name = \"{plain}\"")));
        assert!(decl.contains(r#"match = { class = "^(firefox\\.app)$" }"#));
        assert!(decl.contains("float = false"));
        assert!(!decl.contains("size ="));
        assert!(!decl.contains("workspace ="));

        rule.float = true;
        rule.width = 900;
        rule.height = 500;
        rule.pin = true;
        rule.ws = Some(RuleWorkspace::Number(3));
        rule.silent = true;
        let full = rule.lua_declaration();
        assert_ne!(rule.lua_name(), plain, "a changed rule is a new name");
        assert!(full.contains("float = true"));
        assert!(full.contains(r#"size = "900 500""#));
        assert!(full.contains("pin = true"));
        assert!(full.contains(r#"workspace = "3 silent""#));
        rule.ws = Some(RuleWorkspace::Special);
        assert!(
            rule.lua_declaration()
                .contains(r#"workspace = "special silent""#)
        );

        let mut p = WmPrefs::default();
        p.rules.push(rule);
        let gone = vec!["gnosix.wm.0000000000000000".to_owned()];
        let code = p.projection(&gone);
        assert!(code.starts_with(&p.lua_config()));
        assert!(code.contains("hl.window_rule("));
        assert!(code.contains(&gone[0]));
        assert_eq!(
            neutralize_lua("gnosix.wm.abc"),
            r#"hl.window_rule({ name = "gnosix.wm.abc", match = { class = "^$" } })"#
        );
        assert!(
            WmRule::new("bad", "")
                .lua_declaration()
                .contains(r#"match = { class = "^()$" }"#)
        );
        assert!(!WmRule::new("bad", "").is_valid());
        assert!(
            !WmRule {
                pin: true,
                ..WmRule::new("app", "app")
            }
            .is_valid()
        );
    }
    #[test]
    fn frame_colours_accept_tokens_and_custom_hex() {
        assert_eq!(FrameColor::parse("ink"), Some(FrameColor::Ink));
        assert_eq!(
            FrameColor::parse("Secondary Ink"),
            Some(FrameColor::SecondaryInk)
        );
        assert_eq!(
            FrameColor::parse("#A1b2C3"),
            Some(FrameColor::Custom(0xa1b2c3))
        );
        assert_eq!(
            FrameColor::parse("123456"),
            Some(FrameColor::Custom(0x123456))
        );
        assert_eq!(FrameColor::parse("zzzzzz"), None);
        assert_eq!(FrameColor::parse("#12345"), None);
        assert_eq!(FrameColor::Custom(0x123456).hex(), "#123456");
        assert_eq!(FrameColor::Custom(0x123456).label(), "Custom");
        assert_eq!(serde_json::to_string(&FrameColor::Ink).unwrap(), "\"ink\"");
        assert_eq!(
            serde_json::to_string(&FrameColor::Custom(0x123456)).unwrap(),
            "\"#123456\""
        );
        let mut prefs = WmPrefs::default();
        assert!(
            prefs
                .frame
                .set_color(FrameField::ActiveA, FrameColor::Custom(0x123456))
        );
        assert!(
            !prefs
                .frame
                .set_color(FrameField::ActiveA, FrameColor::Custom(0x123456))
        );
        assert!(
            !prefs
                .frame
                .set_color(FrameField::Angle, FrameColor::Primary)
        );
        assert!(prefs.lua_config().contains("rgba(123456ee)"));
        let round = parse_prefs(&serde_json::to_string(&prefs).unwrap());
        assert_eq!(round.frame.active_a, FrameColor::Custom(0x123456));
        assert_eq!(round.frame.active_b, FrameColor::Primary);
        let parsed = parse_prefs(
            r##"{"frame":{"active_a":"#00aaff","active_b":"not-a-colour","inactive":"tertiary"}}"##,
        );
        assert_eq!(parsed.frame.active_a, FrameColor::Custom(0x00aaff));
        assert_eq!(
            parsed.frame.active_b,
            FrameColor::Primary,
            "bad colour keeps default"
        );
        assert_eq!(parsed.frame.inactive, FrameColor::Tertiary);
    }
    #[test]
    fn projection_history_neutralizes_removed_rules_and_persists_across_restarts() {
        let mut prefs = WmPrefs::default();
        assert!(prefs.add_rule("a.desktop", "a"));
        assert!(prefs.add_rule("b.desktop", "b"));
        let names: std::collections::BTreeSet<String> =
            prefs.rules.iter().map(WmRule::lua_name).collect();
        // First projection: nothing to neutralise.
        let (code, remembered) = projection_after(&std::collections::BTreeSet::new(), &prefs);
        assert!(!code.contains("match = { class = \"^$\" }"));
        assert_eq!(remembered, names);
        // No change: nothing to neutralise.
        let (same, _) = projection_after(&remembered, &prefs);
        assert!(!same.contains("match = { class = \"^$\" }"));
        // b is removed while Gnosix was not running: the remembered name
        // comes from the state file and is neutralised, a stays declared.
        let removed = WmPrefs {
            rules: vec![prefs.rules[0].clone()],
            ..prefs.clone()
        };
        let (after, now) = projection_after(&remembered, &removed);
        let gone_name = prefs.rules[1].lua_name();
        assert!(after.contains(&neutralize_lua(&gone_name)));
        assert!(after.contains(&prefs.rules[0].lua_declaration()));
        assert_eq!(now.len(), 1);
        assert!(!now.contains(&gone_name));
        // The state file round-trips as a sorted JSON list.
        let dir =
            std::env::temp_dir().join(format!("gnosix-wm-projected-test-{}", std::process::id()));
        let path = dir.join("gnosix/wm-projected.json");
        let _ = std::fs::remove_dir_all(&dir);
        write_projected_to(&path, &now).unwrap();
        assert_eq!(read_projected_from(&path), now);
        assert!(std::fs::read_to_string(&path).unwrap().starts_with('['));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(state_path_project_has_no_side_effect());
    }

    fn state_path_project_has_no_side_effect() -> bool {
        projected_state_path()
            .map(|p| p.ends_with("gnosix/wm-projected.json"))
            .unwrap_or(true)
    }
}
