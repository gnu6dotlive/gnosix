//! ADR-027: open window → appcard hold gesture (pure state machine).
//!
//! Arming requires SUPER+CTRL+left holdclick on an open window. Once the
//! ring fills (`hold_ms`) the window becomes a card **Grabbed** by the
//! cursor; SUPER and CTRL may then be released while the button stays held:
//! the card remains grabbed until the left button is released (Drop) or a
//! right click puts it in the stash. Releasing a modifier or the button while
//! arming cancels without touching the window. Escape cancels either phase.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GesturePhase {
    Idle,
    Arming,
    Grabbed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GestureResult {
    /// Nothing changed.
    None,
    /// Arming started on this window (progress 0).
    Armed { window: String },
    /// Arming progress changed (ring fill, 0..=1).
    Progress { progress_bp: u16 },
    /// Arming cancelled before the card was taken.
    Cancelled { window: String },
    /// The ring filled: the window is now a card grabbed by the cursor.
    Grabbed { window: String },
    /// The card was dropped (left button released).
    Dropped { window: String },
    /// Right click while grabbed: send the card to the stash.
    Stashed { window: String },
    /// Escape while grabbed: cancel the card.
    Escaped { window: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowCardGesture {
    phase: GesturePhase,
    window: String,
    elapsed_ms: u64,
    hold_ms: u64,
}

impl WindowCardGesture {
    pub fn new(hold_ms: u64) -> Self {
        Self {
            phase: GesturePhase::Idle,
            window: String::new(),
            elapsed_ms: 0,
            hold_ms: hold_ms.max(1),
        }
    }

    pub fn phase(&self) -> GesturePhase {
        self.phase
    }

    pub fn window(&self) -> &str {
        &self.window
    }

    pub fn progress(&self) -> f32 {
        if self.phase == GesturePhase::Idle {
            0.0
        } else if self.phase == GesturePhase::Grabbed {
            1.0
        } else {
            (self.elapsed_ms as f32 / self.hold_ms as f32).clamp(0.0, 1.0)
        }
    }

    fn cancelled(&mut self) -> GestureResult {
        let window = std::mem::take(&mut self.window);
        self.phase = GesturePhase::Idle;
        self.elapsed_ms = 0;
        GestureResult::Cancelled { window }
    }

    /// A press on an open window. Arms only with `super_key && ctrl` and the
    /// left button; any other press leaves the gesture idle.
    pub fn press(
        &mut self,
        window: Option<&str>,
        super_key: bool,
        ctrl: bool,
        left: bool,
    ) -> GestureResult {
        if self.phase != GesturePhase::Idle {
            return GestureResult::None;
        }
        let Some(window) = window.filter(|w| !w.is_empty()) else {
            return GestureResult::None;
        };
        if !(super_key && ctrl && left) {
            return GestureResult::None;
        }
        self.phase = GesturePhase::Arming;
        self.window = window.to_owned();
        self.elapsed_ms = 0;
        GestureResult::Armed {
            window: self.window.clone(),
        }
    }

    /// Modifier state changed. While Arming, releasing SUPER or CTRL cancels.
    /// Once Grabbed, the modifiers are free: the card stays grabbed.
    pub fn modifiers(&mut self, super_key: bool, ctrl: bool) -> GestureResult {
        match self.phase {
            GesturePhase::Arming if !(super_key && ctrl) => self.cancelled(),
            _ => GestureResult::None,
        }
    }

    /// Advance time while the button is held. Reaching `hold_ms` turns the
    /// window into a grabbed card.
    pub fn tick(&mut self, elapsed_ms: u64) -> GestureResult {
        if self.phase != GesturePhase::Arming {
            return GestureResult::None;
        }
        self.elapsed_ms = elapsed_ms;
        if elapsed_ms >= self.hold_ms {
            self.phase = GesturePhase::Grabbed;
            self.elapsed_ms = self.hold_ms;
            return GestureResult::Grabbed {
                window: self.window.clone(),
            };
        }
        GestureResult::Progress {
            progress_bp: ((self.progress() * 10_000.0).round() as u16).min(10_000),
        }
    }

    /// Left button released: while arming it cancels; once grabbed it drops
    /// the card at the cursor.
    pub fn release_left(&mut self) -> GestureResult {
        match self.phase {
            GesturePhase::Arming => self.cancelled(),
            GesturePhase::Grabbed => {
                let window = std::mem::take(&mut self.window);
                self.phase = GesturePhase::Idle;
                self.elapsed_ms = 0;
                GestureResult::Dropped { window }
            }
            GesturePhase::Idle => GestureResult::None,
        }
    }

    /// Right click: once grabbed, the card goes to the stash. (Before grab
    /// completes it does nothing to the arming ring.)
    pub fn right_click(&mut self) -> GestureResult {
        if self.phase != GesturePhase::Grabbed {
            return GestureResult::None;
        }
        let window = std::mem::take(&mut self.window);
        self.phase = GesturePhase::Idle;
        self.elapsed_ms = 0;
        GestureResult::Stashed { window }
    }

    /// Escape cancels arming or drops/abandons the grabbed card.
    pub fn escape(&mut self) -> GestureResult {
        match self.phase {
            GesturePhase::Arming => self.cancelled(),
            GesturePhase::Grabbed => {
                let window = std::mem::take(&mut self.window);
                self.phase = GesturePhase::Idle;
                self.elapsed_ms = 0;
                GestureResult::Escaped { window }
            }
            GesturePhase::Idle => GestureResult::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arming_requires_super_ctrl_left_on_a_window() {
        let mut g = WindowCardGesture::new(650);
        assert_eq!(
            g.press(Some("kitty"), true, false, true),
            GestureResult::None
        );
        assert_eq!(
            g.press(Some("kitty"), false, true, true),
            GestureResult::None
        );
        assert_eq!(
            g.press(Some("kitty"), true, true, false),
            GestureResult::None
        );
        assert_eq!(g.press(None, true, true, true), GestureResult::None);
        assert_eq!(g.press(Some(""), true, true, true), GestureResult::None);
        assert_eq!(g.phase(), GesturePhase::Idle);
        assert_eq!(g.progress(), 0.0);

        assert_eq!(
            g.press(Some("kitty"), true, true, true),
            GestureResult::Armed {
                window: "kitty".into()
            }
        );
        assert_eq!(g.phase(), GesturePhase::Arming);
        assert_eq!(g.window(), "kitty");
        assert_eq!(g.progress(), 0.0);
        // A second press never restarts an active gesture.
        assert_eq!(
            g.press(Some("other"), true, true, true),
            GestureResult::None
        );
        assert_eq!(g.window(), "kitty");
    }

    #[test]
    fn releasing_a_modifier_or_the_button_before_the_ring_cancels() {
        let mut g = WindowCardGesture::new(650);
        g.press(Some("kitty"), true, true, true);
        assert_eq!(g.tick(325), GestureResult::Progress { progress_bp: 5000 });
        assert_eq!(
            g.modifiers(true, false),
            GestureResult::Cancelled {
                window: "kitty".into()
            }
        );
        assert_eq!(g.phase(), GesturePhase::Idle);

        g.press(Some("kitty"), true, true, true);
        assert_eq!(
            g.modifiers(false, true),
            GestureResult::Cancelled {
                window: "kitty".into()
            }
        );

        g.press(Some("kitty"), true, true, true);
        assert_eq!(
            g.release_left(),
            GestureResult::Cancelled {
                window: "kitty".into()
            }
        );

        g.press(Some("kitty"), true, true, true);
        assert_eq!(
            g.escape(),
            GestureResult::Cancelled {
                window: "kitty".into()
            }
        );
        // Right click while arming does not stash.
        g.press(Some("kitty"), true, true, true);
        assert_eq!(g.right_click(), GestureResult::None);
        assert_eq!(g.phase(), GesturePhase::Arming);
    }

    #[test]
    fn the_card_stays_grabbed_after_modifiers_are_released_until_button_up() {
        let mut g = WindowCardGesture::new(650);
        g.press(Some("kitty"), true, true, true);
        assert_eq!(g.tick(200), GestureResult::Progress { progress_bp: 3077 });
        assert_eq!(
            g.tick(650),
            GestureResult::Grabbed {
                window: "kitty".into()
            }
        );
        assert_eq!(g.phase(), GesturePhase::Grabbed);
        assert_eq!(g.progress(), 1.0);
        // SUPER and CTRL are released while the button is still held.
        assert_eq!(g.modifiers(false, false), GestureResult::None);
        assert_eq!(g.phase(), GesturePhase::Grabbed);
        assert_eq!(g.window(), "kitty");
        assert_eq!(g.tick(900), GestureResult::None);
        assert_eq!(
            g.release_left(),
            GestureResult::Dropped {
                window: "kitty".into()
            }
        );
        assert_eq!(g.phase(), GesturePhase::Idle);
    }

    #[test]
    fn right_click_stashes_the_grabbed_card_and_escape_abandons_it() {
        let mut g = WindowCardGesture::new(650);
        g.press(Some("kitty"), true, true, true);
        g.tick(650);
        assert_eq!(
            g.right_click(),
            GestureResult::Stashed {
                window: "kitty".into()
            }
        );
        assert_eq!(g.phase(), GesturePhase::Idle);

        g.press(Some("kitty"), true, true, true);
        g.tick(650);
        assert_eq!(
            g.escape(),
            GestureResult::Escaped {
                window: "kitty".into()
            }
        );
        assert_eq!(g.phase(), GesturePhase::Idle);
        // A fresh gesture can start afterwards.
        assert_eq!(
            g.press(Some("other"), true, true, true),
            GestureResult::Armed {
                window: "other".into()
            }
        );
    }

    #[test]
    fn the_ring_progress_is_bounded_and_reaches_one_at_grabbing() {
        let mut g = WindowCardGesture::new(650);
        g.press(Some("kitty"), true, true, true);
        assert_eq!(g.tick(0), GestureResult::Progress { progress_bp: 0 });
        assert_eq!(g.tick(649), GestureResult::Progress { progress_bp: 9985 });
        assert_eq!(
            g.tick(650),
            GestureResult::Grabbed {
                window: "kitty".into()
            }
        );
        assert_eq!(g.progress(), 1.0);
    }
}
