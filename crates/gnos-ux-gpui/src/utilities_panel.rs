//! SURF-01B (U01–U03): the Utilities panel, out of the Bar's status icons.
//!
//! A click on the status icons extrudes the panel from the Bar as the
//! maquette's quick-settings envelope: seven 32 px lines (Do not disturb;
//! Wi-Fi, Bluetooth and Sound split into a heading and a switch; Power;
//! Volume and Brightness with -5/+5 steps). Each heading unfolds its list in
//! place (networks, paired devices, microphone, power state and Keep awake).
//! It is pure: the scene gives it the observed state (`UtilitiesModel`) and
//! turns its effects into the typed powers.
//!
//! - A switch shows the observed state only: on, off, or unavailable (no
//!   provider). While a request is out it shows "pending"; a refusal shows
//!   its reason until the next request.
//! - Volume and Brightness show the observed level; each step asks for ±5.
//! - A press outside closes the panel, as does Escape.

use crate::bar_audio_popout::popout_top;
use crate::bar_popout_host::PopoutFrame;
use crate::rail_topology::RailSide;

use gnos_i18n::t;
use gnos_ux_surface::grammar::{ExtrusionMotion, GeometryRect, TemporalResponseMode, revealed};
use std::time::Instant;

/// A surface of `width` x `height` extruded from the Bar beside one of its
/// modules (`anchor`: the module's centre along the Bar), `openness` of the
/// way out: against the Bar, centred on the module, kept inside the output.
/// Shared by Utilities and the OSD (beside the status icons, SURF-01) and
/// the session panel (beside the power button, SURF-02).
pub(crate) fn beside_module(
    side: RailSide,
    viewport: (f32, f32),
    anchor: f32,
    panel_width: f32,
    h: f32,
    openness: f32,
) -> Option<PopoutFrame> {
    let (width, height) = viewport;
    let rail = crate::rail_topology::rail_width();
    let rect = if side.is_horizontal() {
        let area = width - 2.0 * crate::reference_bar::border_thickness();
        let left = (crate::reference_bar::border_thickness()
            + popout_top(
                anchor,
                panel_width,
                area,
                crate::reference_bar::border_thickness(),
            ))
        .clamp(
            crate::reference_bar::border_thickness(),
            (width - crate::reference_bar::border_thickness() - panel_width)
                .max(crate::reference_bar::border_thickness()),
        );
        let top = if side == RailSide::Top {
            rail
        } else {
            height - rail - h
        };
        GeometryRect::try_new(left, top, left + panel_width, top + h, 0.0).ok()?
    } else {
        let area = height - 2.0 * crate::reference_bar::border_thickness();
        let top = (crate::reference_bar::border_thickness()
            + popout_top(anchor, h, area, crate::reference_bar::border_thickness()))
        .clamp(
            crate::reference_bar::border_thickness(),
            (height - crate::reference_bar::border_thickness() - h)
                .max(crate::reference_bar::border_thickness()),
        );
        let x = side.mirror_span(rail, panel_width, width);
        GeometryRect::try_new(x, top, x + panel_width, top + h, 0.0).ok()?
    };
    let rounded = GeometryRect::try_new(
        rect.left(),
        rect.top(),
        rect.right(),
        rect.bottom(),
        crate::reference_bar::border_rounding().min(h / 2.0),
    )
    .ok()?;
    let visible = revealed(rounded, side.edge(), openness)?;
    Some(PopoutFrame {
        rect,
        visible,
        openness,
        hull: crate::bar_popout_host::popout_hull(visible, viewport, side),
        side,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ToggleKind {
    Wifi,
    Bluetooth,
    Microphone,
    DoNotDisturb,
    KeepAwake,
}

impl ToggleKind {
    pub const ALL: [ToggleKind; 5] = [
        ToggleKind::Wifi,
        ToggleKind::Bluetooth,
        ToggleKind::Microphone,
        ToggleKind::DoNotDisturb,
        ToggleKind::KeepAwake,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wifi => t("Wi-Fi"),
            Self::Bluetooth => t("Bluetooth"),
            Self::Microphone => t("Micro"),
            Self::DoNotDisturb => t("Silence"),
            Self::KeepAwake => t("Awake"),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Wifi => "wifi",
            Self::Bluetooth => "bluetooth",
            Self::Microphone => "mic",
            Self::DoNotDisturb => "dnd",
            Self::KeepAwake => "awake",
        }
    }
}

/// One toggle as observed.
#[derive(Clone, Debug, PartialEq)]
pub struct ToggleState {
    pub kind: ToggleKind,
    /// None: no provider to act on.
    pub on: Option<bool>,
    pub pending: bool,
    /// The last refusal or failure, until the next request.
    pub note: Option<String>,
}

/// One brightness target (a display over DDC/CI, or a backlight).
#[derive(Clone, Debug, PartialEq)]
pub struct BrightnessRow {
    pub label: String,
    /// None: not read yet, or unreadable.
    pub percent: Option<u8>,
    pub pending: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct UtilitiesModel {
    pub toggles: Vec<ToggleState>,
    pub brightness: Vec<BrightnessRow>,
    /// Q3: the default output's volume, in percent; None when no output is
    /// observed or its level is unknown.
    pub volume: Option<u8>,
    /// Q3: short observed status lines (network, Bluetooth, power), already
    /// in the user's language, shown under the quick toggles.
    pub status: Vec<String>,
    /// Q3: the observed Wi-Fi networks and Bluetooth devices (already
    /// formatted lines), listed under the status lines.
    pub details: Vec<String>,
    /// Q3: whether the default output is muted; None when no output is
    /// observed.
    pub muted: Option<bool>,
    /// Q3/Q11: the Wi-Fi networks in range, clickable below the panel.
    pub wifi: Vec<WifiChoice>,
    /// Q3: the paired Bluetooth devices, clickable to connect/disconnect.
    pub bluetooth_devices: Vec<BluetoothChoice>,
    /// Q11: the passphrase prompt line (what it asks and the masked dots).
    pub prompt: Option<String>,
    /// Displays are being detected (DDC/CI is slow).
    pub detecting: bool,
}

/// One Wi-Fi network row in Utilities.
#[derive(Clone, Debug, PartialEq)]
pub struct WifiChoice {
    pub label: String,
    pub active: bool,
    pub needs_password: bool,
}

/// One paired Bluetooth device row in Utilities.
#[derive(Clone, Debug, PartialEq)]
pub struct BluetoothChoice {
    pub label: String,
    pub connected: bool,
}

/// What the scene turns into a typed power.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtilitiesEffect {
    Toggle {
        kind: ToggleKind,
        enable: bool,
    },
    Brightness {
        index: usize,
        percent: u8,
    },
    Volume {
        percent: u8,
    },
    /// Connect to this Wi-Fi network without a passphrase.
    WifiConnect(u8),
    /// Ask for this Wi-Fi network's passphrase.
    WifiPassword(u8),
    /// Mute (or unmute) the default output.
    Mute {
        enable: bool,
    },
    /// Connect or disconnect the paired Bluetooth device at this index.
    BluetoothDevice(u8),
}

#[derive(Debug, Default, PartialEq)]
pub struct UtilitiesOutcome {
    pub consumed: bool,
    pub changed: bool,
    pub effects: Vec<UtilitiesEffect>,
}

/// One painted part, in panel coordinates (relative to the hull's top-left;
/// the content stands PAD inside it).
#[derive(Clone, Debug, PartialEq)]
pub enum UtilitiesRow {
    /// A full-row or half-row switch: icon, label, switch track.
    Toggle {
        state: ToggleState,
        label: String,
        icon: &'static str,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// The default output's mute switch (the Sound section's right half).
    Mute {
        on: Option<bool>,
        label: String,
        icon: &'static str,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// A section heading that unfolds its detail in place.
    Section {
        kind: SectionKind,
        label: String,
        icon: &'static str,
        expanded: bool,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// Volume or Brightness: icon, label, minus, value, plus.
    Step {
        level: LevelKind,
        label: String,
        icon: &'static str,
        percent: Option<u8>,
        pending: bool,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// Q11: one Wi-Fi network row (click connects or asks its passphrase).
    Wifi {
        index: usize,
        label: String,
        active: bool,
        needs_password: bool,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// Q3: one paired Bluetooth device row (click toggles its connection).
    Bluetooth {
        index: usize,
        label: String,
        connected: bool,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    Caption {
        text: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelKind {
    Volume,
    Brightness,
}

impl UtilitiesRow {
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        match self {
            Self::Toggle {
                x,
                y,
                width,
                height,
                ..
            }
            | Self::Mute {
                x,
                y,
                width,
                height,
                ..
            }
            | Self::Section {
                x,
                y,
                width,
                height,
                ..
            }
            | Self::Step {
                x,
                y,
                width,
                height,
                ..
            }
            | Self::Caption {
                x,
                y,
                width,
                height,
                ..
            }
            | Self::Wifi {
                x,
                y,
                width,
                height,
                ..
            }
            | Self::Bluetooth {
                x,
                y,
                width,
                height,
                ..
            } => (*x, *y, *width, *height),
        }
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        let (rx, ry, rw, rh) = self.rect();
        x >= rx && x < rx + rw && y >= ry && y < ry + rh
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Toggle(ToggleKind),
    Mute,
    Section(SectionKind),
    StepMinus(LevelKind),
    StepPlus(LevelKind),
    Wifi(usize, bool),
    Bluetooth(usize),
}

/// The step row's minus and plus button rectangles, relative to the row.
const STEP_MINUS_X: f32 = 179.0;
const STEP_PLUS_X: f32 = 271.0;
const STEP_BUTTON: f32 = 32.0;
const STEP_DELTA: i16 = 5;

fn step_button_at(row: &UtilitiesRow, lx: f32, ly: f32) -> Option<bool> {
    // `Some(true)` is plus, `Some(false)` minus.
    let (x, y, w, h) = row.rect();
    if ly < y || ly >= y + h {
        return None;
    }
    let rel = lx - x;
    if (STEP_MINUS_X..STEP_MINUS_X + STEP_BUTTON).contains(&rel) {
        Some(false)
    } else if (STEP_PLUS_X..STEP_PLUS_X + STEP_BUTTON).contains(&rel) {
        Some(true)
    } else {
        let _ = w;
        None
    }
}

pub const CONTENT_WIDTH: f32 = 303.0;
/// The hull is the content plus the maquette's ENVELOPE_PAD on both sides.
pub const PANEL_WIDTH: f32 = CONTENT_WIDTH + 2.0 * ENVELOPE_PAD;
const ENVELOPE_PAD: f32 = 12.0;
const ROW_H: f32 = 32.0;
const ROW_GAP: f32 = 2.0;
const SECTION_W: f32 = 150.5;
const LIST_ROW_H: f32 = 30.0;
const CAPTION_H: f32 = 24.0;
/// How fast the shown height follows the content (per second; about
/// 250 ms to settle), and when it counts as arrived.
const HEIGHT_RATE: f32 = 18.0;
const HEIGHT_EPSILON: f32 = 0.25;

pub struct UtilitiesPanel {
    open: bool,
    motion: ExtrusionMotion,
    /// FOCUS-01D: how deep it may come out while a surface stands with it.
    give_way: Option<f32>,
    /// Centre of the status icons along the rail.
    anchor: Option<f32>,
    side: RailSide,
    viewport: (f32, f32),
    model: UtilitiesModel,
    press: Option<Press>,
    section: Option<SectionKind>,
    /// The content height shown: it follows the rows without jumping.
    shown_height: Option<f32>,
    last_tick: Option<Instant>,
}

impl Default for UtilitiesPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl UtilitiesPanel {
    pub fn new() -> Self {
        Self {
            open: false,
            motion: ExtrusionMotion::closed(),
            give_way: None,
            anchor: None,
            side: RailSide::Left,
            viewport: (0.0, 0.0),
            model: UtilitiesModel::default(),
            press: None,
            section: None,
            shown_height: None,
            last_tick: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn is_visible(&self) -> bool {
        self.motion.is_visible()
    }

    pub fn model(&self) -> &UtilitiesModel {
        &self.model
    }

    /// Placement inputs. Returns whether anything visible changed.
    pub fn place(&mut self, side: RailSide, viewport: (f32, f32), anchor: Option<f32>) -> bool {
        let changed = self.side != side || self.viewport != viewport || self.anchor != anchor;
        self.side = side;
        self.viewport = viewport;
        self.anchor = anchor;
        changed
    }

    /// The observed state.
    pub fn set_model(&mut self, model: UtilitiesModel) -> bool {
        if model == self.model {
            return false;
        }
        self.model = model;
        true
    }

    pub fn toggle_open(&mut self) -> bool {
        if self.open {
            self.close()
        } else {
            self.open = true;
            self.section = None;
            self.motion.set_open(true);
            true
        }
    }

    pub fn close(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.open = false;
        self.press = None;
        self.section = None;
        self.motion.set_open(false);
        true
    }

    pub fn needs_frame(&self) -> bool {
        self.motion.is_open() != self.open
            || self.motion.needs_frame()
            || self
                .shown_height
                .is_some_and(|h| (h - self.height()).abs() > HEIGHT_EPSILON)
    }

    pub fn tick(&mut self, now: Instant, reduced: bool) -> bool {
        let dt = self
            .last_tick
            .map_or(1.0 / 60.0, |p| now.duration_since(p).as_secs_f32())
            .clamp(0.0, 0.1);
        self.last_tick = Some(now);
        self.motion.set_open(self.open);
        let mode = if reduced {
            TemporalResponseMode::Instant
        } else {
            TemporalResponseMode::Full
        };
        let was_hidden = self.motion.phase() <= 0.0;
        if self.motion.step(dt, mode).is_err() {
            self.motion.snap();
        }
        let target = self.height();
        self.shown_height = Some(match self.shown_height {
            // Hidden until now, or reduced motion: the content's height.
            Some(h) if !reduced && !was_hidden => {
                let next = h + (target - h) * (1.0 - (-HEIGHT_RATE * dt).exp());
                if (next - target).abs() <= HEIGHT_EPSILON {
                    target
                } else {
                    next
                }
            }
            _ => target,
        });
        let moving = self.needs_frame();
        if !moving {
            self.last_tick = None;
        }
        moving
    }

    /// The content height (the maquette's quick-settings envelope rows).
    fn height(&self) -> f32 {
        self.layout().1
    }

    fn toggle_state(&self, kind: ToggleKind) -> ToggleState {
        self.model
            .toggles
            .iter()
            .find(|t| t.kind == kind)
            .cloned()
            .unwrap_or(ToggleState {
                kind,
                on: None,
                pending: false,
                note: None,
            })
    }

    fn wifi_ssid(&self) -> Option<String> {
        self.model
            .wifi
            .iter()
            .find(|c| c.active)
            .map(|c| {
                c.label
                    .split("  ")
                    .next()
                    .unwrap_or(c.label.as_str())
                    .to_owned()
            })
            .or_else(|| {
                self.model.status.iter().find_map(|line| {
                    line.strip_prefix("Wi-Fi: ").and_then(|ssid| {
                        (ssid != "not connected" && ssid != "off").then(|| ssid.to_owned())
                    })
                })
            })
    }

    fn power_caption(&self) -> Option<String> {
        self.model
            .status
            .iter()
            .find(|line| line.contains("Power") || line.contains("Battery"))
            .cloned()
    }

    /// The rows and the content height, in panel (hull) coordinates.
    fn layout(&self) -> (Vec<UtilitiesRow>, f32) {
        let mut rows = Vec::new();
        let mut y = ENVELOPE_PAD;
        let x = ENVELOPE_PAD;
        let w = CONTENT_WIDTH;
        let dnd = self.toggle_state(ToggleKind::DoNotDisturb);
        rows.push(UtilitiesRow::Toggle {
            label: t("Do not disturb").to_owned(),
            icon: "moon",
            state: dnd,
            x,
            y,
            width: w,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;

        let wifi = self.toggle_state(ToggleKind::Wifi);
        let wifi_on = wifi.on == Some(true);
        let wifi_icon = if wifi_on { "wifi" } else { "wifi-off" };
        let wifi_label = match self.wifi_ssid() {
            Some(ssid) => format!("Wi-Fi · {ssid}"),
            None => "Wi-Fi".to_owned(),
        };
        let wifi_section_y = y;
        rows.push(UtilitiesRow::Section {
            kind: SectionKind::Wifi,
            label: wifi_label,
            icon: wifi_icon,
            expanded: self.section == Some(SectionKind::Wifi),
            x,
            y: wifi_section_y,
            width: SECTION_W,
            height: ROW_H,
        });
        rows.push(UtilitiesRow::Toggle {
            label: "Wi-Fi".to_owned(),
            icon: wifi_icon,
            state: wifi.clone(),
            x: x + SECTION_W + ROW_GAP,
            y: wifi_section_y,
            width: SECTION_W,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;
        if self.section == Some(SectionKind::Wifi) {
            if !wifi_on {
                rows.push(UtilitiesRow::Caption {
                    text: t("Wi-Fi off").to_owned(),
                    x,
                    y,
                    width: w,
                    height: CAPTION_H,
                });
                y += CAPTION_H + ROW_GAP;
            }
            for (index, choice) in self.model.wifi.iter().enumerate() {
                rows.push(UtilitiesRow::Wifi {
                    index,
                    label: choice.label.clone(),
                    active: choice.active,
                    needs_password: choice.needs_password,
                    x,
                    y,
                    width: w,
                    height: LIST_ROW_H,
                });
                y += LIST_ROW_H + ROW_GAP;
            }
            if let Some(prompt) = &self.model.prompt {
                rows.push(UtilitiesRow::Caption {
                    text: prompt.clone(),
                    x,
                    y,
                    width: w,
                    height: CAPTION_H,
                });
                y += CAPTION_H + ROW_GAP;
            }
        }

        let bt = self.toggle_state(ToggleKind::Bluetooth);
        let bt_on = bt.on == Some(true);
        let bt_icon = if bt_on { "bluetooth" } else { "bluetooth-off" };
        let bt_y = y;
        rows.push(UtilitiesRow::Section {
            kind: SectionKind::Bluetooth,
            label: "Bluetooth".to_owned(),
            icon: bt_icon,
            expanded: self.section == Some(SectionKind::Bluetooth),
            x,
            y: bt_y,
            width: SECTION_W,
            height: ROW_H,
        });
        rows.push(UtilitiesRow::Toggle {
            label: "Bluetooth".to_owned(),
            icon: bt_icon,
            state: bt.clone(),
            x: x + SECTION_W + ROW_GAP,
            y: bt_y,
            width: SECTION_W,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;
        if self.section == Some(SectionKind::Bluetooth) {
            if !bt_on {
                rows.push(UtilitiesRow::Caption {
                    text: t("Bluetooth off").to_owned(),
                    x,
                    y,
                    width: w,
                    height: CAPTION_H,
                });
                y += CAPTION_H + ROW_GAP;
            }
            for (index, device) in self.model.bluetooth_devices.iter().enumerate() {
                rows.push(UtilitiesRow::Bluetooth {
                    index,
                    label: device.label.clone(),
                    connected: device.connected,
                    x,
                    y,
                    width: w,
                    height: LIST_ROW_H,
                });
                y += LIST_ROW_H + ROW_GAP;
            }
        }

        let muted = self.model.muted;
        let sound_icon = if muted == Some(true) {
            "volume-3"
        } else {
            "volume"
        };
        let sound_y = y;
        rows.push(UtilitiesRow::Section {
            kind: SectionKind::Sound,
            label: t("Sound").to_owned(),
            icon: sound_icon,
            expanded: self.section == Some(SectionKind::Sound),
            x,
            y: sound_y,
            width: SECTION_W,
            height: ROW_H,
        });
        rows.push(UtilitiesRow::Mute {
            on: muted,
            label: t("Muted").to_owned(),
            icon: sound_icon,
            x: x + SECTION_W + ROW_GAP,
            y: sound_y,
            width: SECTION_W,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;
        if self.section == Some(SectionKind::Sound) {
            let mic = self.toggle_state(ToggleKind::Microphone);
            rows.push(UtilitiesRow::Toggle {
                label: t("Microphone").to_owned(),
                icon: "microphone",
                state: mic,
                x,
                y,
                width: w,
                height: ROW_H,
            });
            y += ROW_H + ROW_GAP;
        }

        let power_y = y;
        rows.push(UtilitiesRow::Section {
            kind: SectionKind::Power,
            label: t("Power").to_owned(),
            icon: "plug",
            expanded: self.section == Some(SectionKind::Power),
            x,
            y: power_y,
            width: w,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;
        if self.section == Some(SectionKind::Power) {
            if let Some(caption) = self.power_caption() {
                rows.push(UtilitiesRow::Caption {
                    text: caption,
                    x,
                    y,
                    width: w,
                    height: CAPTION_H,
                });
                y += CAPTION_H + ROW_GAP;
            }
            let awake = self.toggle_state(ToggleKind::KeepAwake);
            rows.push(UtilitiesRow::Toggle {
                label: t("Keep awake").to_owned(),
                icon: "moon",
                state: awake,
                x,
                y,
                width: w,
                height: ROW_H,
            });
            y += ROW_H + ROW_GAP;
        }

        let volume = self.model.volume;
        rows.push(UtilitiesRow::Step {
            level: LevelKind::Volume,
            label: t("Volume").to_owned(),
            icon: "volume",
            percent: volume,
            pending: false,
            x,
            y,
            width: w,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;

        let brightness = self.model.brightness.first();
        rows.push(UtilitiesRow::Step {
            level: LevelKind::Brightness,
            label: t("Brightness").to_owned(),
            icon: "sun",
            percent: brightness.and_then(|b| b.percent),
            pending: brightness.is_some_and(|b| b.pending)
                || (self.model.brightness.is_empty() && self.model.detecting),
            x,
            y,
            width: w,
            height: ROW_H,
        });
        y += ROW_H + ROW_GAP;

        let content_height = (y - ROW_GAP - ENVELOPE_PAD).max(0.0);
        (rows, content_height)
    }

    /// The parts, laid out in panel coordinates.
    pub fn rows(&self) -> Vec<UtilitiesRow> {
        self.layout().0
    }

    fn row_at(&self, lx: f32, ly: f32) -> Option<UtilitiesRow> {
        self.rows().into_iter().find(|r| r.contains(lx, ly))
    }

    /// The hull rect of the maquette's quick-settings envelope: PAD around
    /// the content, attached to the rail and kept inside the rail's span
    /// (snapping flush to a corner within 40 px, like `envelopeSpan`).
    fn beside_envelope(
        side: RailSide,
        viewport: (f32, f32),
        anchor: f32,
        width: f32,
        height: f32,
        openness: f32,
    ) -> Option<PopoutFrame> {
        const CORNER: f32 = 18.0;
        const SHOULDER: f32 = 24.0;
        const SNAP: f32 = 40.0;
        let (vw, vh) = viewport;
        let rail = crate::rail_topology::rail_width();
        let span = |len: f32, along_len: f32| -> (f32, f32) {
            let half = along_len / 2.0;
            let lo = CORNER + SHOULDER + half;
            let hi = len - CORNER - SHOULDER - half;
            if lo > hi {
                return (0.0, (len - 8.0).min(along_len));
            }
            if anchor - half < CORNER + SNAP {
                return (0.0, along_len);
            }
            if anchor + half > len - CORNER - SNAP {
                return (len - along_len, len);
            }
            let c = anchor.clamp(lo, hi);
            (c - half, c + half)
        };
        let (x, y) = if side.is_horizontal() {
            let (a, _) = span((vw - 10.0).max(1.0), width);
            let y = match side {
                RailSide::Top => rail,
                _ => vh - rail - height,
            };
            (a, y)
        } else {
            let (a, _) = span((vh - 10.0).max(1.0), height);
            let x = match side {
                RailSide::Left => rail,
                _ => vw - rail - width,
            };
            (x, a)
        };
        let rect = GeometryRect::try_new(x, y, x + width, y + height, 0.0).ok()?;
        let rounded = GeometryRect::try_new(
            x,
            y,
            x + width,
            y + height,
            crate::reference_bar::border_rounding().min(height / 2.0),
        )
        .ok()?;
        let visible = revealed(rounded, side.edge(), openness)?;
        Some(PopoutFrame {
            rect,
            visible,
            openness,
            hull: crate::bar_popout_host::popout_hull(visible, viewport, side),
            side,
        })
    }

    pub fn frame(&self) -> Option<PopoutFrame> {
        let anchor = self.anchor?;
        let content_h = self.shown_height.unwrap_or_else(|| self.height());
        let hull_h = content_h + 2.0 * ENVELOPE_PAD;
        let depth = if self.side.is_horizontal() {
            hull_h
        } else {
            PANEL_WIDTH
        };
        let openness =
            gnos_ux_surface::grammar::within_depth(self.motion.phase(), depth, self.give_way);
        if openness <= 0.0 {
            return None;
        }
        Self::beside_envelope(
            self.side,
            self.viewport,
            anchor,
            PANEL_WIDTH,
            hull_h,
            openness,
        )
    }

    /// FOCUS-01D: the body it has fully out, and the edge it comes out of.
    pub fn body(
        &self,
    ) -> Option<(
        gnos_ux_surface::grammar::GeometryRect,
        gnos_ux_surface::envelope::SurfaceEdge,
    )> {
        let anchor = self.anchor?;
        let hull_h = self.shown_height.unwrap_or_else(|| self.height()) + 2.0 * ENVELOPE_PAD;
        let full =
            Self::beside_envelope(self.side, self.viewport, anchor, PANEL_WIDTH, hull_h, 1.0)?;
        Some((full.rect, self.side.edge()))
    }

    /// FOCUS-01D: how deep it may come out (`None`: fully). Returns whether
    /// that changed.
    pub fn set_give_way(&mut self, limit: Option<f32>) -> bool {
        let changed = self.give_way != limit;
        self.give_way = limit;
        changed
    }

    /// CURSOR-01: what the pointer is over on the panel (`None`: off it): a
    /// switch, a section or a step button it can press.
    pub fn affordance_at(&self, x: f32, y: f32) -> Option<crate::cursor::Affordance> {
        let (lx, ly) = self.local(x, y)?;
        let on = self.row_at(lx, ly);
        Some(match on {
            Some(UtilitiesRow::Toggle { state, .. }) if state.on.is_none() => {
                crate::cursor::Affordance::Disabled
            }
            Some(UtilitiesRow::Mute { on: None, .. }) => crate::cursor::Affordance::Disabled,
            Some(UtilitiesRow::Step { percent: None, .. }) => crate::cursor::Affordance::Disabled,
            Some(
                UtilitiesRow::Toggle { .. }
                | UtilitiesRow::Mute { .. }
                | UtilitiesRow::Section { .. }
                | UtilitiesRow::Wifi { active: false, .. }
                | UtilitiesRow::Bluetooth { .. },
            ) => crate::cursor::Affordance::Press,
            Some(UtilitiesRow::Step { .. }) => crate::cursor::Affordance::Press,
            _ => crate::cursor::Affordance::Inert,
        })
    }

    /// CURSOR-01: a request out (a switch, a brightness).
    pub fn busy(&self) -> bool {
        self.model.toggles.iter().any(|t| t.pending)
            || self.model.brightness.iter().any(|b| b.pending)
    }

    fn local(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let frame = self.frame()?;
        let v = frame.visible;
        (x >= v.left() && x < v.right() && y >= v.top() && y < v.bottom())
            .then(|| (x - frame.rect.left(), y - frame.rect.top()))
    }

    /// A primary press. Outside the panel (and not on the status icons,
    /// which the scene routes first) it closes it.
    pub fn pointer_down(&mut self, x: f32, y: f32) -> UtilitiesOutcome {
        let mut outcome = UtilitiesOutcome::default();
        if !self.open {
            return outcome;
        }
        let Some((lx, ly)) = self.local(x, y) else {
            outcome.changed = self.close();
            return outcome;
        };
        outcome.consumed = true;
        let Some(row) = self.row_at(lx, ly) else {
            return outcome;
        };
        match row {
            UtilitiesRow::Toggle { state, .. } => {
                if state.on.is_some() {
                    self.press = Some(Press::Toggle(state.kind));
                }
            }
            UtilitiesRow::Mute { on, .. } => {
                if on.is_some() {
                    self.press = Some(Press::Mute);
                }
            }
            UtilitiesRow::Section { kind, .. } => {
                self.press = Some(Press::Section(kind));
            }
            UtilitiesRow::Step { level, percent, .. } => {
                if percent.is_some()
                    && let Some(plus) = step_button_at(&row, lx, ly)
                {
                    self.press = Some(if plus {
                        Press::StepPlus(level)
                    } else {
                        Press::StepMinus(level)
                    });
                }
            }
            UtilitiesRow::Wifi {
                index,
                active,
                needs_password,
                ..
            } => {
                if !active {
                    self.press = Some(Press::Wifi(index, needs_password));
                    outcome.changed = true;
                }
            }
            UtilitiesRow::Bluetooth { index, .. } => {
                self.press = Some(Press::Bluetooth(index));
            }
            UtilitiesRow::Caption { .. } => {}
        }
        outcome
    }

    pub fn pointer_moved(&mut self, x: f32, y: f32) -> UtilitiesOutcome {
        let mut outcome = UtilitiesOutcome::default();
        if self.local(x, y).is_some() {
            outcome.consumed = true;
        }
        outcome
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> UtilitiesOutcome {
        let mut outcome = UtilitiesOutcome::default();
        let Some(press) = self.press.take() else {
            outcome.consumed = self.local(x, y).is_some();
            return outcome;
        };
        outcome.consumed = true;
        let here = self
            .local(x, y)
            .and_then(|(lx, ly)| self.row_at(lx, ly).map(|row| (row, lx, ly)));
        match (press, here) {
            (Press::Toggle(kind), Some((UtilitiesRow::Toggle { state, .. }, _, _)))
                if state.kind == kind && !state.pending =>
            {
                if let Some(on) = state.on {
                    outcome
                        .effects
                        .push(UtilitiesEffect::Toggle { kind, enable: !on });
                }
            }
            (Press::Mute, Some((UtilitiesRow::Mute { on: Some(on), .. }, _, _))) => {
                outcome.effects.push(UtilitiesEffect::Mute { enable: !on });
            }
            (Press::Section(kind), Some((UtilitiesRow::Section { kind: hit, .. }, _, _)))
                if hit == kind =>
            {
                self.section = if self.section == Some(kind) {
                    None
                } else {
                    Some(kind)
                };
                outcome.changed = true;
            }
            (
                Press::StepMinus(level),
                Some((
                    row @ UtilitiesRow::Step {
                        level: hit,
                        percent: Some(_),
                        ..
                    },
                    lx,
                    ly,
                )),
            )
            | (
                Press::StepPlus(level),
                Some((
                    row @ UtilitiesRow::Step {
                        level: hit,
                        percent: Some(_),
                        ..
                    },
                    lx,
                    ly,
                )),
            ) if hit == level => {
                let plus = matches!(press, Press::StepPlus(_));
                if step_button_at(&row, lx, ly) == Some(plus)
                    && let UtilitiesRow::Step {
                        percent: Some(observed),
                        ..
                    } = row
                {
                    let delta = if plus { STEP_DELTA } else { -STEP_DELTA };
                    let (min, max) = match level {
                        LevelKind::Volume => (0, 100),
                        LevelKind::Brightness => (5, 100),
                    };
                    let percent = (i16::from(observed) + delta).clamp(min, max) as u8;
                    let effect = match level {
                        LevelKind::Volume => UtilitiesEffect::Volume { percent },
                        LevelKind::Brightness => UtilitiesEffect::Brightness { index: 0, percent },
                    };
                    outcome.effects.push(effect);
                }
            }
            (Press::Bluetooth(index), Some((UtilitiesRow::Bluetooth { index: hit, .. }, _, _)))
                if hit == index =>
            {
                outcome
                    .effects
                    .push(UtilitiesEffect::BluetoothDevice(index as u8));
            }
            (
                Press::Wifi(index, needs_password),
                Some((
                    UtilitiesRow::Wifi {
                        index: hit,
                        active: false,
                        ..
                    },
                    _,
                    _,
                )),
            ) if hit == index => {
                let effect = if needs_password {
                    UtilitiesEffect::WifiPassword(index as u8)
                } else {
                    UtilitiesEffect::WifiConnect(index as u8)
                };
                outcome.effects.push(effect);
            }
            _ => {}
        }
        outcome
    }

    pub fn escape(&mut self) -> bool {
        self.close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: (f32, f32) = (1280.0, 800.0);

    fn model() -> UtilitiesModel {
        UtilitiesModel {
            toggles: ToggleKind::ALL
                .iter()
                .map(|&kind| ToggleState {
                    kind,
                    on: if kind == ToggleKind::Bluetooth {
                        None
                    } else {
                        Some(true)
                    },
                    pending: kind == ToggleKind::KeepAwake,
                    note: None,
                })
                .collect(),
            brightness: vec![BrightnessRow {
                label: "Display 0".to_owned(),
                percent: Some(70),
                pending: false,
            }],
            volume: Some(62),
            muted: Some(false),
            status: vec!["Power profile: performance".to_owned()],
            details: Vec::new(),
            wifi: vec![WifiChoice {
                label: "gnu6-lab  67 %".to_owned(),
                active: true,
                needs_password: false,
            }],
            bluetooth_devices: vec![BluetoothChoice {
                label: "Keyboard K850".to_owned(),
                connected: true,
            }],
            prompt: None,
            detecting: false,
        }
    }

    fn open_panel() -> UtilitiesPanel {
        let mut p = UtilitiesPanel::new();
        p.place(RailSide::Left, VIEWPORT, Some(700.0));
        p.set_model(model());
        p.toggle_open();
        p.tick(Instant::now(), true);
        p
    }

    fn centre(p: &UtilitiesPanel, pick: impl Fn(&UtilitiesRow) -> bool) -> (f32, f32) {
        let f = p.frame().unwrap();
        let r = p.rows().into_iter().find(|r| pick(r)).unwrap();
        let (x, y, w, h) = r.rect();
        (f.rect.left() + x + w / 2.0, f.rect.top() + y + h / 2.0)
    }

    fn click(p: &mut UtilitiesPanel, x: f32, y: f32) -> UtilitiesOutcome {
        p.pointer_down(x, y);
        p.pointer_up(x, y)
    }

    #[test]
    fn the_envelope_is_the_maquettes_303_by_236_beside_the_status_icons() {
        let mut p = open_panel();
        let frame = p.frame().expect("open frame");
        // Hull = content + 12 px pad; snapped flush to the bottom corner:
        // x 60..387, y 530..790 on 1280x800.
        assert_eq!(frame.side, RailSide::Left);
        assert_eq!((frame.rect.left(), frame.rect.top()), (60.0, 530.0));
        assert_eq!((frame.rect.width(), frame.rect.height()), (327.0, 260.0));
        let rows = p.rows();
        // 7 lines of 32 px separated by 2 px; the Wi-Fi, Bluetooth and Sound
        // lines are split into a heading and a switch (10 rows).
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[0].rect(), (12.0, 12.0, 303.0, 32.0));
        assert_eq!(rows[1].rect(), (12.0, 46.0, 150.5, 32.0));
        assert_eq!(rows[2].rect(), (164.5, 46.0, 150.5, 32.0));
        assert_eq!(rows[9].rect(), (12.0, 216.0, 303.0, 32.0));
        assert_eq!(p.height(), 236.0);
        // Closing removes it; reduced motion snaps.
        p.close();
        p.tick(Instant::now(), true);
        assert!(p.frame().is_none());
        p.toggle_open();
        p.tick(Instant::now(), true);
        assert!(p.frame().is_some());
    }

    #[test]
    fn it_extrudes_on_any_rail_side_inside_the_viewport() {
        for side in [
            RailSide::Top,
            RailSide::Bottom,
            RailSide::Left,
            RailSide::Right,
        ] {
            let mut p = UtilitiesPanel::new();
            p.place(side, VIEWPORT, Some(400.0));
            p.set_model(model());
            p.toggle_open();
            p.tick(Instant::now(), true);
            let f = p.frame().expect("frame on every side");
            assert!(f.rect.left() >= 0.0 && f.rect.top() >= 0.0);
            assert!(f.rect.right() <= VIEWPORT.0 && f.rect.bottom() <= VIEWPORT.1);
            assert_eq!(f.rect.width(), PANEL_WIDTH);
            assert_eq!(f.rect.height(), 260.0);
        }
    }

    #[test]
    fn sections_unfold_in_place_and_grow_the_envelope() {
        let mut p = open_panel();
        let (x, y) = centre(&p, |r| {
            matches!(
                r,
                UtilitiesRow::Section {
                    kind: SectionKind::Wifi,
                    ..
                }
            )
        });
        let before = p.height();
        let out = click(&mut p, x, y);
        assert!(out.changed && out.consumed);
        assert!(p.height() > before, "the Wi-Fi list unfolds under its row");
        assert!(
            p.rows()
                .iter()
                .any(|r| matches!(r, UtilitiesRow::Wifi { .. }))
        );
        assert!(p.rows().iter().any(|r| matches!(
            r,
            UtilitiesRow::Section {
                kind: SectionKind::Wifi,
                expanded: true,
                ..
            }
        )));
        let out = click(&mut p, x, y);
        assert!(out.changed);
        assert_eq!(p.height(), before);
        assert!(
            !p.rows()
                .iter()
                .any(|r| matches!(r, UtilitiesRow::Wifi { .. }))
        );
    }

    #[test]
    fn toggles_ask_for_the_other_state_and_never_when_pending_or_unavailable() {
        let mut p = open_panel();
        let (x, y) = centre(
            &p,
            |r| matches!(r, UtilitiesRow::Toggle { state, .. } if state.kind == ToggleKind::DoNotDisturb),
        );
        let out = click(&mut p, x, y);
        assert_eq!(
            out.effects,
            vec![UtilitiesEffect::Toggle {
                kind: ToggleKind::DoNotDisturb,
                enable: false
            }]
        );
        // Bluetooth is unavailable (on: None): no effect.
        let (x, y) = centre(
            &p,
            |r| matches!(r, UtilitiesRow::Toggle { state, .. } if state.kind == ToggleKind::Bluetooth),
        );
        let out = click(&mut p, x, y);
        assert!(out.effects.is_empty());
        // Keep awake is pending: no effect.
        p.section = Some(SectionKind::Power);
        let (x, y) = centre(
            &p,
            |r| matches!(r, UtilitiesRow::Toggle { state, .. } if state.kind == ToggleKind::KeepAwake),
        );
        let out = click(&mut p, x, y);
        assert!(out.effects.is_empty());
    }

    #[test]
    fn the_mute_switch_toggles_the_output() {
        let mut p = open_panel();
        let (x, y) = centre(&p, |r| matches!(r, UtilitiesRow::Mute { .. }));
        let out = click(&mut p, x, y);
        assert_eq!(out.effects, vec![UtilitiesEffect::Mute { enable: true }]);
    }

    #[test]
    fn volume_and_brightness_step_by_five_and_clamp() {
        let mut p = open_panel();
        let f = p.frame().unwrap();
        let step_row = p
            .rows()
            .into_iter()
            .find(|r| {
                matches!(
                    r,
                    UtilitiesRow::Step {
                        level: LevelKind::Volume,
                        ..
                    }
                )
            })
            .unwrap();
        let (rx, ry, _, _) = step_row.rect();
        let y = f.rect.top() + ry + 16.0;
        let minus = f.rect.left() + rx + STEP_MINUS_X + 16.0;
        let plus = f.rect.left() + rx + STEP_PLUS_X + 16.0;
        assert_eq!(
            click(&mut p, minus, y).effects,
            vec![UtilitiesEffect::Volume { percent: 57 }]
        );
        assert_eq!(
            click(&mut p, plus, y).effects,
            vec![UtilitiesEffect::Volume { percent: 67 }]
        );
        // Brightness steps the first display (observed 70 here).
        let (bx, by) = centre(&p, |r| {
            matches!(
                r,
                UtilitiesRow::Step {
                    level: LevelKind::Brightness,
                    ..
                }
            )
        });
        let row = p
            .rows()
            .into_iter()
            .find(|r| {
                matches!(
                    r,
                    UtilitiesRow::Step {
                        level: LevelKind::Brightness,
                        ..
                    }
                )
            })
            .unwrap();
        let (rx, ry, _, _) = row.rect();
        let _ = (bx, by);
        let plus = f.rect.left() + rx + STEP_PLUS_X + 16.0;
        let y = f.rect.top() + ry + 16.0;
        assert_eq!(
            click(&mut p, plus, y).effects,
            vec![UtilitiesEffect::Brightness {
                index: 0,
                percent: 75
            }]
        );
    }

    #[test]
    fn bluetooth_rows_click_to_connect_or_disconnect() {
        let mut p = open_panel();
        p.model
            .toggles
            .iter_mut()
            .find(|t| t.kind == ToggleKind::Bluetooth)
            .unwrap()
            .on = Some(true);
        p.section = Some(SectionKind::Bluetooth);
        let (x, y) = centre(&p, |r| matches!(r, UtilitiesRow::Bluetooth { .. }));
        let out = click(&mut p, x, y);
        assert_eq!(out.effects, vec![UtilitiesEffect::BluetoothDevice(0)]);
    }

    #[test]
    fn wifi_rows_click_for_connect_or_passphrase_and_the_prompt_shows() {
        let mut p = open_panel();
        p.section = Some(SectionKind::Wifi);
        // The active network is inert.
        let (x, y) = centre(&p, |r| matches!(r, UtilitiesRow::Wifi { active: true, .. }));
        assert!(click(&mut p, x, y).effects.is_empty());
        p.model.wifi.push(WifiChoice {
            label: "Cafe".to_owned(),
            active: false,
            needs_password: true,
        });
        let (x, y) = centre(&p, |r| matches!(r, UtilitiesRow::Wifi { index: 1, .. }));
        assert_eq!(
            click(&mut p, x, y).effects,
            vec![UtilitiesEffect::WifiPassword(1)]
        );
        p.model.prompt = Some("Password: ••••".to_owned());
        assert!(
            p.rows().iter().any(
                |r| matches!(r, UtilitiesRow::Caption { text, .. } if text.contains("Password"))
            )
        );
    }

    #[test]
    fn power_and_sound_sections_expose_keep_awake_and_microphone() {
        let mut p = open_panel();
        p.section = Some(SectionKind::Power);
        assert!(p.rows().iter().any(|r| matches!(r, UtilitiesRow::Toggle { state, .. } if state.kind == ToggleKind::KeepAwake)));
        assert!(
            p.rows()
                .iter()
                .any(|r| matches!(r, UtilitiesRow::Caption { text, .. } if text.contains("Power")))
        );
        p.section = Some(SectionKind::Sound);
        let (x, y) = centre(
            &p,
            |r| matches!(r, UtilitiesRow::Toggle { state, .. } if state.kind == ToggleKind::Microphone),
        );
        let out = click(&mut p, x, y);
        assert_eq!(
            out.effects,
            vec![UtilitiesEffect::Toggle {
                kind: ToggleKind::Microphone,
                enable: false
            }]
        );
    }

    #[test]
    fn a_press_outside_or_escape_closes_it() {
        let mut p = open_panel();
        let out = p.pointer_down(900.0, 300.0);
        assert!(out.changed);
        assert!(!p.is_open());
        p.toggle_open();
        p.tick(Instant::now(), true);
        assert!(p.is_open());
        assert!(p.escape());
        assert!(!p.is_open());
        assert!(!p.escape());
    }
}
