//! ADR-027: the shell side of the window → card gesture.
//!
//! The Hyprland bind (`SUPER+CTRL + mouse:272`) runs
//! `gnosix-window-card-helper hold`. The helper resolves the window under the
//! pointer, tracks the left button / modifier / Escape events on evdev,
//! follows the cursor through Hyprland and streams JSON lines to the shell's
//! Unix socket (`$XDG_RUNTIME_DIR/gnosix/window-card.sock`). This module owns
//! the one shared gesture state across outputs/scenes and parses those lines;
//! the scene advances the pure `WindowCardGesture`, paints the arming ring and
//! the held card, stashes/restores the window on grab/drop.

use crate::window_card_gesture::{GesturePhase, GestureResult, WindowCardGesture};
use futures::channel::mpsc as async_mpsc;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

/// Default arming hold duration in ms (the ring's time). An explicit
/// `GNOSIX_WINDOW_CARD_HOLD_MS` overrides it for qualification and tests.
pub const DEFAULT_HOLD_MS: u64 = 650;

pub fn hold_ms() -> u64 {
    std::env::var("GNOSIX_WINDOW_CARD_HOLD_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|ms| (100..=5_000).contains(ms))
        .unwrap_or(DEFAULT_HOLD_MS)
}

/// The open window resolved by the helper under the pointer at arming time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowCardTarget {
    pub class: String,
    pub title: String,
    pub address: String,
}

impl WindowCardTarget {
    pub fn label(&self) -> &str {
        if self.title.trim().is_empty() {
            &self.class
        } else {
            &self.title
        }
    }
}

/// Where a released held card lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowCardDropTarget {
    /// Released over empty desktop / a window: the window unfolds back.
    Desktop,
    /// Released over the Deck or its cache handle: it stays in the cache.
    Deck,
}

/// What the scene paints for the active gesture.
#[derive(Clone, Debug)]
pub struct WindowCardView {
    pub phase: GesturePhase,
    pub progress: f32,
    /// Absolute compositor cursor position (logical pixels).
    pub pointer: (f32, f32),
    pub target: Option<WindowCardTarget>,
    pub drop_target: WindowCardDropTarget,
}

impl WindowCardView {
    pub fn is_active(&self) -> bool {
        self.phase != GesturePhase::Idle
    }
}

/// A machine result with the window and the current drop target.
#[derive(Clone, Debug)]
pub struct WindowCardOutcome {
    pub result: GestureResult,
    pub target: Option<WindowCardTarget>,
    pub drop_target: WindowCardDropTarget,
}

/// An event sent by the helper over the Unix socket.
#[derive(Clone, Debug, PartialEq)]
pub enum WindowCardEvent {
    Press {
        target: WindowCardTarget,
        x: f32,
        y: f32,
    },
    Move {
        x: f32,
        y: f32,
    },
    LeftUp,
    ModUp,
    RightClick,
    Escape,
}

pub fn parse_event(line: &str) -> Option<WindowCardEvent> {
    let value: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    match value.get("event")?.as_str()? {
        "press" => Some(WindowCardEvent::Press {
            target: WindowCardTarget {
                class: value.get("class")?.as_str()?.to_owned(),
                title: value.get("title")?.as_str()?.to_owned(),
                address: value.get("address")?.as_str()?.to_owned(),
            },
            x: value.get("x")?.as_f64()? as f32,
            y: value.get("y")?.as_f64()? as f32,
        }),
        "move" => Some(WindowCardEvent::Move {
            x: value.get("x")?.as_f64()? as f32,
            y: value.get("y")?.as_f64()? as f32,
        }),
        "left_up" => Some(WindowCardEvent::LeftUp),
        "mod_up" => Some(WindowCardEvent::ModUp),
        "right_click" => Some(WindowCardEvent::RightClick),
        "escape" => Some(WindowCardEvent::Escape),
        _ => None,
    }
}

struct WindowCardState {
    gesture: WindowCardGesture,
    target: Option<WindowCardTarget>,
    pointer: (f32, f32),
    started: Option<Instant>,
    drop_target: WindowCardDropTarget,
}

/// The one gesture state shared by every output/scene.
#[derive(Clone)]
pub struct GlobalWindowCard {
    inner: Arc<Mutex<WindowCardState>>,
}

impl GlobalWindowCard {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(WindowCardState {
                gesture: WindowCardGesture::new(DEFAULT_HOLD_MS),
                target: None,
                pointer: (0.0, 0.0),
                started: None,
                drop_target: WindowCardDropTarget::Desktop,
            })),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, WindowCardState> {
        match self.inner.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn outcome_locked(
        state: &WindowCardState,
        result: GestureResult,
        clear: bool,
    ) -> WindowCardOutcome {
        let target = state.target.clone();
        if clear {
            // The caller owns the returned target; reset after releasing.
            let _ = state;
        }
        WindowCardOutcome {
            result,
            target,
            drop_target: state.drop_target,
        }
    }

    fn clear_locked(state: &mut WindowCardState) {
        state.target = None;
        state.started = None;
        state.pointer = (0.0, 0.0);
        state.drop_target = WindowCardDropTarget::Desktop;
    }

    pub fn view(&self) -> WindowCardView {
        let state = self.lock();
        WindowCardView {
            phase: state.gesture.phase(),
            progress: state.gesture.progress(),
            pointer: state.pointer,
            target: state.target.clone(),
            drop_target: state.drop_target,
        }
    }

    pub fn is_active(&self) -> bool {
        self.lock().gesture.phase() != GesturePhase::Idle
    }

    pub fn phase(&self) -> GesturePhase {
        self.lock().gesture.phase()
    }

    pub fn pointer(&self) -> (f32, f32) {
        self.lock().pointer
    }

    pub fn set_drop_target(&self, target: WindowCardDropTarget) {
        let mut state = self.lock();
        if state.gesture.phase() != GesturePhase::Idle {
            state.drop_target = target;
        }
    }

    pub fn move_pointer(&self, x: f32, y: f32) {
        let mut state = self.lock();
        if state.gesture.phase() != GesturePhase::Idle {
            state.pointer = (x, y);
        }
    }

    /// Helper reported SUPER+CTRL+left press on `target`.
    pub fn press(&self, target: WindowCardTarget, x: f32, y: f32) -> WindowCardOutcome {
        let mut state = self.lock();
        if state.gesture.phase() != GesturePhase::Idle {
            return Self::outcome_locked(&state, GestureResult::None, false);
        }
        let hold = hold_ms();
        state.gesture = WindowCardGesture::new(hold);
        state.target = Some(target.clone());
        state.pointer = (x, y);
        state.started = Some(Instant::now());
        state.drop_target = WindowCardDropTarget::Desktop;
        let result = state.gesture.press(Some(&target.address), true, true, true);
        Self::outcome_locked(&state, result, false)
    }

    /// Advance the arming ring to `now`.
    pub fn tick(&self, now: Instant) -> WindowCardOutcome {
        let mut state = self.lock();
        if state.gesture.phase() != GesturePhase::Arming {
            return Self::outcome_locked(&state, GestureResult::None, false);
        }
        let elapsed = state.started.map_or(0, |started| {
            now.saturating_duration_since(started).as_millis() as u64
        });
        let result = state.gesture.tick(elapsed);
        let terminal = matches!(result, GestureResult::Cancelled { .. });
        let outcome = Self::outcome_locked(&state, result, terminal);
        if terminal {
            Self::clear_locked(&mut state);
        }
        outcome
    }

    pub fn modifiers_up(&self) -> WindowCardOutcome {
        let mut state = self.lock();
        let result = state.gesture.modifiers(false, false);
        let cancelled = matches!(result, GestureResult::Cancelled { .. });
        let outcome = Self::outcome_locked(&state, result, cancelled);
        if cancelled {
            Self::clear_locked(&mut state);
        }
        outcome
    }

    pub fn left_up(&self) -> WindowCardOutcome {
        let mut state = self.lock();
        let result = state.gesture.release_left();
        let terminal = matches!(
            result,
            GestureResult::Dropped { .. } | GestureResult::Cancelled { .. }
        );
        let outcome = Self::outcome_locked(&state, result, terminal);
        if terminal {
            Self::clear_locked(&mut state);
        }
        outcome
    }

    pub fn right_click(&self) -> WindowCardOutcome {
        let mut state = self.lock();
        let result = state.gesture.right_click();
        let terminal = matches!(result, GestureResult::Stashed { .. });
        let outcome = Self::outcome_locked(&state, result, terminal);
        if terminal {
            Self::clear_locked(&mut state);
        }
        outcome
    }

    pub fn escape(&self) -> WindowCardOutcome {
        let mut state = self.lock();
        let result = state.gesture.escape();
        let terminal = matches!(
            result,
            GestureResult::Cancelled { .. } | GestureResult::Escaped { .. }
        );
        let outcome = Self::outcome_locked(&state, result, terminal);
        if terminal {
            Self::clear_locked(&mut state);
        }
        outcome
    }
}

impl Default for GlobalWindowCard {
    fn default() -> Self {
        Self::new()
    }
}

/// The one gesture every SceneHost shares in this process.
pub fn shared_window_card() -> GlobalWindowCard {
    static SHARED: OnceLock<GlobalWindowCard> = OnceLock::new();
    SHARED.get_or_init(GlobalWindowCard::new).clone()
}

/// `$XDG_RUNTIME_DIR/gnosix/window-card.sock` (fallback `/tmp`).
pub fn window_card_socket_path() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"));
    base.join("gnosix").join("window-card.sock")
}

fn spawn_server(tx: async_mpsc::UnboundedSender<String>) {
    use std::os::unix::net::{UnixListener, UnixStream};
    let path = window_card_socket_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // Another shell process may already own the socket; leave it alone.
    if UnixStream::connect(&path).is_ok() {
        return;
    }
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        return;
    };
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                continue;
            };
            let tx = tx.clone();
            std::thread::spawn(move || {
                let reader = BufReader::new(stream);
                for line in reader.lines() {
                    let Ok(line) = line else {
                        break;
                    };
                    let line = line.trim().to_owned();
                    if line.is_empty() {
                        continue;
                    }
                    if tx.unbounded_send(line).is_err() {
                        break;
                    }
                }
            });
        }
    });
}

/// Start (once per process) the gesture Unix socket server and return its
/// receiver to the GPUI event task. Later calls return `None`.
pub fn ensure_window_card_server() -> Option<async_mpsc::UnboundedReceiver<String>> {
    static OWNER: OnceLock<Mutex<Option<async_mpsc::UnboundedReceiver<String>>>> = OnceLock::new();
    let cell = OWNER.get_or_init(|| {
        let (tx, rx) = async_mpsc::unbounded();
        spawn_server(tx);
        Mutex::new(Some(rx))
    });
    match cell.lock() {
        Ok(mut guard) => guard.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn target() -> WindowCardTarget {
        WindowCardTarget {
            class: "org.freedesktop.weston.wayland-terminal".to_owned(),
            title: "term".to_owned(),
            address: "0xabc".to_owned(),
        }
    }

    #[test]
    fn the_shared_gesture_arms_ticks_grabs_and_keeps_the_card_after_modifiers_go() {
        let card = GlobalWindowCard::new();
        assert!(!card.is_active());
        let armed = card.press(target(), 100.0, 200.0);
        assert!(matches!(armed.result, GestureResult::Armed { .. }));
        assert_eq!(card.phase(), GesturePhase::Arming);
        let started = card.lock().started.expect("started");
        assert!(matches!(
            card.tick(started + Duration::from_millis(100)).result,
            GestureResult::Progress { .. }
        ));
        assert!(matches!(
            card.tick(started + Duration::from_millis(hold_ms())).result,
            GestureResult::Grabbed { .. }
        ));
        assert_eq!(card.phase(), GesturePhase::Grabbed);
        // Modifiers released after the card is taken: still grabbed.
        assert_eq!(card.modifiers_up().result, GestureResult::None);
        assert_eq!(card.phase(), GesturePhase::Grabbed);
        card.move_pointer(300.0, 400.0);
        assert_eq!(card.view().pointer, (300.0, 400.0));
        card.set_drop_target(WindowCardDropTarget::Deck);
        let dropped = card.left_up();
        assert!(matches!(dropped.result, GestureResult::Dropped { .. }));
        assert_eq!(dropped.drop_target, WindowCardDropTarget::Deck);
        assert_eq!(dropped.target.expect("target").class, target().class);
        assert!(!card.is_active());
    }

    #[test]
    fn releasing_a_modifier_while_arming_cancels_and_clears_the_target() {
        let card = GlobalWindowCard::new();
        card.press(target(), 10.0, 20.0);
        let outcome = card.modifiers_up();
        assert!(matches!(outcome.result, GestureResult::Cancelled { .. }));
        assert_eq!(card.phase(), GesturePhase::Idle);
        assert!(card.view().target.is_none());
        // A fresh press can arm afterwards.
        assert!(matches!(
            card.press(target(), 10.0, 20.0).result,
            GestureResult::Armed { .. }
        ));
    }

    #[test]
    fn right_click_after_grab_stashes_and_escape_abandons() {
        let card = GlobalWindowCard::new();
        card.press(target(), 1.0, 2.0);
        let started = card.lock().started.expect("started");
        card.tick(started + Duration::from_millis(hold_ms()));
        let outcome = card.right_click();
        assert!(matches!(outcome.result, GestureResult::Stashed { .. }));
        assert!(!card.is_active());
        assert_eq!(card.view().drop_target, WindowCardDropTarget::Desktop);

        card.press(target(), 1.0, 2.0);
        let started = card.lock().started.expect("started");
        card.tick(started + Duration::from_millis(hold_ms()));
        let outcome = card.escape();
        assert!(matches!(outcome.result, GestureResult::Escaped { .. }));
        assert!(!card.is_active());
    }

    #[test]
    fn helper_lines_parse_into_typed_events() {
        let press = r#"{"event":"press","x":12.5,"y":34,"class":"kitty","title":"a \"quoted\" term","address":"0x1"}"#;
        assert_eq!(
            parse_event(press),
            Some(WindowCardEvent::Press {
                target: WindowCardTarget {
                    class: "kitty".to_owned(),
                    title: "a \"quoted\" term".to_owned(),
                    address: "0x1".to_owned(),
                },
                x: 12.5,
                y: 34.0,
            })
        );
        assert_eq!(
            parse_event(r#"{"event":"move","x":300,"y":400}"#),
            Some(WindowCardEvent::Move { x: 300.0, y: 400.0 })
        );
        assert_eq!(
            parse_event(r#"{"event":"left_up"}"#),
            Some(WindowCardEvent::LeftUp)
        );
        assert_eq!(
            parse_event(r#"{"event":"mod_up"}"#),
            Some(WindowCardEvent::ModUp)
        );
        assert_eq!(
            parse_event(r#"{"event":"right_click"}"#),
            Some(WindowCardEvent::RightClick)
        );
        assert_eq!(
            parse_event(r#"{"event":"escape"}"#),
            Some(WindowCardEvent::Escape)
        );
        assert_eq!(parse_event("not json"), None);
    }
}
