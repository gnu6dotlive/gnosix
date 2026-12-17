//! BAR-04B: the scene's side of a Deck that hides (`product_deck_reveal`
//! holds the pure part). The scene waits each direction's delay, eases the
//! slide on the motion driver, and reports each change once.
//!
//! Receipt: `GNOS_UX_DECK_REVEAL state=visible|hidden reason=…`.

use super::*;
use crate::product_deck_reveal::{self as reveal, DeckHolds};

impl SceneHost {
    /// Whether the operator's profile asks the Deck to hide.
    fn deck_hides(&self) -> bool {
        self.product_runtime.preferences().bar_overrides.deck_hides == Some(true)
    }

    fn deck_strip_area(&self, viewport: SurfaceViewport, on_top: bool) -> reveal::Area {
        let strip = crate::surface_prefs::current()
            .behaviour
            .deck_reveal_strip_px as f32;
        let viewport = (viewport.width, viewport.height);
        // DECK-FORM-01D: a side Deck comes back from its side.
        match self.deck_side {
            Some(left) => reveal::reveal_strip_side(viewport, left, strip),
            None => reveal::reveal_strip(viewport, on_top, strip),
        }
    }

    /// Whether the Deck wants to be hidden now.
    pub(super) fn deck_wants_hidden(&self, viewport: SurfaceViewport, on_top: bool) -> bool {
        let holds = DeckHolds {
            appstack_open: self.stack.is_visible(),
            sheet_open: self.deck_sheet.is_open(),
            carrying: self.deck_drag.is_some(),
            pressed: self.deck_press.is_some(),
        };
        let deck = self.deck_shape.as_ref().map(|shape| {
            let b = shape.bounds;
            (b.x, b.y, b.width, b.height)
        });
        reveal::wants_hidden(
            self.deck_hides(),
            holds,
            self.deck_hover_pointer,
            self.deck_strip_area(viewport, on_top),
            deck,
            self.deck_hide,
        )
    }

    /// The strip the hidden Deck listens on, while it is hidden.
    pub(super) fn deck_reveal_strip(
        &self,
        viewport: SurfaceViewport,
        on_top: bool,
    ) -> Option<Bounds<gpui::Pixels>> {
        if !self.deck_hides() || !self.deck_hide_target {
            return None;
        }
        let (l, t, w, h) = self.deck_strip_area(viewport, on_top);
        Some(Bounds {
            origin: point(px(l), px(t)),
            size: gpui::Size::new(px(w), px(h)),
        })
    }

    /// Aim the Deck at `hidden`, after the delay its direction takes.
    pub(super) fn request_deck_hidden(
        &mut self,
        hidden: bool,
        reason: &'static str,
        cx: &mut Context<Self>,
    ) {
        if hidden == self.deck_hide_target {
            self.deck_hide_pending = None;
            return;
        }
        let b = crate::surface_prefs::current().behaviour;
        let delay = Duration::from_millis(u64::from(if hidden {
            b.deck_hide_delay_ms
        } else {
            b.deck_reveal_delay_ms
        }));
        if delay.is_zero() {
            self.set_deck_hidden(hidden, reason);
            self.start_motion_driver(cx);
            return;
        }
        if self.deck_hide_pending == Some(hidden) {
            return;
        }
        self.deck_hide_pending = Some(hidden);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                if this.deck_hide_pending == Some(hidden) {
                    this.set_deck_hidden(hidden, reason);
                    this.start_motion_driver(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn set_deck_hidden(&mut self, hidden: bool, reason: &'static str) {
        self.deck_hide_pending = None;
        self.deck_hide_target = hidden;
        println!(
            "GNOS_UX_DECK_REVEAL state={} reason={reason}",
            if hidden { "hidden" } else { "visible" }
        );
    }

    /// Ease the Deck toward its target; true while it slides.
    pub(super) fn tick_deck_hide(&mut self) -> bool {
        let target = if self.deck_hide_target { 1.0 } else { 0.0 };
        if self.deck_hide == target {
            self.deck_hide_tick = None;
            return false;
        }
        let now = Instant::now();
        let dt = self
            .deck_hide_tick
            .map_or(1.0 / 120.0, |last| now.duration_since(last).as_secs_f32())
            .min(0.1);
        self.deck_hide_tick = Some(now);
        self.deck_hide = reveal::ease(
            self.deck_hide,
            self.deck_hide_target,
            dt,
            self.effective_reduced_motion(),
        );
        true
    }
}
