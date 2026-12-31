//! SURF-01B: the Utilities panel in the scene.
//!
//! The panel (`utilities_panel`) is pure; here it gets the observed state
//! and its effects become the typed powers of SURF-01A:
//! - Wi-Fi and Bluetooth: `gnos-network` / `gnos-bluetooth` requests on the
//!   system bus, revalidated against the snapshot the request was made from.
//! - Microphone: AUDIO-01's `ToggleInputMute`, through the scene's audio
//!   dispatch.
//! - Do not disturb: the notification service's command (UXE-02C).
//! - Keep awake: a logind idle inhibitor the scene holds; dropping it
//!   releases the lock.
//! - Brightness: DDC/CI displays and backlights (`gnos-utilities`), read when
//!   the panel opens, set on a slider's release, read again after.
//!
//! Every request is receipted (`GNOS_UX_UTILITIES_REQUEST`); a toggle stays
//! "pending" until the observed state changes or the request is refused, or
//! for at most `PENDING`.

use super::*;
use crate::utilities_panel::{
    BrightnessRow, ToggleKind, ToggleState, UtilitiesEffect, UtilitiesModel, UtilitiesOutcome,
};
use std::collections::BTreeMap;

const PENDING: Duration = Duration::from_secs(5);
/// SURF-01E: how often the brightness is read again while Utilities is open.
const REFRESH_EVERY: Duration = Duration::from_secs(4);

/// One brightness target.
#[derive(Clone, Debug)]
pub(super) enum BrightnessTarget {
    Display(gnos_utilities::DisplayRef),
    Backlight(gnos_utilities::Backlight),
}

#[derive(Clone, Debug)]
pub(super) struct BrightnessEntry {
    target: BrightnessTarget,
    level: Option<gnos_utilities::BrightnessLevel>,
    pending: bool,
}

impl BrightnessEntry {
    /// SURF-01E: what identifies the target between two reads.
    fn key(&self) -> String {
        match &self.target {
            BrightnessTarget::Display(d) => format!("bus{}", d.bus),
            BrightnessTarget::Backlight(b) => b.name.clone(),
        }
    }

    fn label(&self) -> String {
        match &self.target {
            BrightnessTarget::Display(d) => d.model.clone(),
            BrightnessTarget::Backlight(b) => b.name.clone(),
        }
    }
}

/// DISPLAY-02: how often, and for how long (20 × 50 ms), a change is read
/// back until Hyprland shows it.
const DISPLAY_SETTLE_READS: usize = 20;
const DISPLAY_SETTLE_INTERVAL: Duration = Duration::from_millis(50);

pub(super) struct WifiPrompt {
    pub(super) network: gnos_network::WifiNetwork,
    pub(super) text: String,
}

/// The scene's Utilities state beside the pure panel.
#[derive(Default)]
pub(super) struct UtilitiesState {
    pub(super) pending: BTreeMap<ToggleKind, (bool, Instant)>,
    pub(super) notes: BTreeMap<ToggleKind, String>,
    pub(super) inhibitor: Option<gnos_utilities::IdleInhibitor>,
    pub(super) brightness: Vec<BrightnessEntry>,
    pub(super) detecting: bool,
    pub(super) detected_at: Option<Instant>,
    /// SURF-01E: the known targets' levels being read again, and whether a
    /// read is scheduled while Utilities stays open.
    pub(super) refreshing: bool,
    pub(super) refresh_scheduled: bool,
    /// SETTINGS-02C: the Wi-Fi networks in range, and when they were read.
    pub(super) wifi: Vec<gnos_network::WifiNetwork>,
    pub(super) wifi_reading: bool,
    pub(super) wifi_read_at: Option<Instant>,
    /// LOCK-01: the lock screen's settings, read when their page opens and
    /// after each change.
    pub(super) lock: Option<gnos_lock::LockConfig>,
    /// DISPLAY-01: the outputs as last read; a change being applied; and,
    /// until it is kept, the outputs as they were and when they go back.
    pub(super) displays: Vec<gnos_utilities::DisplayOutput>,
    pub(super) display_busy: bool,
    pub(super) display_revert: Option<(Vec<gnos_utilities::DisplaySpec>, Instant)>,
    /// DISPLAY-02: "Keep" came while a change was being applied; the
    /// layout is kept once it is.
    pub(super) display_keep_pending: bool,
    /// SETTINGS-03B: the notification preferences, and whether the running
    /// service has been given them.
    pub(super) notification_prefs: Option<gnos_notifications::prefs::NotificationPrefs>,
    pub(super) notification_prefs_sent: bool,
    /// SETTINGS-02C: a passphrase being typed (never logged, never kept
    /// after it is sent).
    pub(super) prompt: Option<WifiPrompt>,
    /// ADR-009: the focus-frame colour being typed as a token or `#rrggbb`.
    pub(super) wm_colour_prompt: Option<(crate::wm_options::FrameField, String)>,
    /// ADR-025: the Contrôles text field being typed.
    pub(super) shortcut_text_prompt: Option<(crate::settings_pages::ShortcutTextField, String)>,
    pub(super) reported: Option<String>,
    /// GNOSIX-INPUT-02: the keyboard layout as Settings last read it.
    #[cfg(feature = "r12-production-client")]
    pub(super) keyboard: super::keyboard_settings::KeyboardState,
    /// ADR-003: the reduced-motion preference as Settings last read it.
    #[cfg(feature = "r12-production-client")]
    pub(super) motion: super::motion_settings::MotionState,
}

/// Run a future on a private current-thread runtime (zbus here runs on
/// tokio), off the UI thread.
fn block_on<F: std::future::Future>(future: F) -> Option<F::Output> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()
        .map(|rt| rt.block_on(future))
}

pub(super) fn backlight_root() -> std::path::PathBuf {
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("GNOS_UX_BACKLIGHT_ROOT") {
        return root.into();
    }
    "/sys/class/backlight".into()
}

impl SceneHost {
    /// The toggles as observed now.
    fn utilities_toggles(&self) -> Vec<ToggleState> {
        let network = self.product_runtime.network();
        let bluetooth = self.product_runtime.bluetooth();
        let audio =
            crate::bar_audio_popout::AudioPopoutModel::from_snapshot(self.product_runtime.audio());
        let prefs = crate::surface_prefs::current();
        ToggleKind::ALL
            .iter()
            .filter(|kind| prefs.tile_shown(kind.slug()))
            .map(|&kind| {
                let on = match kind {
                    ToggleKind::Wifi => network.globals.as_ref().map(|g| g.wireless_enabled),
                    ToggleKind::Bluetooth => bluetooth.adapters.values().next().map(|a| a.powered),
                    ToggleKind::Microphone => audio.input.map(|i| !i.muted),
                    ToggleKind::DoNotDisturb => Some(self.notification_centre.do_not_disturb()),
                    ToggleKind::KeepAwake => Some(self.utilities_state.inhibitor.is_some()),
                };
                ToggleState {
                    kind,
                    on,
                    pending: self.utilities_state.pending.contains_key(&kind),
                    note: self.utilities_state.notes.get(&kind).cloned(),
                }
            })
            .collect()
    }

    /// Q3: one short observed line per subsystem under the quick toggles.
    fn utilities_status_lines(&self) -> Vec<String> {
        use gnos_i18n::{t, tf};
        let network = self.product_runtime.network();
        let bluetooth = self.product_runtime.bluetooth();
        let power = self.product_runtime.power();
        let network_line = if network.provider != gnos_network::NetworkProviderState::Available {
            t("Network status unavailable").to_owned()
        } else {
            let user = |d: &&gnos_network::NetworkDeviceSnapshot| d.relevance.is_user_facing();
            let wired = network.devices.values().filter(user).any(|d| {
                d.kind == gnos_network::NetworkDeviceKind::Ethernet && d.state.is_connected()
            });
            let wifi_enabled = network.globals.as_ref().is_some_and(|g| g.wireless_enabled);
            if wired {
                t("Network: Ethernet").to_owned()
            } else if wifi_enabled {
                let ssid = network
                    .devices
                    .values()
                    .filter(user)
                    .filter(|d| {
                        d.kind == gnos_network::NetworkDeviceKind::Wifi && d.state.is_connected()
                    })
                    .filter_map(|d| d.wifi.as_ref().map(|w| w.ssid.clone()))
                    .next();
                match ssid {
                    Some(ssid) => tf("Wi-Fi: {ssid}", &[("ssid", &ssid)]),
                    None => t("Wi-Fi: not connected").to_owned(),
                }
            } else {
                t("Wi-Fi: off").to_owned()
            }
        };
        let bluetooth_line =
            if bluetooth.provider != gnos_bluetooth::BluetoothProviderState::Available {
                t("Bluetooth status unavailable").to_owned()
            } else if !bluetooth.adapters.values().any(|a| a.powered) {
                t("Bluetooth: off").to_owned()
            } else {
                let connected: Vec<String> = bluetooth
                    .devices
                    .values()
                    .filter(|d| d.connected)
                    .map(|d| {
                        d.alias
                            .clone()
                            .unwrap_or_else(|| t("Unnamed device").to_owned())
                    })
                    .collect();
                if connected.is_empty() {
                    t("Bluetooth: no device connected").to_owned()
                } else {
                    tf(
                        "Bluetooth: {devices}",
                        &[("devices", &connected.join(", "))],
                    )
                }
            };
        let power_line = match power {
            gnos_power::PowerSnapshot::Battery {
                percentage,
                charging,
                on_battery,
            } => {
                let percent = percentage.as_percent().round() as u32;
                let state = if on_battery {
                    t("On battery")
                } else if percent == 100 {
                    t("Fully charged!")
                } else if charging {
                    t("Charging")
                } else {
                    t("Plugged in, not charging")
                };
                format!(
                    "{} · {}",
                    tf(
                        "Remaining: {percent}%",
                        &[("percent", &percent.to_string())]
                    ),
                    state
                )
            }
            gnos_power::PowerSnapshot::Profile(profile) => tf(
                "Power profile: {profile}",
                &[("profile", gnos_power::profile_name(profile))],
            ),
            gnos_power::PowerSnapshot::NoBatteryProfileUnavailable
            | gnos_power::PowerSnapshot::BatteryStateUnsupported
            | gnos_power::PowerSnapshot::Unavailable => t("Power status unavailable").to_owned(),
        };
        vec![network_line, bluetooth_line, power_line]
    }

    /// Q3: the Wi-Fi networks and Bluetooth devices the popouts showed,
    /// compact lines under the status lines (at most five each).
    fn utilities_detail_lines(&self) -> Vec<String> {
        use gnos_i18n::t;
        let mut out = Vec::new();
        let network = self.product_runtime.network();
        if network.provider == gnos_network::NetworkProviderState::Available {
            let mut networks: Vec<(bool, u8, &str)> = network
                .devices
                .values()
                .filter(|d| {
                    d.kind == gnos_network::NetworkDeviceKind::Wifi && d.relevance.is_user_facing()
                })
                .filter_map(|d| {
                    d.wifi
                        .as_ref()
                        .map(|w| (d.state.is_connected(), w.strength, w.ssid.as_str()))
                })
                .collect();
            networks.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(b.2)));
            for (connected, _, ssid) in networks.into_iter().take(5) {
                if connected {
                    out.push(format!("· {ssid} ({})", t("Connected")));
                } else {
                    out.push(format!("· {ssid}"));
                }
            }
        }
        let bluetooth = self.product_runtime.bluetooth();
        if bluetooth.provider == gnos_bluetooth::BluetoothProviderState::Available
            && bluetooth.adapters.values().any(|a| a.powered)
        {
            let mut devices: Vec<(bool, bool, String)> = bluetooth
                .devices
                .values()
                .map(|d| {
                    (
                        d.connected,
                        d.paired,
                        d.alias
                            .clone()
                            .unwrap_or_else(|| t("Unnamed device").to_owned()),
                    )
                })
                .collect();
            devices.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
            for (connected, _, name) in devices.into_iter().take(5) {
                if connected {
                    out.push(format!("· {name} ({})", t("Connected")));
                } else {
                    out.push(format!("· {name}"));
                }
            }
        }
        out
    }

    /// The centre of the status icons along the Bar at rest on `side`.
    pub(super) fn status_icons_anchor(&self, side: crate::rail_topology::RailSide) -> Option<f32> {
        self.module_anchor(side, crate::reference_bar::IdleBarEntry::StatusIcons)
    }

    /// SURF-01C: a backlight read by the OSD's watch; Utilities' slider
    /// follows it (unless a request of its own is out). Returns whether it
    /// changed.
    pub(super) fn utilities_observed_backlight(
        &mut self,
        backlight: &gnos_utilities::Backlight,
    ) -> bool {
        let mut changed = false;
        for entry in &mut self.utilities_state.brightness {
            if let BrightnessTarget::Backlight(b) = &entry.target
                && b.name == backlight.name
                && !entry.pending
                && entry.level != Some(backlight.level)
            {
                entry.level = Some(backlight.level);
                changed = true;
            }
        }
        changed
    }

    /// Place the panel beside the status icons and give it the observed
    /// state; settle pending toggles whose state arrived.
    pub(super) fn sync_utilities(
        &mut self,
        side: crate::rail_topology::RailSide,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) {
        let anchor = self.status_icons_anchor(side);
        if self.utilities.is_open() {
            self.settings_read_wifi(cx);
        }
        let mut changed = self.utilities.place(side, viewport, anchor);
        let toggles = self.utilities_toggles();
        // A pending toggle settles when its state is observed, or times out.
        let mut settled = Vec::new();
        for (kind, (wanted, since)) in &self.utilities_state.pending {
            let observed = toggles.iter().find(|t| t.kind == *kind).and_then(|t| t.on);
            if observed == Some(*wanted) {
                settled.push((*kind, None));
            } else if since.elapsed() > PENDING {
                settled.push((*kind, Some("No change".to_owned())));
            }
        }
        for (kind, note) in settled {
            self.utilities_state.pending.remove(&kind);
            if let Some(note) = note {
                self.utilities_state.notes.insert(kind, note);
            }
            println!(
                "GNOS_UX_UTILITIES_REQUEST power={} state=settled note={}",
                kind.slug(),
                self.utilities_state
                    .notes
                    .get(&kind)
                    .map_or("-", |n| n.as_str())
            );
        }
        let audio =
            crate::bar_audio_popout::AudioPopoutModel::from_snapshot(self.product_runtime.audio());
        let wifi = self
            .utilities_state
            .wifi
            .iter()
            .take(5)
            .map(|network| crate::utilities_panel::WifiChoice {
                label: format!("{}  {} %", network.ssid, network.strength),
                active: network.active,
                needs_password: !network.active && !network.can_connect_without_passphrase(),
            })
            .collect();
        let bluetooth_devices = self
            .paired_bluetooth()
            .into_iter()
            .take(5)
            .map(|device| crate::utilities_panel::BluetoothChoice {
                label: device
                    .alias
                    .clone()
                    .unwrap_or_else(|| gnos_i18n::t("Unnamed device").to_owned()),
                connected: device.connected,
            })
            .collect();
        let prompt = self.utilities_state.prompt.as_ref().map(|p| {
            format!(
                "{}: {}|",
                gnos_i18n::tf("Password for {network}", &[("network", &p.network.ssid)]),
                "•".repeat(p.text.chars().count())
            )
        });
        let model = UtilitiesModel {
            wifi,
            bluetooth_devices,
            prompt,
            muted: audio.output.map(|output| output.muted),
            toggles: self.utilities_toggles(),
            brightness: self
                .utilities_state
                .brightness
                .iter()
                .map(|e| BrightnessRow {
                    label: e.label(),
                    percent: e.level.map(|l| l.percent()),
                    pending: e.pending,
                })
                .collect(),
            volume: audio
                .output
                .and_then(|output| output.level)
                .map(|level| (level.clamp(0.0, 1.0) * 100.0).round() as u8),
            status: self.utilities_status_lines(),
            details: self.utilities_detail_lines(),
            detecting: self.utilities_state.detecting,
        };
        changed |= self.utilities.set_model(model);
        if changed {
            self.report_utilities("changed");
            // New rows: the panel's height follows them.
            if self.utilities.needs_frame() {
                self.start_motion_driver(cx);
            }
            cx.notify();
        }
    }

    /// `GNOS_UX_UTILITIES`: the panel, its toggles and its sliders.
    pub(super) fn report_utilities(&mut self, state: &str) {
        let model = self.utilities.model();
        let toggles = model
            .toggles
            .iter()
            .map(|t| {
                format!(
                    "{{{} on={} pending={} note={}}}",
                    t.kind.slug(),
                    t.on.map_or("none".to_owned(), |b| b.to_string()),
                    t.pending,
                    t.note.as_deref().unwrap_or("-").replace(' ', "_")
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        let brightness = model
            .brightness
            .iter()
            .map(|b| {
                format!(
                    "{{{} percent={} pending={}}}",
                    b.label.replace(' ', "_"),
                    b.percent.map_or("none".to_owned(), |p| p.to_string()),
                    b.pending
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        let rect = self.utilities.frame().map_or("None".to_owned(), |f| {
            format!(
                "[{:.1},{:.1},{:.1},{:.1}] openness={:.3} hull={}",
                f.rect.left(),
                f.rect.top(),
                f.rect.width(),
                f.rect.height(),
                f.openness,
                f.hull.is_some()
            )
        });
        let controls = self
            .utilities
            .frame()
            .map(|f| {
                self.utilities
                    .rows()
                    .into_iter()
                    .filter_map(|r| {
                        let (x, y, w, h) = r.rect();
                        let name = match &r {
                            crate::utilities_panel::UtilitiesRow::Toggle { state, .. } => {
                                state.kind.slug().to_owned()
                            }
                            crate::utilities_panel::UtilitiesRow::Step { level, .. } => match level
                            {
                                crate::utilities_panel::LevelKind::Volume => "volume".to_owned(),
                                crate::utilities_panel::LevelKind::Brightness => {
                                    "brightness".to_owned()
                                }
                            },
                            _ => return None,
                        };
                        Some(format!(
                            "{name}@[{:.1},{:.1},{:.1},{:.1}]",
                            f.rect.left() + x,
                            f.rect.top() + y,
                            w,
                            h
                        ))
                    })
                    .collect::<Vec<_>>()
                    .join(";")
            })
            .unwrap_or_default();
        let line = format!(
            "GNOS_UX_UTILITIES state={state} open={} rect={rect} detecting={} toggles=[{toggles}] brightness=[{brightness}] controls=[{controls}]",
            self.utilities.is_open(),
            model.detecting
        );
        if state != "changed" || self.utilities_state.reported.as_deref() != Some(line.as_str()) {
            println!("{line}");
            self.utilities_state.reported = Some(line);
        }
    }

    /// A click on the status icons: open or close the panel.
    /// A click on the status icons: through the shell's attention
    /// (FOCUS-01), which opens it once whatever is out has gone in.
    pub(super) fn toggle_utilities(&mut self, cx: &mut Context<Self>) {
        self.attention_toggle(crate::attention::Attendant::Utilities, cx);
    }

    /// The panel out or in, as the shell's attention decided.
    pub(super) fn utilities_set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.utilities.is_open() == open {
            return;
        }
        let opening = open;
        self.utilities.toggle_open();
        if opening {
            // The OSD gives way (the other surfaces already have).
            self.settings_read_wifi(cx);
            if self.bar_osd.close() {
                self.report_osd("closing");
            }
            self.utilities_state.notes.clear();
            // SURF-01E: the true brightness. A full detection (slow: it
            // scans the buses) at most every 30 s; otherwise the known
            // targets are read again, and again while the panel stays.
            if self
                .utilities_state
                .detected_at
                .is_some_and(|t| t.elapsed() < Duration::from_secs(30))
            {
                self.refresh_brightness(cx);
            } else {
                self.detect_brightness(cx);
            }
            self.schedule_brightness_refresh(cx);
        }
        self.report_utilities(if opening { "opened" } else { "closing" });
        self.start_motion_driver(cx);
        cx.notify();
    }

    /// Read the displays and backlights (slow: off the UI thread).
    fn detect_brightness(&mut self, cx: &mut Context<Self>) {
        if self.utilities_state.detecting
            || self
                .utilities_state
                .detected_at
                .is_some_and(|t| t.elapsed() < Duration::from_secs(30))
        {
            return;
        }
        self.utilities_state.detecting = true;
        let root = backlight_root();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let mut entries = Vec::new();
                    for b in gnos_utilities::read_backlights(&root) {
                        entries.push(BrightnessEntry {
                            level: Some(b.level),
                            target: BrightnessTarget::Backlight(b),
                            pending: false,
                        });
                    }
                    if let Ok(displays) = gnos_utilities::detect_displays() {
                        for d in displays {
                            let level = gnos_utilities::read_display(&d).ok();
                            entries.push(BrightnessEntry {
                                target: BrightnessTarget::Display(d),
                                level,
                                pending: false,
                            });
                        }
                    }
                    entries
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                println!(
                    "GNOS_UX_UTILITIES_BRIGHTNESS state=detected targets={}",
                    found.len()
                );
                view.utilities_state.brightness = found;
                view.utilities_state.detecting = false;
                view.utilities_state.detected_at = Some(Instant::now());
                cx.notify();
            });
        })
        .detach();
    }

    /// SURF-01E: read the known targets' levels again (off the UI thread),
    /// so a change made by another program or the display's own buttons
    /// shows. A target with a change of ours in flight keeps its value.
    fn refresh_brightness(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.utilities_state;
        if state.detecting || state.refreshing || state.brightness.is_empty() {
            return;
        }
        state.refreshing = true;
        let targets: Vec<(String, BrightnessTarget)> = state
            .brightness
            .iter()
            .map(|e| (e.key(), e.target.clone()))
            .collect();
        let root = backlight_root();
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    let backlights = gnos_utilities::read_backlights(&root);
                    targets
                        .into_iter()
                        .map(|(key, target)| {
                            let level = match &target {
                                BrightnessTarget::Display(d) => gnos_utilities::read_display(d).ok(),
                                BrightnessTarget::Backlight(b) => backlights
                                    .iter()
                                    .find(|x| x.name == b.name)
                                    .map(|x| x.level),
                            };
                            (key, level)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let state = &mut view.utilities_state;
                state.refreshing = false;
                let mut changed = 0;
                let mut gone = 0;
                for (key, level) in read {
                    let Some(entry) = state.brightness.iter_mut().find(|e| e.key() == key) else {
                        continue;
                    };
                    match level {
                        Some(level) if !entry.pending && entry.level != Some(level) => {
                            entry.level = Some(level);
                            changed += 1;
                        }
                        Some(_) => {}
                        // Unreadable: perhaps unplugged; the next opening
                        // detects again.
                        None => gone += 1,
                    }
                }
                if gone > 0 {
                    state.detected_at = None;
                }
                println!(
                    "GNOS_UX_UTILITIES_BRIGHTNESS state=refreshed changed={changed} unreadable={gone}"
                );
                if changed > 0 {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// SURF-01E: while Utilities stays open, read the levels every
    /// `REFRESH_EVERY`.
    fn schedule_brightness_refresh(&mut self, cx: &mut Context<Self>) {
        if self.utilities_state.refresh_scheduled {
            return;
        }
        self.utilities_state.refresh_scheduled = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH_EVERY).await;
                let open = this
                    .update(cx, |view, cx| {
                        if view.utilities.is_open() {
                            view.refresh_brightness(cx);
                            true
                        } else {
                            view.utilities_state.refresh_scheduled = false;
                            false
                        }
                    })
                    .unwrap_or(false);
                if !open {
                    break;
                }
            }
        })
        .detach();
    }

    /// Route the panel's outcome; returns whether the event was its.
    pub(super) fn apply_utilities_outcome(
        &mut self,
        outcome: UtilitiesOutcome,
        cx: &mut Context<Self>,
    ) -> bool {
        for effect in outcome.effects {
            self.utilities_effect(effect, cx);
        }
        if outcome.changed {
            self.report_utilities(if self.utilities.is_open() {
                "changed"
            } else {
                "closing"
            });
            self.start_motion_driver(cx);
            cx.notify();
        }
        outcome.consumed
    }

    fn utilities_effect(&mut self, effect: UtilitiesEffect, cx: &mut Context<Self>) {
        match effect {
            UtilitiesEffect::Toggle { kind, enable } => self.utilities_toggle(kind, enable, cx),
            UtilitiesEffect::WifiPassword(index) => {
                if let Some(network) = self.utilities_state.wifi.get(usize::from(index)).cloned() {
                    self.utilities_state.prompt = Some(WifiPrompt {
                        network,
                        text: String::new(),
                    });
                    println!("GNOS_UX_UTILITIES_WIFI prompt=opened");
                    self.sync_utilities_panel_after_change(cx);
                }
            }
            UtilitiesEffect::WifiConnect(index) => {
                if let Some(network) = self.utilities_state.wifi.get(usize::from(index)).cloned() {
                    self.utilities_connect_wifi(network, cx);
                }
            }
            UtilitiesEffect::BluetoothDevice(index) => {
                let Some(device) = self.paired_bluetooth().get(usize::from(index)).cloned() else {
                    return;
                };
                let snapshot = self.product_runtime.bluetooth().clone();
                let connect = !device.connected;
                cx.spawn(async move |this, cx| {
                    let outcome = cx
                        .background_executor()
                        .spawn(async move {
                            match zbus::Connection::system().await {
                                Ok(bus) => {
                                    gnos_bluetooth::request_device_connection(
                                        &bus, &snapshot, &device.id, connect,
                                    )
                                    .await
                                }
                                Err(error) => gnos_bluetooth::BluetoothConnectOutcome::Failed(
                                    error.to_string(),
                                ),
                            }
                        })
                        .await;
                    let _ = this.update(cx, |view, cx| {
                        println!(
                            "GNOS_UX_UTILITIES_BLUETOOTH connect={connect} outcome={outcome:?}"
                        );
                        view.refresh_settings_lines(cx);
                        cx.notify();
                    });
                })
                .detach();
            }
            UtilitiesEffect::Mute { enable } => {
                let model = crate::bar_audio_popout::AudioPopoutModel::from_snapshot(
                    self.product_runtime.audio(),
                );
                if let Some(output) = model.output
                    && output.muted != enable
                    && let Some(audio) = self.audio_interaction_readonly(cx)
                {
                    let intent = crate::product_audio_action::AudioIntent::ToggleOutputMute {
                        target: output.target,
                    };
                    println!("GNOS_UX_UTILITIES_AUDIO intent={intent:?}");
                    (audio.dispatch)(cx, intent);
                }
            }
            UtilitiesEffect::Volume { percent } => {
                let model = crate::bar_audio_popout::AudioPopoutModel::from_snapshot(
                    self.product_runtime.audio(),
                );
                let intents = model.volume_intents(percent);
                if let Some(audio) = self.audio_interaction_readonly(cx) {
                    for intent in intents {
                        println!("GNOS_UX_UTILITIES_AUDIO intent={intent:?}");
                        (audio.dispatch)(cx, intent);
                    }
                }
            }
            UtilitiesEffect::Brightness { index, percent } => {
                self.utilities_brightness(index, percent, cx)
            }
        }
    }

    fn request_receipt(kind: ToggleKind, enable: bool, outcome: &str) {
        println!(
            "GNOS_UX_UTILITIES_REQUEST power={} enable={enable} outcome={outcome}",
            kind.slug()
        );
    }

    fn utilities_toggle(&mut self, kind: ToggleKind, enable: bool, cx: &mut Context<Self>) {
        self.utilities_state.notes.remove(&kind);
        self.utilities_state
            .pending
            .insert(kind, (enable, Instant::now()));
        match kind {
            ToggleKind::Wifi => {
                let snapshot = self.product_runtime.network().clone();
                self.utilities_async(kind, enable, cx, async move {
                    let connection = zbus::Connection::system()
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok(
                        match gnos_network::request_wireless(&connection, &snapshot, enable).await {
                            gnos_network::WirelessOutcome::Accepted => None,
                            gnos_network::WirelessOutcome::Refused(r) => Some(format!("{r:?}")),
                            gnos_network::WirelessOutcome::Denied(_) => Some("Denied".to_owned()),
                            gnos_network::WirelessOutcome::TransportFailure(e) => Some(e),
                        },
                    )
                });
            }
            ToggleKind::Bluetooth => {
                let snapshot = self.product_runtime.bluetooth().clone();
                let Some(adapter) = snapshot.adapters.keys().next().cloned() else {
                    self.utilities_refused(kind, enable, "No adapter".to_owned());
                    return;
                };
                self.utilities_async(kind, enable, cx, async move {
                    let connection = zbus::Connection::system()
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok(
                        match gnos_bluetooth::request_power(
                            &connection,
                            &snapshot,
                            &adapter,
                            enable,
                        )
                        .await
                        {
                            gnos_bluetooth::BluetoothPowerOutcome::Accepted => None,
                            gnos_bluetooth::BluetoothPowerOutcome::Refused(r) => {
                                Some(format!("{r:?}"))
                            }
                            gnos_bluetooth::BluetoothPowerOutcome::Denied(_) => {
                                Some("Denied".to_owned())
                            }
                            gnos_bluetooth::BluetoothPowerOutcome::TransportFailure(e) => Some(e),
                        },
                    )
                });
            }
            ToggleKind::Microphone => {
                let model = crate::bar_audio_popout::AudioPopoutModel::from_snapshot(
                    self.product_runtime.audio(),
                );
                match (model.input, self.audio_interaction_readonly(cx)) {
                    (Some(input), Some(audio)) => {
                        Self::request_receipt(kind, enable, "Sent");
                        (audio.dispatch)(
                            cx,
                            crate::product_audio_action::AudioIntent::ToggleInputMute {
                                target: input.target,
                            },
                        );
                    }
                    _ => self.utilities_refused(kind, enable, "No microphone".to_owned()),
                }
            }
            ToggleKind::DoNotDisturb => {
                let session = crate::product_notification_session::NotificationSession::shared(cx);
                let sent = session
                    .read(cx)
                    .send(gnos_notifications::Command::SetDoNotDisturb(enable));
                if sent {
                    Self::request_receipt(kind, enable, "Sent");
                } else {
                    self.utilities_refused(kind, enable, "Unavailable".to_owned());
                }
            }
            ToggleKind::KeepAwake => {
                if !enable {
                    // Dropping the descriptor releases the lock at once.
                    self.utilities_state.inhibitor = None;
                    Self::request_receipt(kind, enable, "Released");
                    return;
                }
                cx.spawn(async move |this, cx| {
                    let held = cx
                        .background_executor()
                        .spawn(async move {
                            block_on(async {
                                let connection = zbus::Connection::system().await.ok()?;
                                let outcome = gnos_utilities::hold_idle_inhibitor(
                                    &connection,
                                    "Gnosix",
                                    "Keep awake (Utilities)",
                                )
                                .await;
                                let observed = gnos_utilities::list_inhibitors(&connection)
                                    .await
                                    .map(|l| {
                                        gnos_utilities::holds_idle(&l, "Gnosix", std::process::id())
                                    })
                                    .unwrap_or(false);
                                Some((outcome, observed))
                            })
                            .flatten()
                        })
                        .await;
                    let _ = this.update(cx, |view, cx| {
                        match held {
                            Some((gnos_utilities::IdleInhibitOutcome::Held(lock), observed)) => {
                                Self::request_receipt(
                                    kind,
                                    true,
                                    if observed {
                                        "Held observed=true"
                                    } else {
                                        "Held observed=false"
                                    },
                                );
                                if observed {
                                    view.utilities_state.inhibitor = Some(lock);
                                } else {
                                    view.utilities_refused(kind, true, "Not observed".to_owned());
                                }
                            }
                            Some((gnos_utilities::IdleInhibitOutcome::Denied(_), _)) => {
                                view.utilities_refused(kind, true, "Denied".to_owned())
                            }
                            Some((gnos_utilities::IdleInhibitOutcome::TransportFailure(e), _)) => {
                                view.utilities_refused(kind, true, e)
                            }
                            None => view.utilities_refused(kind, true, "No system bus".to_owned()),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
    }

    fn utilities_refused(&mut self, kind: ToggleKind, enable: bool, note: String) {
        Self::request_receipt(
            kind,
            enable,
            &format!("Refused note={}", note.replace(' ', "_")),
        );
        self.utilities_state.pending.remove(&kind);
        self.utilities_state.notes.insert(kind, note);
    }

    /// A system-bus request off the UI thread; `Ok(None)` is an accepted
    /// request (the observer settles it), `Ok(Some(note))` a refusal.
    fn utilities_async<F>(
        &mut self,
        kind: ToggleKind,
        enable: bool,
        cx: &mut Context<Self>,
        request: F,
    ) where
        F: std::future::Future<Output = Result<Option<String>, String>> + Send + 'static,
    {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { block_on(request).unwrap_or_else(|| Err("No runtime".into())) })
                .await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(None) => Self::request_receipt(kind, enable, "Accepted"),
                    Ok(Some(note)) | Err(note) => view.utilities_refused(kind, enable, note),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// SETTINGS-02: what the live controls show.
    pub(super) fn settings_live_facts(
        &self,
        cx: &mut Context<Self>,
    ) -> crate::settings_pages::LiveFacts {
        crate::settings_pages::LiveFacts {
            do_not_disturb: self.notification_centre.do_not_disturb(),
            keep_awake: self.utilities_state.inhibitor.is_some(),
            brightness: self
                .utilities_state
                .brightness
                .iter()
                .map(|e| {
                    (
                        e.label(),
                        (!e.pending).then_some(()).and(e.level.map(|l| l.percent())),
                    )
                })
                .collect(),
            reading_brightness: self.utilities_state.detecting,
            wifi: self.utilities_state.wifi.clone(),
            reading_wifi: self.utilities_state.wifi_reading,
            lock: self.utilities_state.lock.clone().unwrap_or_default(),
            default_apps: self.default_apps(),
            surfaces: crate::surface_prefs::current(),
            wm: crate::wm_options::current(),
            wm_apps: crate::settings_pages::wm_apps(&self.product_runtime),
            wm_colour_prompt: self.utilities_state.wm_colour_prompt.clone(),
            shortcut_text_prompt: self.utilities_state.shortcut_text_prompt.clone(),
            shortcuts_hypr_conf: crate::surface_prefs::read_shortcuts_host("hyprland.conf"),
            shortcuts_gnosix_conf: crate::surface_prefs::read_shortcuts_host("gnosix.conf"),
            thumbnail_apps: self.thumbnail_apps(),
            appstack_apps: {
                let hidden = &crate::surface_prefs::current().appstack.hidden_apps;
                crate::settings_pages::appstack_catalog(&self.product_runtime)
                    .into_iter()
                    .map(|(id, name)| {
                        let shown = !hidden.contains(&id);
                        (id, name, shown)
                    })
                    .collect()
            },
            wallpaper: {
                let prefs = crate::wallpaper::load();
                let folder = prefs.folder();
                let count = folder.as_deref().map_or_else(
                    || "0".to_owned(),
                    |f| crate::wallpaper::pictures(f).count_label(),
                );
                let name = prefs
                    .picture()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .unwrap_or_else(|| gnos_i18n::t("None").to_owned());
                Some((
                    prefs.enabled,
                    name,
                    prefs.fit.label(),
                    count,
                    folder.map_or_else(String::new, |f| f.display().to_string()),
                ))
            },
            language_choice: gnos_i18n::load_choice().language,
            language_active: gnos_i18n::language().to_owned(),
            region_choice: gnos_i18n::load_choice().region,
            region_active: gnos_i18n::region().to_owned(),
            notification_prefs: self.notification_prefs(),
            notification_apps: self.notification_apps(cx),
            notification_service: {
                use crate::product_notification_session::NotificationServiceState as S;
                let session = crate::product_notification_session::NotificationSession::shared(cx);
                match session.read(cx).state() {
                    S::Serving => None,
                    S::NameTaken { owner } => Some(
                        owner
                            .clone()
                            .unwrap_or_else(|| gnos_i18n::t("unknown").to_owned()),
                    ),
                    S::NotStarted | S::Starting | S::Failed(_) => {
                        Some(gnos_i18n::t("not Gnosix: its service is not running").to_owned())
                    }
                }
            },
            displays: self.utilities_state.displays.clone(),
            display_revert_in: self
                .utilities_state
                .display_revert
                .as_ref()
                .map(|(_, at)| at.saturating_duration_since(Instant::now()).as_secs() as u32),
            bluetooth: self
                .paired_bluetooth()
                .into_iter()
                .map(|d| {
                    (
                        d.alias.clone().unwrap_or_else(|| "Unnamed device".into()),
                        d.connected,
                    )
                })
                .collect(),
            prompt: self.utilities_state.prompt.as_ref().map(|p| {
                (
                    gnos_i18n::tf("Password for {network}", &[("network", &p.network.ssid)]),
                    p.text.chars().count(),
                )
            }),
            #[cfg(feature = "r12-production-client")]
            keyboard: self.settings_keyboard_facts(),
            #[cfg(not(feature = "r12-production-client"))]
            keyboard: crate::settings_keyboard::KeyboardFacts::NONE,
            #[cfg(feature = "r12-production-client")]
            reduced_motion: self.settings_motion_facts(),
            #[cfg(not(feature = "r12-production-client"))]
            reduced_motion: crate::settings_motion::MotionFacts::NONE,
        }
    }

    /// The paired Bluetooth devices, in a stable order.
    fn paired_bluetooth(&self) -> Vec<gnos_bluetooth::BluetoothDeviceSnapshot> {
        let mut devices: Vec<_> = self
            .product_runtime
            .bluetooth()
            .devices
            .values()
            .filter(|d| d.paired)
            .cloned()
            .collect();
        devices.sort_by(|a, b| a.alias.cmp(&b.alias).then(a.id.cmp(&b.id)));
        devices
    }

    /// SETTINGS-02C: a key while a passphrase is being typed. Returns
    /// whether the prompt took it.
    /// ADR-025: typing on Contrôles — Backspace, Enter commits, Escape
    /// cancels, every other printable key appends (96 chars max).
    pub(super) fn settings_shortcut_text_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.utilities_state.shortcut_text_prompt.is_none() {
            return false;
        }
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "escape" => {
                if let Some((slot, _)) = self.utilities_state.shortcut_text_prompt.take() {
                    println!("GNOS_UX_SHORTCUT_TEXT op=cancelled field={}", slot.slug());
                }
            }
            "backspace" => {
                if let Some((_, text)) = self.utilities_state.shortcut_text_prompt.as_mut() {
                    text.pop();
                }
            }
            "enter" => {
                let Some((slot, typed)) = self.utilities_state.shortcut_text_prompt.take() else {
                    return true;
                };
                let mut prefs = crate::surface_prefs::current();
                let reg = prefs.shortcut_registry();
                let macro_id = reg
                    .actions
                    .iter()
                    .filter(|(_, a)| a.kind == crate::shortcuts::ActionKind::Macro)
                    .nth(usize::from(match slot {
                        crate::settings_pages::ShortcutTextField::MacroName(i) => i,
                        _ => 0,
                    }))
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default();
                let command_id = reg
                    .actions
                    .iter()
                    .filter(|(_, a)| a.kind == crate::shortcuts::ActionKind::Command)
                    .nth(usize::from(match slot {
                        crate::settings_pages::ShortcutTextField::CommandName(i)
                        | crate::settings_pages::ShortcutTextField::CommandLine(i) => i,
                        _ => 0,
                    }))
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default();
                let launcher_id = reg
                    .actions
                    .iter()
                    .filter(|(_, a)| a.kind == crate::shortcuts::ActionKind::Launch)
                    .nth(usize::from(match slot {
                        crate::settings_pages::ShortcutTextField::LauncherCmd(i) => i,
                        _ => 0,
                    }))
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default();
                let changed = match slot {
                    crate::settings_pages::ShortcutTextField::MacroName(_) => {
                        prefs.set_shortcut_name(&macro_id, &typed)
                    }
                    crate::settings_pages::ShortcutTextField::CommandName(_) => {
                        prefs.set_shortcut_name(&command_id, &typed)
                    }
                    crate::settings_pages::ShortcutTextField::CommandLine(_) => {
                        prefs.set_command_line(&command_id, &typed)
                    }
                    crate::settings_pages::ShortcutTextField::LauncherCmd(_) => {
                        prefs.set_launcher_command(&launcher_id, &typed)
                    }
                };
                if !changed {
                    println!(
                        "GNOS_UX_SHORTCUT_TEXT op=refused field={} value={typed:?}",
                        slot.slug()
                    );
                    self.utilities_state.shortcut_text_prompt = Some((slot, typed));
                } else {
                    let outcome = crate::surface_prefs::save(&prefs).map_err(|e| e.to_string());
                    println!(
                        "GNOS_UX_SHORTCUT_TEXT op=commit field={} value={typed:?} changed={changed} outcome={outcome:?}",
                        slot.slug()
                    );
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
            }
            _ => {
                if !keystroke.modifiers.control
                    && !keystroke.modifiers.alt
                    && !keystroke.modifiers.platform
                    && let Some(ch) = keystroke.key_char.as_deref()
                    && ch.chars().all(|c| !c.is_control())
                    && let Some((_, text)) = self.utilities_state.shortcut_text_prompt.as_mut()
                    && text.chars().count() < 96
                {
                    text.push_str(ch);
                }
            }
        }
        self.refresh_settings_lines(cx);
        cx.notify();
        true
    }

    /// ADR-009: typing a focus-frame colour (token or `#rrggbb`).
    pub(super) fn settings_colour_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.utilities_state.wm_colour_prompt.is_none() {
            return false;
        }
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "escape" => {
                let field = self
                    .utilities_state
                    .wm_colour_prompt
                    .take()
                    .map(|(field, _)| field);
                if let Some(field) = field {
                    println!(
                        "GNOS_UX_WM_FRAME_COLOUR op=cancelled field={}",
                        field.slug()
                    );
                }
            }
            "backspace" => {
                if let Some((_, text)) = self.utilities_state.wm_colour_prompt.as_mut() {
                    text.pop();
                }
            }
            "enter" => {
                let Some((field, typed)) = self.utilities_state.wm_colour_prompt.take() else {
                    return true;
                };
                let Some(colour) = crate::wm_options::FrameColor::parse(&typed) else {
                    println!(
                        "GNOS_UX_WM_FRAME_COLOUR op=refused field={} value={typed:?}",
                        field.slug()
                    );
                    self.utilities_state.wm_colour_prompt = Some((field, typed));
                    self.refresh_settings_lines(cx);
                    cx.notify();
                    return true;
                };
                let mut prefs = crate::wm_options::current();
                let changed = prefs.frame.set_color(field, colour);
                let outcome = if !changed {
                    Ok(())
                } else {
                    crate::wm_options::save(&prefs)
                        .map_err(|e| e.to_string())
                        .and_then(|()| crate::wm_options::project(&prefs))
                };
                println!(
                    "GNOS_UX_WM_FRAME_COLOUR field={} colour={} changed={changed} outcome={outcome:?}",
                    field.slug(),
                    colour.hex()
                );
            }
            _ => {
                if !keystroke.modifiers.control
                    && !keystroke.modifiers.alt
                    && !keystroke.modifiers.platform
                    && let Some(ch) = keystroke.key_char.as_deref()
                    && ch
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | '_' | '-' | ' '))
                    && let Some((_, text)) = self.utilities_state.wm_colour_prompt.as_mut()
                    && text.chars().count() < 32
                {
                    text.push_str(ch);
                }
            }
        }
        self.refresh_settings_lines(cx);
        cx.notify();
        true
    }

    pub(super) fn settings_prompt_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(prompt) = self.utilities_state.prompt.as_mut() else {
            return false;
        };
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "escape" => {
                self.utilities_state.prompt = None;
                println!("GNOS_UX_SETTINGS_LIVE prompt=cancelled");
            }
            "backspace" => {
                prompt.text.pop();
            }
            "enter" => {
                let prompt = self.utilities_state.prompt.take().expect("prompt");
                let length = prompt.text.chars().count();
                if !(8..=63).contains(&length) {
                    println!("GNOS_UX_SETTINGS_LIVE prompt=refused length={length}");
                    self.utilities_state.prompt = Some(prompt);
                } else {
                    println!("GNOS_UX_SETTINGS_LIVE wifi_connect passphrase_length={length}");
                    let WifiPrompt { network, text } = prompt;
                    cx.spawn(async move |this, cx| {
                        let outcome = cx
                            .background_executor()
                            .spawn(async move {
                                match zbus::Connection::system().await {
                                    Ok(bus) => {
                                        gnos_network::connect_with_passphrase(&bus, &network, &text)
                                            .await
                                    }
                                    Err(error) => {
                                        gnos_network::WifiConnectOutcome::Failed(error.to_string())
                                    }
                                }
                            })
                            .await;
                        let _ = this.update(cx, |view, cx| {
                            println!("GNOS_UX_SETTINGS_LIVE wifi_connect outcome={outcome:?}");
                            view.utilities_state.wifi_read_at = None;
                            view.refresh_settings_lines(cx);
                            cx.notify();
                        });
                    })
                    .detach();
                }
            }
            _ => {
                if !keystroke.modifiers.control
                    && !keystroke.modifiers.alt
                    && !keystroke.modifiers.platform
                    && let Some(ch) = keystroke.key_char.as_deref()
                    && ch.chars().all(|c| !c.is_control())
                    && prompt.text.chars().count() < 63
                {
                    prompt.text.push_str(ch);
                }
            }
        }
        self.refresh_settings_lines(cx);
        cx.notify();
        true
    }

    /// APPS-01: each role's default (by name) and its number of candidates.
    fn default_apps(&self) -> Vec<(Option<String>, usize)> {
        use gnosix_application_catalog::defaults::{
            DefaultRole, candidates, mimeapps_default, mimeapps_path,
        };
        let catalog = self.product_runtime.application_catalog();
        let text = mimeapps_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        DefaultRole::ALL
            .iter()
            .map(|role| {
                let current = mimeapps_default(&text, role.types()[0]).map(|id| {
                    catalog
                        .entries()
                        .iter()
                        .find(|a| a.id.as_str() == id)
                        .map_or(id, |a| a.name.clone())
                });
                (current, candidates(catalog, *role).len())
            })
            .collect()
    }

    /// SETTINGS-03B: the preferences as stored (read once).
    fn notification_prefs(&self) -> gnos_notifications::prefs::NotificationPrefs {
        self.utilities_state
            .notification_prefs
            .clone()
            .unwrap_or_else(|| {
                gnos_notifications::prefs::default_path()
                    .map(|p| gnos_notifications::prefs::load(&p))
                    .unwrap_or_default()
            })
    }

    /// SETTINGS-03B: the applications that sent a notification still kept,
    /// and those with a rule, by name.
    fn notification_apps(&self, cx: &mut Context<Self>) -> Vec<String> {
        let session = crate::product_notification_session::NotificationSession::shared(cx);
        let mut apps: std::collections::BTreeSet<String> = session
            .read(cx)
            .latest()
            .map(|u| {
                u.snapshot
                    .notifications
                    .iter()
                    .map(|n| n.app_name.clone())
                    .filter(|a| !a.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        apps.extend(self.notification_prefs().apps.keys().cloned());
        apps.into_iter().collect()
    }

    /// SETTINGS-03B: give the running service the preferences, once it
    /// serves (and again after each change).
    pub(super) fn notification_prefs_sync(&mut self, cx: &mut Context<Self>) {
        if self.utilities_state.notification_prefs_sent {
            return;
        }
        let prefs = self.notification_prefs();
        let session = crate::product_notification_session::NotificationSession::shared(cx);
        if session
            .read(cx)
            .send(gnos_notifications::Command::SetPreferences(prefs))
        {
            self.utilities_state.notification_prefs_sent = true;
            println!("GNOS_UX_SETTINGS_LIVE notification_prefs=sent");
        }
    }

    /// SETTINGS-03B: store a change, then hand it to the service.
    fn notification_prefs_store(
        &mut self,
        prefs: gnos_notifications::prefs::NotificationPrefs,
        cx: &mut Context<Self>,
    ) {
        let outcome = match gnos_notifications::prefs::default_path() {
            Some(path) => gnos_notifications::prefs::save(&path, &prefs)
                .map(|()| "saved".to_owned())
                .unwrap_or_else(|e| e.to_string()),
            None => "no config directory".to_owned(),
        };
        println!("GNOS_UX_SETTINGS_LIVE notification_prefs={outcome}");
        if outcome == "saved" {
            self.utilities_state.notification_prefs = Some(prefs);
            self.utilities_state.notification_prefs_sent = false;
            self.notification_prefs_sync(cx);
        }
        self.refresh_settings_lines(cx);
    }

    /// DISPLAY-01: read the outputs (off the UI thread).
    pub(super) fn settings_read_displays(&mut self, cx: &mut Context<Self>) {
        if self.utilities_state.display_busy {
            return;
        }
        self.utilities_state.display_busy = true;
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move { gnos_utilities::read_outputs() })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.utilities_state.display_busy = false;
                match read {
                    Ok(outputs) => view.utilities_state.displays = outputs,
                    Err(error) => {
                        println!("GNOS_UX_SETTINGS_LIVE displays=unreadable error={error:?}")
                    }
                }
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// DISPLAY-01: apply specs one after the other, then read the outputs
    /// back (what is shown is what Hyprland reports). Hyprland makes the
    /// change after `hyprctl eval` returns, so the read is taken again until
    /// it shows the change (DISPLAY-02: L10 kept a read taken too early).
    fn display_apply(
        &mut self,
        specs: Vec<gnos_utilities::DisplaySpec>,
        what: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.utilities_state.display_busy = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            let timer = executor.clone();
            let (outcome, read, settled) = executor
                .spawn(async move {
                    let outcome = specs
                        .iter()
                        .map(gnos_utilities::apply)
                        .find(Result::is_err)
                        .unwrap_or(Ok(()));
                    let mut read = gnos_utilities::read_outputs();
                    let mut settled = false;
                    if outcome.is_ok() {
                        for _ in 0..DISPLAY_SETTLE_READS {
                            if read
                                .as_ref()
                                .is_ok_and(|outputs| gnos_utilities::reflects(&specs, outputs))
                            {
                                settled = true;
                                break;
                            }
                            timer.timer(DISPLAY_SETTLE_INTERVAL).await;
                            read = gnos_utilities::read_outputs();
                        }
                    }
                    (outcome, read, settled)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.utilities_state.display_busy = false;
                println!(
                    "GNOS_UX_SETTINGS_LIVE display={what} outcome={outcome:?} settled={settled}"
                );
                if let Ok(outputs) = read {
                    view.utilities_state.displays = outputs;
                }
                if std::mem::take(&mut view.utilities_state.display_keep_pending) {
                    view.display_keep(cx);
                }
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// DISPLAY-02: keep the layout as Hyprland reports it now (a fresh
    /// read, never the last one shown): `displays.json`, applied again at
    /// session start, and `displays.lua`, the same layout for Hyprland.
    fn display_keep(&mut self, cx: &mut Context<Self>) {
        self.utilities_state.display_busy = true;
        cx.spawn(async move |this, cx| {
            let (written, read) = cx
                .background_executor()
                .spawn(async move {
                    let read = gnos_utilities::read_outputs();
                    let written = match &read {
                        Ok(outputs) => {
                            let specs: Vec<_> = outputs
                                .iter()
                                .map(gnos_utilities::DisplaySpec::of)
                                .collect();
                            crate::product_display_restore::kept_layout_dir()
                                .ok_or_else(|| "no config directory".to_owned())
                                .and_then(|dir| {
                                    gnos_utilities::write_kept(&dir, &specs)
                                        .map_err(|e| format!("{e:?}"))
                                })
                        }
                        Err(error) => Err(format!("{error:?}")),
                    };
                    (written, read)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.utilities_state.display_busy = false;
                println!("GNOS_UX_SETTINGS_LIVE display=kept written={written:?}");
                if let Ok(outputs) = read {
                    view.utilities_state.displays = outputs;
                }
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// DISPLAY-01: count the confirmation down, and revert when it runs out.
    fn display_countdown(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let Ok(go_on) = this.update(cx, |view, cx| {
                    let Some((_, at)) = &view.utilities_state.display_revert else {
                        return false;
                    };
                    if Instant::now() >= *at {
                        let (previous, _) =
                            view.utilities_state.display_revert.take().expect("pending");
                        view.display_apply(previous, "reverted_unconfirmed", cx);
                        return false;
                    }
                    view.refresh_settings_lines(cx);
                    cx.notify();
                    true
                }) else {
                    break;
                };
                if !go_on {
                    break;
                }
            }
        })
        .detach();
    }

    /// LOCK-01: read the lock screen's settings once (the page, and each
    /// change, refresh them).
    pub(super) fn settings_read_lock(&mut self) {
        if self.utilities_state.lock.is_none() {
            self.utilities_state.lock = Some(
                gnos_lock::default_path()
                    .map(|p| gnos_lock::load(&p))
                    .unwrap_or_default(),
            );
        }
    }

    /// SETTINGS-02C: read the networks in range (off the UI thread, at most
    /// every 10 s).
    pub(super) fn settings_read_wifi(&mut self, cx: &mut Context<Self>) {
        if self.utilities_state.wifi_reading
            || self
                .utilities_state
                .wifi_read_at
                .is_some_and(|t| t.elapsed() < Duration::from_secs(10))
        {
            return;
        }
        self.utilities_state.wifi_reading = true;
        self.utilities_state.wifi_read_at = Some(Instant::now());
        cx.spawn(async move |this, cx| {
            let networks = cx
                .background_executor()
                .spawn(async move {
                    match zbus::Connection::system().await {
                        Ok(bus) => gnos_network::list_networks(&bus).await,
                        Err(_) => Vec::new(),
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                println!("GNOS_UX_SETTINGS_LIVE wifi_networks={}", networks.len());
                view.utilities_state.wifi = networks;
                view.utilities_state.wifi_reading = false;
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Place the panel beside the status icons and give it the observed
    /// state; used after a quick-settings action changed its content.
    fn sync_utilities_panel_after_change(&mut self, cx: &mut Context<Self>) {
        let side = self.rail_side();
        let viewport = self.bar_viewport;
        self.sync_utilities(side, viewport, cx);
        self.start_motion_driver(cx);
        cx.notify();
    }

    /// Q11: connect to one Wi-Fi network from the quick-settings list.
    fn utilities_connect_wifi(
        &mut self,
        network: gnos_network::WifiNetwork,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    match zbus::Connection::system().await {
                        Ok(bus) => gnos_network::connect(&bus, &network).await,
                        Err(error) => gnos_network::WifiConnectOutcome::Failed(error.to_string()),
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                println!("GNOS_UX_UTILITIES_WIFI connect outcome={outcome:?}");
                view.utilities_state.wifi_read_at = None;
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// SETTINGS-02: a live control in Settings, carried out by the power
    /// Utilities and the Bar already use.
    pub(super) fn settings_live(
        &mut self,
        control: crate::settings_pages::LiveControl,
        cx: &mut Context<Self>,
    ) {
        use crate::settings_pages::LiveControl;
        println!("GNOS_UX_SETTINGS_LIVE control={control:?}");
        let toggle = |this: &Self, kind: ToggleKind| {
            this.utilities_toggles()
                .into_iter()
                .find(|t| t.kind == kind)
                .and_then(|t| t.on)
        };
        let flip = |this: &mut Self, kind: ToggleKind, cx: &mut Context<Self>| {
            if this.utilities_state.pending.contains_key(&kind) {
                return;
            }
            let on = toggle(this, kind).unwrap_or(false);
            this.utilities_toggle(kind, !on, cx);
        };
        match control {
            LiveControl::Wifi => flip(self, ToggleKind::Wifi, cx),
            LiveControl::Bluetooth => flip(self, ToggleKind::Bluetooth, cx),
            LiveControl::DoNotDisturb => flip(self, ToggleKind::DoNotDisturb, cx),
            LiveControl::KeepAwake => flip(self, ToggleKind::KeepAwake, cx),
            LiveControl::Microphone => flip(self, ToggleKind::Microphone, cx),
            LiveControl::OutputMute | LiveControl::OutputVolume(_) => {
                let model = crate::bar_audio_popout::AudioPopoutModel::from_snapshot(
                    self.product_runtime.audio(),
                );
                let intents = match (control, model.output) {
                    (LiveControl::OutputMute, Some(output)) => {
                        vec![crate::product_audio_action::AudioIntent::ToggleOutputMute {
                            target: output.target,
                        }]
                    }
                    (LiveControl::OutputVolume(d), _) => model.step(if d < 0 {
                        crate::bar_pointer_routing::StepDirection::Decrease
                    } else {
                        crate::bar_pointer_routing::StepDirection::Increase
                    }),
                    _ => Vec::new(),
                };
                if let Some(audio) = self.audio_interaction_readonly(cx) {
                    for intent in intents {
                        println!("GNOS_UX_UXE01_AUDIO_INTENT intent={intent:?}");
                        (audio.dispatch)(cx, intent);
                    }
                }
            }
            LiveControl::Brightness(index, d) => {
                let index = usize::from(index);
                if let Some(current) = self.utilities_brightness_percent(index) {
                    let next = if d < 0 {
                        current.saturating_sub(5)
                    } else {
                        current.saturating_add(5).min(100)
                    };
                    if next != current {
                        self.utilities_brightness(index, next, cx);
                    }
                }
            }
            LiveControl::WifiConnect(index) => {
                let Some(network) = self.utilities_state.wifi.get(usize::from(index)).cloned()
                else {
                    return;
                };
                cx.spawn(async move |this, cx| {
                    let outcome = cx
                        .background_executor()
                        .spawn(async move {
                            match zbus::Connection::system().await {
                                Ok(bus) => gnos_network::connect(&bus, &network).await,
                                Err(error) => {
                                    gnos_network::WifiConnectOutcome::Failed(error.to_string())
                                }
                            }
                        })
                        .await;
                    let _ = this.update(cx, |view, cx| {
                        println!("GNOS_UX_SETTINGS_LIVE wifi_connect outcome={outcome:?}");
                        // Read again: the list shows what NetworkManager did.
                        view.utilities_state.wifi_read_at = None;
                        cx.notify();
                    });
                })
                .detach();
            }
            LiveControl::BluetoothDevice(index) => {
                let Some(device) = self.paired_bluetooth().get(usize::from(index)).cloned() else {
                    return;
                };
                let snapshot = self.product_runtime.bluetooth().clone();
                let connect = !device.connected;
                cx.spawn(async move |this, cx| {
                    let outcome = cx
                        .background_executor()
                        .spawn(async move {
                            match zbus::Connection::system().await {
                                Ok(bus) => {
                                    gnos_bluetooth::request_device_connection(
                                        &bus, &snapshot, &device.id, connect,
                                    )
                                    .await
                                }
                                Err(error) => gnos_bluetooth::BluetoothConnectOutcome::Failed(
                                    error.to_string(),
                                ),
                            }
                        })
                        .await;
                    let _ = this.update(cx, |view, cx| {
                        println!(
                            "GNOS_UX_SETTINGS_LIVE bluetooth_connect={connect} outcome={outcome:?}"
                        );
                        view.refresh_settings_lines(cx);
                        cx.notify();
                    });
                })
                .detach();
            }
            LiveControl::Lock(setting, dir) => {
                self.settings_read_lock();
                let current = self.utilities_state.lock.clone().unwrap_or_default();
                let next = current.stepped(setting, dir);
                let outcome = match gnos_lock::default_path() {
                    Some(path) => gnos_lock::save(&path, &next)
                        .map(|()| "saved".to_owned())
                        .unwrap_or_else(|e| e.to_string()),
                    None => "no config directory".to_owned(),
                };
                println!(
                    "GNOS_UX_SETTINGS_LIVE lock_setting={setting:?} dir={dir} outcome={outcome}"
                );
                if outcome == "saved" {
                    self.utilities_state.lock = Some(next);
                }
                self.refresh_settings_lines(cx);
            }
            LiveControl::Wm(option, dir) => {
                let mut prefs = crate::wm_options::current();
                let changed = prefs.options.step(option, dir);
                let outcome = if !changed {
                    Ok(())
                } else {
                    crate::wm_options::save(&prefs)
                        .map_err(|e| e.to_string())
                        .and_then(|()| crate::wm_options::project(&prefs))
                };
                println!(
                    "GNOS_UX_WM_SETTING option={} value={} changed={changed} outcome={outcome:?}",
                    option.slug(),
                    prefs.options.display(option)
                );
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::WmFrame(field, dir) => {
                let mut prefs = crate::wm_options::current();
                let changed = prefs.frame.step(field, dir);
                let outcome = if !changed {
                    Ok(())
                } else {
                    crate::wm_options::save(&prefs)
                        .map_err(|e| e.to_string())
                        .and_then(|()| crate::wm_options::project(&prefs))
                };
                println!(
                    "GNOS_UX_WM_FRAME field={} value={} changed={changed} outcome={outcome:?}",
                    field.slug(),
                    prefs.frame.display(field)
                );
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::WmFrameColour(field) => {
                if matches!(
                    field,
                    crate::wm_options::FrameField::ActiveA
                        | crate::wm_options::FrameField::ActiveB
                        | crate::wm_options::FrameField::Inactive
                ) {
                    self.utilities_state.wm_colour_prompt = Some((field, String::new()));
                    println!("GNOS_UX_WM_FRAME_COLOUR op=prompt field={}", field.slug());
                    self.refresh_settings_lines(cx);
                    cx.notify();
                }
            }
            LiveControl::WmRule(index, field, dir) => {
                let index = usize::from(index);
                let mut prefs = crate::wm_options::current();
                let changed = prefs.step_rule(index, field, dir);
                let outcome = if !changed {
                    Ok(())
                } else {
                    crate::wm_options::save(&prefs)
                        .map_err(|e| e.to_string())
                        .and_then(|()| crate::wm_options::project(&prefs))
                };
                println!(
                    "GNOS_UX_WM_RULE op=step index={index} field={} changed={changed} outcome={outcome:?}",
                    field.slug()
                );
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::WmRuleAdd(index) => {
                let apps = crate::settings_pages::wm_apps(&self.product_runtime);
                let mut prefs = crate::wm_options::current();
                let (app, outcome) = match apps.get(usize::from(index)) {
                    Some(app) => {
                        let changed = prefs.add_rule(&app.id, &app.class);
                        let outcome = if !changed {
                            Err("refused".to_owned())
                        } else {
                            crate::wm_options::save(&prefs)
                                .map_err(|e| e.to_string())
                                .and_then(|()| crate::wm_options::project(&prefs))
                        };
                        (app.id.clone(), outcome)
                    }
                    None => (String::new(), Err("unknown application".to_owned())),
                };
                println!("GNOS_UX_WM_RULE op=add app={app} outcome={outcome:?}");
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::WmRuleRemove(index) => {
                let index = usize::from(index);
                let mut prefs = crate::wm_options::current();
                let removed = prefs.remove_rule(index);
                let outcome = if !removed {
                    Err("missing".to_owned())
                } else {
                    crate::wm_options::save(&prefs)
                        .map_err(|e| e.to_string())
                        .and_then(|()| crate::wm_options::project(&prefs))
                };
                println!("GNOS_UX_WM_RULE op=remove index={index} outcome={outcome:?}");
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutUnbind(index) => {
                let mut p = crate::surface_prefs::current();
                let changed = p.unbind_shortcut(usize::from(index));
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("unknown shortcut".to_owned())
                };
                println!(
                    "GNOS_UX_SHORTCUT action=unbind index={index} changed={changed} outcome={outcome:?}"
                );
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutAddNext => {
                let mut p = crate::surface_prefs::current();
                let reg = p.shortcut_registry();
                let free_action = reg
                    .actions
                    .iter()
                    .find(|(id, a)| {
                        a.kind != crate::shortcuts::ActionKind::Adopted
                            && !reg.binds.iter().any(|b| &b.action == *id)
                    })
                    .map(|(id, _)| id.clone());
                let free_chord = (5u8..=12).find_map(|n| {
                    let key = format!("F{n}");
                    crate::shortcuts::bind_for(&reg, &[crate::shortcuts::Mod::Super], &key)
                        .is_none()
                        .then_some(key)
                });
                let changed = match (free_action, free_chord) {
                    (Some(action), Some(key)) => {
                        p.add_shortcut(&action, &[crate::shortcuts::Mod::Super], &key)
                    }
                    _ => false,
                };
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("no free action or chord".to_owned())
                };
                println!("GNOS_UX_SHORTCUT action=add_next changed={changed} outcome={outcome:?}");
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutJoker(index) => {
                let mut p = crate::surface_prefs::current();
                let reg = p.shortcut_registry();
                let macro_id = reg
                    .actions
                    .iter()
                    .filter(|(_, a)| a.kind == crate::shortcuts::ActionKind::Macro)
                    .nth(usize::from(index))
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default();
                let changed = p.toggle_shortcut_joker(&macro_id);
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("unknown macro".to_owned())
                };
                println!(
                    "GNOS_UX_SHORTCUT action=joker macro={macro_id} on={} changed={changed} outcome={outcome:?}",
                    p.shortcut_joker(&macro_id)
                );
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::MacroStepAdd(index) => {
                let mut p = crate::surface_prefs::current();
                let reg = p.shortcut_registry();
                let macro_id = reg
                    .actions
                    .iter()
                    .filter(|(_, a)| a.kind == crate::shortcuts::ActionKind::Macro)
                    .nth(usize::from(index))
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default();
                let used = reg
                    .actions
                    .get(&macro_id)
                    .map(|a| a.steps.clone())
                    .unwrap_or_default();
                let step = reg
                    .actions
                    .iter()
                    .find(|(id, a)| {
                        !matches!(
                            a.kind,
                            crate::shortcuts::ActionKind::Macro
                                | crate::shortcuts::ActionKind::Adopted
                        ) && **id != macro_id
                            && !used.contains(id)
                    })
                    .map(|(id, _)| id.clone());
                let changed = step
                    .as_deref()
                    .is_some_and(|s| p.add_macro_step(&macro_id, s));
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("no free step".to_owned())
                };
                println!(
                    "GNOS_UX_SHORTCUT action=macro_step macro={macro_id} step={:?} changed={changed} outcome={outcome:?}",
                    step
                );
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutText(slot) => {
                self.utilities_state.shortcut_text_prompt = Some((slot, String::new()));
                println!("GNOS_UX_SHORTCUT_TEXT op=prompt field={}", slot.slug());
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutsWrite => {
                let mut p = crate::surface_prefs::current();
                let out = p.write_shortcuts_block("manual write", "");
                let saved = crate::surface_prefs::save(&p).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_SHORTCUT_BLOCK op=write written={} blocked={} rev={} backup={} detail={:?} outcome={saved:?}",
                    out.written, out.blocked, out.rev, out.backup, out.detail
                );
                if out.written {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutsSimulateHandEdit => {
                let mut p = crate::surface_prefs::current();
                let edited = p.simulate_shortcut_hand_edit();
                let saved = crate::surface_prefs::save(&p).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_SHORTCUT_BLOCK op=simulate_hand_edit edited={edited} outcome={saved:?}"
                );
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutsRollback => {
                let mut p = crate::surface_prefs::current();
                let restored = p.rollback_shortcuts_block("");
                let saved = if restored {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("no backup".to_owned())
                };
                println!(
                    "GNOS_UX_SHORTCUT_BLOCK op=rollback restored={restored} outcome={saved:?}"
                );
                if restored {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutAdopt(index) => {
                let mut p = crate::surface_prefs::current();
                let reg = p.shortcut_registry();
                let hypr = crate::surface_prefs::read_shortcuts_host("hyprland.conf");
                let gnosix = crate::surface_prefs::read_shortcuts_host("gnosix.conf");
                let mut live = crate::shortcuts::parse_binds(&hypr);
                live.extend(crate::shortcuts::parse_binds(&gnosix));
                let rows: Vec<_> = crate::shortcuts::classify(&reg, &live)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r.state,
                            crate::shortcuts::DriftState::Conflict
                                | crate::shortcuts::DriftState::External
                                | crate::shortcuts::DriftState::Missing
                        )
                    })
                    .collect();
                let target = rows.get(usize::from(index)).cloned();
                let mut changed = false;
                let mut adopted = String::new();
                if let Some(row) = target {
                    let mut next = reg.clone();
                    if let Some(id) = crate::shortcuts::adopt(&mut next, &row) {
                        adopted = id;
                        changed = p.replace_shortcut_registry(next);
                    }
                }
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("unknown drift row".to_owned())
                };
                println!(
                    "GNOS_UX_SHORTCUT op=adopt index={index} adopted={adopted} changed={changed} outcome={outcome:?}"
                );
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutRelease(index) => {
                let mut p = crate::surface_prefs::current();
                let reg = p.shortcut_registry();
                let hypr = crate::surface_prefs::read_shortcuts_host("hyprland.conf");
                let gnosix = crate::surface_prefs::read_shortcuts_host("gnosix.conf");
                let mut live = crate::shortcuts::parse_binds(&hypr);
                live.extend(crate::shortcuts::parse_binds(&gnosix));
                let rows: Vec<_> = crate::shortcuts::classify(&reg, &live)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r.state,
                            crate::shortcuts::DriftState::Conflict
                                | crate::shortcuts::DriftState::External
                                | crate::shortcuts::DriftState::Missing
                        )
                    })
                    .collect();
                let target = rows.get(usize::from(index)).cloned();
                let mut changed = false;
                if let Some(row) = target {
                    let mut next = reg.clone();
                    crate::shortcuts::release(&mut next, &row);
                    changed = p.replace_shortcut_registry(next);
                }
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("unknown drift row".to_owned())
                };
                println!(
                    "GNOS_UX_SHORTCUT op=release index={index} changed={changed} outcome={outcome:?}"
                );
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::ShortcutsReset => {
                let mut p = crate::surface_prefs::current();
                p.reset_shortcuts();
                let outcome = crate::surface_prefs::save(&p).map_err(|e| e.to_string());
                println!("GNOS_UX_SHORTCUT action=reset outcome={outcome:?}");
                crate::surface_prefs::SettingsChanged::announce(cx);
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::MotionReset(index) => {
                let mut p = crate::surface_prefs::current();
                let changed = p.reset_motion(index);
                let outcome = if changed {
                    crate::surface_prefs::save(&p).map_err(|e| e.to_string())
                } else {
                    Err("unknown contract".to_owned())
                };
                println!(
                    "GNOS_UX_MOTION_RESET index={index} changed={changed} outcome={outcome:?}"
                );
                if changed {
                    crate::surface_prefs::SettingsChanged::announce(cx);
                }
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::Surface(setting, dir) => {
                use crate::settings_pages::SurfaceSetting as S;
                use crate::surface_prefs::{HOLD_PRESETS, OSD_DWELL_PRESETS, step_preset};
                let mut p = crate::surface_prefs::current();
                match setting {
                    S::OsdShown => p.osd_shown = !p.osd_shown,
                    S::OsdDwell => {
                        p.osd_dwell_ms = step_preset(&OSD_DWELL_PRESETS, p.osd_dwell_ms, dir)
                    }
                    S::SessionHold => {
                        p.session_hold_ms = step_preset(&HOLD_PRESETS, p.session_hold_ms, dir)
                    }
                    S::DashboardOnHover => p.dashboard_on_hover = !p.dashboard_on_hover,
                    S::DesktopClock => p.desktop_clock = !p.desktop_clock,
                    S::DesktopVisualiser => p.desktop_visualiser = !p.desktop_visualiser,
                    S::Translucent => p.material.translucent = !p.material.translucent,
                    S::ShellField => p.material.shell_field = !p.material.shell_field,
                    S::ShellOpacity => {
                        p.material.shell_opacity_pct = step_preset(
                            &crate::surface_prefs::SHELL_OPACITY_PRESETS,
                            p.material.shell_opacity_pct,
                            dir,
                        )
                    }
                    S::LayerOpacity => {
                        p.material.layer_opacity_pct = step_preset(
                            &crate::surface_prefs::LAYER_OPACITY_PRESETS,
                            p.material.layer_opacity_pct,
                            dir,
                        )
                    }
                    S::Tint => p.material.tint = p.material.tint.step(dir),
                    S::Blur => p.material.blur = !p.material.blur,
                    S::BlurMask => p.material.blur_mask = p.material.blur_mask.toggled(),
                    S::MaterialBlurRadius => {
                        let now = p.material.blur_radius_px as i32;
                        p.material.blur_radius_px =
                            (now + i32::from(dir.signum()) * 2).clamp(0, 48) as u32;
                    }
                    S::EdgeLight => {
                        let now = p.material.edge_light_bp as i32;
                        p.material.edge_light_bp =
                            (now + i32::from(dir.signum()) * 5).clamp(0, 100) as u32;
                    }
                    S::MaterialLight => {
                        let now = p.material.light_pct as i32;
                        p.material.light_pct =
                            (now + i32::from(dir.signum()) * 5).clamp(0, 100) as u32;
                    }
                    S::LightAngle => {
                        let now = p.material.light_angle_deg as i32;
                        p.material.light_angle_deg =
                            (now + i32::from(dir.signum()) * 15).rem_euclid(360) as u32;
                    }
                    S::MaterialGrain => {
                        let now = p.material.grain_bp as i32;
                        p.material.grain_bp = (now + i32::from(dir.signum())).clamp(0, 12) as u32;
                    }
                    S::MaterialGlass => {
                        let now = p.material.glass_px as i32;
                        p.material.glass_px =
                            (now + i32::from(dir.signum()) * 2).clamp(0, 24) as u32;
                    }
                    S::SurfaceOpacity(i) => {
                        if let Some((slug, _)) =
                            crate::surface_prefs::MATERIAL_SURFACES.get(usize::from(i))
                        {
                            p.material.step_surface(slug, dir);
                        }
                    }
                    S::DashboardWidth => {
                        p.dashboard_width = step_preset(
                            &crate::surface_prefs::DASHBOARD_WIDTH_PRESETS,
                            p.dashboard_width,
                            dir,
                        )
                    }
                    S::DashboardTab(i) => {
                        if let Some(tab) = crate::dashboard_panel::DashTab::ALL.get(usize::from(i))
                        {
                            let slug = tab.slug().to_owned();
                            if !p.dashboard_hidden_tabs.remove(&slug) {
                                p.dashboard_hidden_tabs.insert(slug);
                            }
                            // One tab always stays.
                            if p.dashboard_hidden_tabs.len() >= 3 {
                                p.dashboard_hidden_tabs.remove(tab.slug());
                            }
                        }
                    }
                    S::WorkspacesOpen => p.workspaces_open = p.workspaces_open.step(dir),
                    S::WorkspacesView => p.workspaces_view = p.workspaces_view.step(dir),
                    S::WorkspacesTile => {
                        p.workspaces_tile_px = step_preset(
                            &crate::surface_prefs::WORKSPACE_TILE_PRESETS,
                            p.workspaces_tile_px,
                            dir,
                        )
                    }
                    S::SurfacesMeeting => p.surfaces_meeting = p.surfaces_meeting.step(dir),
                    S::LiftPress => {
                        p.behaviour.lift_press_ms = step_preset(
                            &crate::surface_prefs::LIFT_PRESS_PRESETS,
                            p.behaviour.lift_press_ms,
                            dir,
                        )
                    }
                    S::HideReach => {
                        p.behaviour.hide_reach_px = step_preset(
                            &crate::surface_prefs::HIDE_REACH_PRESETS,
                            p.behaviour.hide_reach_px,
                            dir,
                        )
                    }
                    S::SheetDwell => {
                        p.behaviour.sheet_dwell_ms = step_preset(
                            &crate::surface_prefs::SHEET_DWELL_PRESETS,
                            p.behaviour.sheet_dwell_ms,
                            dir,
                        )
                    }
                    S::DeckRevealStrip => {
                        p.behaviour.deck_reveal_strip_px = step_preset(
                            &crate::surface_prefs::DECK_REVEAL_STRIP_PRESETS,
                            p.behaviour.deck_reveal_strip_px,
                            dir,
                        )
                    }
                    S::DeckRevealDelay => {
                        p.behaviour.deck_reveal_delay_ms = step_preset(
                            &crate::surface_prefs::DECK_REVEAL_DELAY_PRESETS,
                            p.behaviour.deck_reveal_delay_ms,
                            dir,
                        )
                    }
                    S::DeckHideDelay => {
                        p.behaviour.deck_hide_delay_ms = step_preset(
                            &crate::surface_prefs::DECK_HIDE_DELAY_PRESETS,
                            p.behaviour.deck_hide_delay_ms,
                            dir,
                        )
                    }
                    S::DictationBubble => {
                        p.dictation_bubble =
                            (p.dictation_bubble as i8 + dir.signum()).rem_euclid(3) as u32;
                    }
                    S::DictationCompanionGap => {
                        let now = p.dictation_companion_gap_px as i32;
                        p.dictation_companion_gap_px =
                            (now + i32::from(dir.signum()) * 4).clamp(8, 48) as u32;
                    }
                    S::WarmHandoff => p.behaviour.warm_handoff = !p.behaviour.warm_handoff,
                    S::Aim => p.behaviour.aim = !p.behaviour.aim,
                    S::AimSlack => {
                        p.behaviour.aim_slack_px = step_preset(
                            &crate::surface_prefs::AIM_SLACK_PRESETS,
                            p.behaviour.aim_slack_px,
                            dir,
                        )
                    }
                    S::AimSpeed => {
                        p.behaviour.aim_min_speed = step_preset(
                            &crate::surface_prefs::AIM_SPEED_PRESETS,
                            p.behaviour.aim_min_speed,
                            dir,
                        )
                    }
                    S::AimWindow => {
                        p.behaviour.aim_window_ms = step_preset(
                            &crate::surface_prefs::AIM_WINDOW_PRESETS,
                            p.behaviour.aim_window_ms,
                            dir,
                        )
                    }
                    S::TrayOnHover => p.behaviour.tray_on_hover = !p.behaviour.tray_on_hover,
                    S::ThumbnailsLive => p.thumbnails.live = !p.thumbnails.live,
                    S::ThumbnailRefresh => {
                        p.thumbnails.refresh_ms = step_preset(
                            &crate::surface_prefs::THUMBNAIL_REFRESH_PRESETS,
                            p.thumbnails.refresh_ms,
                            dir,
                        )
                    }
                    S::ThumbnailApp(index) => {
                        // Not shown: let its entry go; shown: exclude it.
                        if let Some((app, excluded_by)) =
                            self.thumbnail_apps().get(usize::from(index))
                        {
                            p.thumbnails.toggle(excluded_by.as_deref().unwrap_or(app));
                        }
                    }
                    S::LaunchFeedback => {
                        p.behaviour.launch_feedback_s = step_preset(
                            &crate::surface_prefs::LAUNCH_FEEDBACK_PRESETS,
                            p.behaviour.launch_feedback_s,
                            dir,
                        )
                    }
                    S::Dwell(module) => {
                        if let Some(t) = p.behaviour.timing_mut(module) {
                            t.dwell_ms =
                                step_preset(&crate::surface_prefs::DWELL_PRESETS, t.dwell_ms, dir);
                        }
                    }
                    S::Grace(module) => {
                        if let Some(t) = p.behaviour.timing_mut(module) {
                            t.grace_ms =
                                step_preset(&crate::surface_prefs::GRACE_PRESETS, t.grace_ms, dir);
                        }
                    }
                    S::WorkspacesWindows => {
                        p.workspaces_windows = step_preset(
                            &crate::surface_prefs::WORKSPACE_WINDOWS_PRESETS,
                            p.workspaces_windows,
                            dir,
                        )
                    }
                    S::ClockScale => {
                        p.clock_scale_pct = step_preset(
                            &crate::surface_prefs::MODULE_SCALE_PRESETS,
                            p.clock_scale_pct,
                            dir,
                        )
                    }
                    S::ClockDate => p.clock_date = !p.clock_date,
                    S::ClockSeconds => p.clock_seconds = !p.clock_seconds,
                    S::VisualiserScale => {
                        p.visualiser_scale_pct = step_preset(
                            &crate::surface_prefs::MODULE_SCALE_PRESETS,
                            p.visualiser_scale_pct,
                            dir,
                        )
                    }
                    S::BarFitHide => {
                        p.bar_fit.hide_what_does_not_fit = !p.bar_fit.hide_what_does_not_fit
                    }
                    S::BarGiveWay(i) => {
                        if let Some((slug, _)) =
                            crate::surface_prefs::BAR_MODULES.get(usize::from(i))
                        {
                            p.bar_fit.move_module(slug, dir);
                        }
                    }
                    S::Tile(i) => {
                        if let Some(kind) = ToggleKind::ALL.get(usize::from(i)) {
                            let slug = kind.slug().to_owned();
                            if !p.hidden_tiles.remove(&slug) {
                                p.hidden_tiles.insert(slug);
                            }
                        }
                    }
                    S::BarLayoutLocked => p.bar_layout_locked = !p.bar_layout_locked,
                    S::AppstackCloseOnLaunch => {
                        p.appstack.close_on_launch = !p.appstack.close_on_launch
                    }
                    S::AppstackKeepOnHand => p.appstack.keep_on_hand = !p.appstack.keep_on_hand,
                    S::AppstackShowOpen => p.appstack.show_open = !p.appstack.show_open,
                    S::AppstackAppShown(i) => {
                        let catalog =
                            crate::settings_pages::appstack_catalog(&self.product_runtime);
                        if let Some((id, _)) = catalog.get(usize::from(i)) {
                            let id = id.clone();
                            if !p.appstack.hidden_apps.remove(&id) {
                                p.appstack.hidden_apps.insert(id);
                            }
                        }
                    }
                    S::BarThickness => {
                        let now = p.bar.thickness_px as i32 + i32::from(dir.signum());
                        p.bar.thickness_px = now.clamp(40, 72) as u32;
                    }
                    S::BarRevealReserves => p.bar.reveal_reserves = !p.bar.reveal_reserves,
                    S::BarHideMs => {
                        let now = p.bar.hide_ms as i32 + i32::from(dir.signum()) * 50;
                        p.bar.hide_ms = now.clamp(0, 2000) as u32;
                    }
                    S::BarPanelDwellMs => {
                        let now = p.bar.panel_dwell_ms as i32 + i32::from(dir.signum()) * 20;
                        p.bar.panel_dwell_ms = now.clamp(0, 800) as u32;
                    }
                    S::CornerSnap => p.bar.corner_snap = !p.bar.corner_snap,
                    S::CornerSnapPx => {
                        let now = p.bar.corner_snap_px as i32 + i32::from(dir.signum()) * 2;
                        p.bar.corner_snap_px = now.clamp(0, 120) as u32;
                    }
                    S::EnvGlide => p.bar.env_glide = !p.bar.env_glide,
                    S::BarBumps => p.bar.bumps = !p.bar.bumps,
                    S::BarDirect => p.bar.direct = !p.bar.direct,
                    S::BarBud => p.bar.bud = !p.bar.bud,
                    S::BarDrops => p.bar.drops = !p.bar.drops,
                    S::MaterialSpringPreset => p.material_spring.step_preset(),
                    S::MaterialStiffness => p.material_spring.step_stiffness(dir),
                    S::MaterialDamping => p.material_spring.step_damping(dir),
                    S::MaterialMass => p.material_spring.step_mass(dir),
                    S::ShapeJointFillet => p.shape.step_joint_fillet(dir),
                    S::Round => p.shape.step_round(dir),
                    S::DeckGap => p.shape.step_deck_gap(dir),
                    S::DeckPad => p.shape.step_deck_pad(dir),
                    S::FrameThickness => p.shape.step_frame_thickness(dir),
                    S::FrameRounding => p.shape.step_frame_rounding(dir),
                    S::HoleCorner => p.shape.step_hole_corner(),
                    S::DeckCardSize => {
                        let step = i32::from(dir.signum());
                        let now = p.deck_look.card_size_px as i32;
                        p.deck_look.card_size_px = (now + step).clamp(36, 72) as u32;
                    }
                    S::DeckCardTab => p.deck_look.card_tab = !p.deck_look.card_tab,
                    S::DeckReserve => p.deck_look.reserve_deck = !p.deck_look.reserve_deck,
                    S::DeckTokStack => p.deck_look.tok_stack = !p.deck_look.tok_stack,
                    S::DeckCtxShare => {
                        let step = i32::from(dir.signum()) * 5;
                        let now = p.deck_look.ctx_share_bp as i32;
                        p.deck_look.ctx_share_bp = (now + step).clamp(30, 90) as u32;
                    }
                    S::DeckTabHeight => {
                        let step = i32::from(dir.signum());
                        let now = p.deck_look.tab_height_px as i32;
                        p.deck_look.tab_height_px = (now + step).clamp(18, 40) as u32;
                    }
                    S::DeckModuleScale => {
                        let step = i32::from(dir.signum()) * 2;
                        let now = p.deck_look.module_scale_bp as i32;
                        p.deck_look.module_scale_bp = (now + step).clamp(40, 100) as u32;
                    }
                    S::DeckFanArc => {
                        let step = i32::from(dir.signum()) * 5;
                        let now = p.deck_look.fan_arc_bp as i32;
                        p.deck_look.fan_arc_bp = (now + step).clamp(0, 100) as u32;
                    }
                    S::DeckFanRotation => {
                        let step = i32::from(dir.signum());
                        let now = p.deck_look.fan_rotation_deg as i32;
                        p.deck_look.fan_rotation_deg = (now + step).clamp(0, 20) as u32;
                    }
                    S::DeckFanLift => {
                        let step = i32::from(dir.signum());
                        let now = p.deck_look.fan_lift_px as i32;
                        p.deck_look.fan_lift_px = (now + step).clamp(0, 30) as u32;
                    }
                    S::MotionRetile => p.step_motion_retile(dir),
                    S::MotionDuration(index) => {
                        p.step_motion_duration(index, dir);
                    }
                    S::DeckCardForm
                    | S::DeckCardFace
                    | S::DeckModuleForm
                    | S::DeckComposition
                    | S::DeckGroups
                    | S::BarSpread
                    | S::BarReveal
                    | S::BarPanels
                    | S::BarPanelOpen
                    | S::LogoAnim
                    | S::ExtrudeStyle
                    | S::ExtrudeContent
                    | S::MatterRender
                    | S::MotionPath(_)
                    | S::MotionTurn(_) => {}
                }
                let outcome = crate::surface_prefs::save(&p).map_err(|e| e.to_string());
                println!("GNOS_UX_SETTINGS_LIVE surface={setting:?} dir={dir} outcome={outcome:?}");
                // Every output follows at once, this one included.
                crate::surface_prefs::SettingsChanged::announce(cx);
                self.refresh_settings_lines(cx);
            }
            LiveControl::SurfaceChoice(setting, choice) => {
                use crate::settings_pages::SurfaceSetting as S;
                let mut p = crate::surface_prefs::current();
                let known = match setting {
                    S::Tint => {
                        if let Some(tint) =
                            crate::surface_prefs::Tint::APPEARANCE.get(usize::from(choice))
                        {
                            p.material.tint = *tint;
                        }
                        true
                    }
                    S::DeckCardForm => {
                        if let Some(form) =
                            crate::surface_prefs::CardForm::ALL.get(usize::from(choice))
                        {
                            p.deck_look.card_form = *form;
                        }
                        true
                    }
                    S::DeckCardFace => {
                        if let Some(face) =
                            crate::surface_prefs::CardFace::ALL.get(usize::from(choice))
                        {
                            p.deck_look.card_face = *face;
                        }
                        true
                    }
                    S::DeckModuleForm => {
                        if let Some(form) =
                            crate::surface_prefs::ModuleForm::ALL.get(usize::from(choice))
                        {
                            p.deck_look.module_form = *form;
                        }
                        true
                    }
                    S::DeckComposition => {
                        if let Some(composition) =
                            crate::surface_prefs::DeckComposition::ALL.get(usize::from(choice))
                        {
                            p.deck_look.composition = *composition;
                        }
                        true
                    }
                    S::DeckGroups => {
                        if let Some(groups) =
                            crate::surface_prefs::DeckGroups::ALL.get(usize::from(choice))
                        {
                            p.deck_look.deck_groups = *groups;
                        }
                        true
                    }
                    S::MaterialSpringPreset => {
                        if let Some(preset) =
                            crate::surface_prefs::MaterialSpring::ALL.get(usize::from(choice))
                        {
                            p.material_spring.preset = *preset;
                        }
                        true
                    }
                    S::HoleCorner => {
                        use crate::surface_prefs::HoleCorner;
                        if let Some(corner) =
                            [HoleCorner::Circular, HoleCorner::Continuous].get(usize::from(choice))
                        {
                            p.shape.hole_corner = *corner;
                        }
                        true
                    }
                    S::BarSpread => {
                        if let Some(choice) =
                            crate::surface_prefs::BarSpread::ALL.get(usize::from(choice))
                        {
                            p.bar.spread = *choice;
                        }
                        true
                    }
                    S::BarReveal => {
                        if let Some(choice) =
                            crate::surface_prefs::BarRevealMode::ALL.get(usize::from(choice))
                        {
                            p.bar.reveal = *choice;
                        }
                        true
                    }
                    S::BarPanels => {
                        if let Some(choice) =
                            crate::surface_prefs::BarPanelsMode::ALL.get(usize::from(choice))
                        {
                            p.bar.panels = *choice;
                        }
                        true
                    }
                    S::BarPanelOpen => {
                        if let Some(choice) =
                            crate::surface_prefs::BarPanelOpenMode::ALL.get(usize::from(choice))
                        {
                            p.bar.panel_open = *choice;
                        }
                        true
                    }
                    S::LogoAnim => {
                        if let Some(choice) =
                            crate::surface_prefs::LogoAnim::ALL.get(usize::from(choice))
                        {
                            p.bar.logo_anim = *choice;
                        }
                        true
                    }
                    S::ExtrudeStyle => {
                        if let Some(style) =
                            crate::surface_prefs::ExtrudeStyle::ALL.get(usize::from(choice))
                        {
                            p.extrude_style = *style;
                        }
                        true
                    }
                    S::ExtrudeContent => {
                        if let Some(content) =
                            crate::surface_prefs::ExtrudeContent::ALL.get(usize::from(choice))
                        {
                            p.extrude_content = *content;
                        }
                        true
                    }
                    S::MatterRender => {
                        if let Some(render) =
                            crate::surface_prefs::MatterRender::ALL.get(usize::from(choice))
                        {
                            p.matter_render = *render;
                        }
                        true
                    }
                    S::MotionPath(index) => p.set_motion_path(index, choice),
                    S::MotionTurn(index) => p.set_motion_turn(index, choice),
                    _ => false,
                };
                if known {
                    let outcome = crate::surface_prefs::save(&p).map_err(|e| e.to_string());
                    println!(
                        "GNOS_UX_SETTINGS_LIVE surface={setting:?} choice={choice} outcome={outcome:?}"
                    );
                    crate::surface_prefs::SettingsChanged::announce(cx);
                    self.refresh_settings_lines(cx);
                }
            }
            LiveControl::WallpaperEnabled
            | LiveControl::WallpaperPicture(_)
            | LiveControl::WallpaperFit => {
                let mut prefs = crate::wallpaper::load();
                match control {
                    LiveControl::WallpaperEnabled => prefs.enabled = !prefs.enabled,
                    LiveControl::WallpaperFit => prefs.fit = prefs.fit.next(),
                    LiveControl::WallpaperPicture(dir) => {
                        let list = prefs
                            .folder()
                            .map(|f| crate::wallpaper::pictures(&f).list)
                            .unwrap_or_default();
                        let current = prefs.picture();
                        if let Some(next) =
                            crate::wallpaper::step_picture(&list, current.as_deref(), dir)
                        {
                            prefs.picture = Some(next);
                        }
                    }
                    _ => {}
                }
                let outcome = crate::wallpaper::save(&prefs).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_SETTINGS_LIVE wallpaper enabled={} fit={:?} outcome={outcome:?}",
                    prefs.enabled, prefs.fit
                );
                // Every output follows at once, this one included.
                crate::surface_prefs::SettingsChanged::announce(cx);
                self.refresh_settings_lines(cx);
            }
            LiveControl::BarSide(choice) => {
                use crate::product_preferences::BarEdgePreference;
                let edge = match choice {
                    0 => BarEdgePreference::Left,
                    1 => BarEdgePreference::Top,
                    2 => BarEdgePreference::Right,
                    _ => BarEdgePreference::Bottom,
                };
                #[cfg(feature = "r12-production-client")]
                {
                    let session = crate::product_profile::ProfileSession::shared(cx);
                    session.update(cx, |session, cx| session.select(edge, cx));
                }
                println!("GNOS_UX_SETTINGS_LIVE bar_side={edge:?}");
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::Language => {
                // The system's, then each shipped language, round again.
                let current = gnos_i18n::load_choice().language;
                let codes: Vec<Option<String>> = std::iter::once(None)
                    .chain(
                        gnos_i18n::LANGUAGES
                            .iter()
                            .map(|(c, _)| Some((*c).to_owned())),
                    )
                    .collect();
                let at = codes.iter().position(|c| *c == current).unwrap_or(0);
                let next = codes[(at + 1) % codes.len()].clone();
                let mut choice = gnos_i18n::load_choice();
                choice.language = next.clone();
                let outcome = gnos_i18n::save_choice(&choice).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_SETTINGS_LIVE language={next:?} active={} outcome={outcome:?}",
                    gnos_i18n::language()
                );
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::Region => {
                // The system's, then each shipped region, round again.
                let current = gnos_i18n::load_choice().region;
                let codes: Vec<Option<String>> = std::iter::once(None)
                    .chain(
                        gnos_i18n::REGIONS
                            .iter()
                            .map(|(c, _)| Some((*c).to_owned())),
                    )
                    .collect();
                let at = codes.iter().position(|c| *c == current).unwrap_or(0);
                let next = codes[(at + 1) % codes.len()].clone();
                let mut choice = gnos_i18n::load_choice();
                choice.region = next.clone();
                let outcome = gnos_i18n::save_choice(&choice).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_SETTINGS_LIVE region={next:?} active={} outcome={outcome:?}",
                    gnos_i18n::region()
                );
                self.refresh_settings_lines(cx);
                cx.notify();
            }
            LiveControl::KeyboardPicker
            | LiveControl::KeyboardChoose(_)
            | LiveControl::KeyboardClear => {
                #[cfg(feature = "r12-production-client")]
                self.settings_keyboard_control(control, cx);
            }
            LiveControl::ReducedMotion | LiveControl::ReducedMotionSet(_) => {
                #[cfg(feature = "r12-production-client")]
                self.settings_motion_control(control, cx);
            }
            LiveControl::DefaultApp(index) => {
                use gnosix_application_catalog::defaults::{
                    DefaultRole, candidates, mimeapps_default, mimeapps_path, set_default,
                };
                let Some(role) = DefaultRole::ALL.get(usize::from(index)).copied() else {
                    return;
                };
                let Some(path) = mimeapps_path() else {
                    return;
                };
                let catalog = self.product_runtime.application_catalog();
                let choices = candidates(catalog, role);
                if choices.is_empty() {
                    return;
                }
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                let current = mimeapps_default(&text, role.types()[0]);
                let at = choices
                    .iter()
                    .position(|a| Some(a.id.as_str()) == current.as_deref());
                let next = choices[at.map_or(0, |i| (i + 1) % choices.len())];
                let id = next.id.as_str().to_owned();
                let outcome = set_default(&path, role, &id).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_SETTINGS_LIVE default_app role={role:?} app={id} outcome={outcome:?}"
                );
                self.refresh_settings_lines(cx);
            }
            LiveControl::NotificationToast(dir) => {
                let mut prefs = self.notification_prefs();
                prefs.toast_secs = prefs.stepped_toast(dir);
                self.notification_prefs_store(prefs, cx);
            }
            LiveControl::NotificationCritical => {
                let mut prefs = self.notification_prefs();
                prefs.critical_through_dnd = !prefs.critical_through_dnd;
                self.notification_prefs_store(prefs, cx);
            }
            LiveControl::NotificationApp(index) => {
                let apps = self.notification_apps(cx);
                let Some(app) = apps.get(usize::from(index)) else {
                    return;
                };
                let mut prefs = self.notification_prefs();
                let next = prefs.rule(app).next();
                if next == gnos_notifications::prefs::AppRule::Show {
                    prefs.apps.remove(app);
                } else {
                    prefs.apps.insert(app.clone(), next);
                }
                self.notification_prefs_store(prefs, cx);
            }
            LiveControl::Display(index, setting, dir) => {
                if self.utilities_state.display_busy {
                    return;
                }
                let Some(spec) = gnos_utilities::next_spec(
                    &self.utilities_state.displays,
                    usize::from(index),
                    setting,
                    dir,
                ) else {
                    return;
                };
                if self.utilities_state.display_revert.is_none() {
                    let previous = self
                        .utilities_state
                        .displays
                        .iter()
                        .map(gnos_utilities::DisplaySpec::of)
                        .collect();
                    self.utilities_state.display_revert =
                        Some((previous, Instant::now() + Duration::from_secs(15)));
                    self.display_countdown(cx);
                } else if let Some((_, at)) = self.utilities_state.display_revert.as_mut() {
                    // Another change: the confirmation starts again.
                    *at = Instant::now() + Duration::from_secs(15);
                }
                println!(
                    "GNOS_UX_SETTINGS_LIVE display_change output={} setting={setting:?} dir={dir}",
                    spec.output
                );
                self.display_apply(vec![spec], "applied", cx);
            }
            LiveControl::DisplayKeep => {
                if self.utilities_state.display_revert.take().is_none() {
                    return;
                }
                if self.utilities_state.display_busy {
                    self.utilities_state.display_keep_pending = true;
                    println!("GNOS_UX_SETTINGS_LIVE display=keep_pending");
                } else {
                    self.display_keep(cx);
                }
            }
            LiveControl::DisplayRevert => {
                if let Some((previous, _)) = self.utilities_state.display_revert.take() {
                    self.display_apply(previous, "reverted", cx);
                }
            }
            LiveControl::WifiPassword(index) => {
                if let Some(network) = self.utilities_state.wifi.get(usize::from(index)).cloned() {
                    self.utilities_state.prompt = Some(WifiPrompt {
                        network,
                        text: String::new(),
                    });
                    println!("GNOS_UX_SETTINGS_LIVE prompt=opened");
                }
            }
            LiveControl::DefaultDevice(id, kind) => {
                let target = crate::product_audio_action::ExactAudioEndpointRef { id, kind };
                if let Some(audio) = self.audio_interaction_readonly(cx) {
                    let intent = crate::product_audio_action::AudioIntent::SelectDefault { target };
                    println!("GNOS_UX_UXE01_AUDIO_INTENT intent={intent:?}");
                    (audio.dispatch)(cx, intent);
                }
            }
            LiveControl::PowerProfile => {
                let gnos_power::PowerSnapshot::Profile(profile) = self.product_runtime.power()
                else {
                    return;
                };
                let next = gnos_power::next_profile(profile);
                cx.spawn(async move |_, _| {
                    let outcome = match zbus::Connection::system().await {
                        Ok(bus) => gnos_power::request_profile(&bus, next).await,
                        Err(error) => Err(error.to_string()),
                    };
                    println!(
                        "GNOS_UX_SETTINGS_LIVE power_profile={} outcome={}",
                        gnos_power::profile_name(next),
                        outcome.err().unwrap_or_else(|| "Sent".to_owned())
                    );
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// RAIL-01: the brightness entry for `output` (a display on that
    /// connector), else a backlight, else the first.
    pub(super) fn utilities_brightness_target(&self, output: Option<&str>) -> Option<usize> {
        let entries = &self.utilities_state.brightness;
        let on_output = output.and_then(|output| {
            entries.iter().position(|e| match &e.target {
                BrightnessTarget::Display(d) => d
                    .connector
                    .as_deref()
                    .is_some_and(|c| c == output || c.ends_with(&format!("-{output}"))),
                BrightnessTarget::Backlight(_) => false,
            })
        });
        on_output
            .or_else(|| {
                entries
                    .iter()
                    .position(|e| matches!(e.target, BrightnessTarget::Backlight(_)))
            })
            .or((!entries.is_empty()).then_some(0))
    }

    /// RAIL-01: an entry's level in percent, when known and not changing.
    pub(super) fn utilities_brightness_percent(&self, index: usize) -> Option<u8> {
        let entry = self.utilities_state.brightness.get(index)?;
        (!entry.pending).then_some(())?;
        entry.level.map(|level| level.percent())
    }

    pub(super) fn utilities_detect_brightness(&mut self, cx: &mut Context<Self>) {
        self.detect_brightness(cx);
    }

    pub(super) fn utilities_set_brightness(
        &mut self,
        index: usize,
        percent: u8,
        cx: &mut Context<Self>,
    ) {
        self.utilities_brightness(index, percent, cx);
    }

    fn utilities_brightness(&mut self, index: usize, percent: u8, cx: &mut Context<Self>) {
        let Some(entry) = self.utilities_state.brightness.get_mut(index) else {
            return;
        };
        entry.pending = true;
        let target = entry.target.clone();
        let observed = entry.level;
        println!(
            "GNOS_UX_UTILITIES_REQUEST power=brightness{index} percent={percent} outcome=Sent"
        );
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    match &target {
                        BrightnessTarget::Display(display) => {
                            let outcome = gnos_utilities::request_display(display, observed, percent);
                            (outcome, gnos_utilities::read_display(display).ok())
                        }
                        BrightnessTarget::Backlight(backlight) => {
                            let outcome = block_on(async {
                                match zbus::Connection::system().await {
                                    Ok(c) => {
                                        gnos_utilities::request_backlight(&c, backlight, percent)
                                            .await
                                    }
                                    Err(e) => gnos_utilities::BrightnessOutcome::Failed(e.to_string()),
                                }
                            })
                            .unwrap_or(gnos_utilities::BrightnessOutcome::Failed("No runtime".into()));
                            let level = gnos_utilities::read_backlights(&backlight_root())
                                .into_iter()
                                .find(|b| b.name == backlight.name)
                                .map(|b| b.level);
                            (outcome, level)
                        }
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let (outcome, level) = result;
                println!(
                    "GNOS_UX_UTILITIES_REQUEST power=brightness{index} percent={percent} outcome={outcome:?} observed={}",
                    level.map_or("none".to_owned(), |l| l.percent().to_string())
                );
                let mut observed = None;
                if let Some(entry) = view.utilities_state.brightness.get_mut(index) {
                    entry.pending = false;
                    if level.is_some() {
                        entry.level = level;
                    }
                    observed = entry.level.map(|l| (entry.label(), l.percent()));
                }
                // SURF-01C: an observed level (the OSD gives way to the
                // open panel, but remembers it).
                if let Some((label, percent)) = observed {
                    view.observe_osd_brightness(label, percent, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
