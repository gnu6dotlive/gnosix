//! ADR-027: the scene's window → card gesture: helper events, arming ring,
//! held card and drop/cancel through the existing stash/restore paths.

use super::*;
use crate::window_card_gesture::{GesturePhase, GestureResult};
use crate::window_card_host::{
    WindowCardDropTarget, WindowCardEvent, WindowCardTarget, parse_event, shared_window_card,
};
use gpui::{ParentElement, Styled, point, px};

impl SceneHost {
    /// A JSON line from `gnosix-window-card-helper` arrived on the shell
    /// socket. The helper only reports input; the state machine lives here.
    pub(super) fn on_window_card_line(&mut self, line: &str, cx: &mut Context<Self>) {
        let Some(event) = parse_event(line) else {
            return;
        };
        let card = shared_window_card();
        let mut changed = false;
        match event {
            WindowCardEvent::Press { target, x, y } => {
                let hold = crate::window_card_host::hold_ms();
                let outcome = card.press(target.clone(), x, y);
                if matches!(outcome.result, GestureResult::Armed { .. }) {
                    println!(
                        "GNOS_UX_WINDOW_CARD state=armed class={} title={:?} x={x:.0} y={y:.0} hold_ms={hold}",
                        target.class, target.title
                    );
                    self.start_motion_driver(cx);
                    changed = true;
                }
            }
            WindowCardEvent::Move { x, y } => {
                let previous = card.pointer();
                card.move_pointer(x, y);
                if previous != (x, y) {
                    changed = true;
                }
            }
            WindowCardEvent::ModUp => {
                let outcome = card.modifiers_up();
                if matches!(outcome.result, GestureResult::Cancelled { .. }) {
                    println!("GNOS_UX_WINDOW_CARD state=cancel reason=modifier");
                    changed = true;
                }
            }
            WindowCardEvent::LeftUp => {
                let outcome = card.left_up();
                match outcome.result {
                    GestureResult::Dropped { .. } => {
                        if let Some(target) = outcome.target {
                            self.finish_window_card_drop(&target, outcome.drop_target);
                        }
                        changed = true;
                    }
                    GestureResult::Cancelled { .. } => {
                        println!("GNOS_UX_WINDOW_CARD state=cancel reason=left_button");
                        changed = true;
                    }
                    _ => {}
                }
            }
            WindowCardEvent::RightClick => {
                let outcome = card.right_click();
                if matches!(outcome.result, GestureResult::Stashed { .. }) {
                    if let Some(target) = outcome.target {
                        println!(
                            "GNOS_UX_WINDOW_CARD state=stash class={} title={:?} target=cache",
                            target.class, target.title
                        );
                    }
                    changed = true;
                }
            }
            WindowCardEvent::Escape => {
                let outcome = card.escape();
                match outcome.result {
                    GestureResult::Escaped { .. } => {
                        if let Some(target) = outcome.target {
                            let restored =
                                crate::product_stash::restore_window(&target.class, &target.title);
                            println!(
                                "GNOS_UX_WINDOW_CARD state=cancel reason=escape class={} title={:?} outcome={restored:?}",
                                target.class, target.title
                            );
                            self.refresh_product_runtime();
                        }
                        changed = true;
                    }
                    GestureResult::Cancelled { .. } => {
                        println!("GNOS_UX_WINDOW_CARD state=cancel reason=escape");
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        if card.is_active() {
            self.start_motion_driver(cx);
        }
        if changed {
            cx.notify();
            notify_stash_scenes(cx);
        }
    }

    /// Advance the arming ring on the scene's frame clock; when it fills, the
    /// window leaves its tile for the cache and becomes the held card.
    pub(super) fn tick_window_card(&mut self, cx: &mut Context<Self>) {
        let outcome = shared_window_card().tick(Instant::now());
        match outcome.result {
            GestureResult::Grabbed { .. } => {
                if let Some(target) = outcome.target {
                    let outcome = crate::product_stash::stash_window(&target.class, &target.title);
                    println!(
                        "GNOS_UX_WINDOW_CARD state=grab class={} title={:?} outcome={outcome:?}",
                        target.class, target.title
                    );
                    self.refresh_product_runtime();
                    cx.notify();
                    notify_stash_scenes(cx);
                }
            }
            GestureResult::Cancelled { .. } => {
                println!("GNOS_UX_WINDOW_CARD state=cancel reason=early");
                cx.notify();
                notify_stash_scenes(cx);
            }
            _ => {}
        }
    }

    fn finish_window_card_drop(&mut self, target: &WindowCardTarget, drop: WindowCardDropTarget) {
        match drop {
            WindowCardDropTarget::Deck => {
                println!(
                    "GNOS_UX_WINDOW_CARD state=drop target=deck class={} title={:?} outcome=cached",
                    target.class, target.title
                );
            }
            WindowCardDropTarget::Desktop => {
                let outcome = crate::product_stash::restore_window(&target.class, &target.title);
                println!(
                    "GNOS_UX_WINDOW_CARD state=drop target=desktop class={} title={:?} outcome={outcome:?}",
                    target.class, target.title
                );
            }
        }
        self.refresh_product_runtime();
    }

    /// The arming ring or the held card, at this output's local cursor
    /// position. Also publishes whether the cursor is over the Deck/cache so
    /// a release knows its landing target.
    pub(super) fn window_card_layer(&self, viewport: (f32, f32)) -> Option<gpui::Div> {
        let card = shared_window_card();
        let view = card.view();
        if !view.is_active() {
            return None;
        }
        let lx = view.pointer.0 - self.output_origin.0 as f32;
        let ly = view.pointer.1 - self.output_origin.1 as f32;
        if lx < -32.0 || ly < -32.0 || lx > viewport.0 + 32.0 || ly > viewport.1 + 32.0 {
            return None;
        }
        let over_deck = self.deck_shape.as_ref().is_some_and(|shape| {
            let base = shape.base;
            let handle = crate::product_stash::handle_rect(base);
            let inside = |x: f32, y: f32, rect: blobin_ui_core::layout::Rect| {
                x >= rect.x && y >= rect.y && x <= rect.x + rect.width && y <= rect.y + rect.height
            };
            inside(lx, ly, base) || inside(lx, ly, handle)
        });
        card.set_drop_target(if over_deck {
            WindowCardDropTarget::Deck
        } else {
            WindowCardDropTarget::Desktop
        });
        let layer = match view.phase {
            GesturePhase::Arming => {
                let progress = view.progress.clamp(0.0, 1.0);
                let canvas = gpui::canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let cx = f32::from(bounds.origin.x) + 28.0;
                        let cy = f32::from(bounds.origin.y) + 28.0;
                        let radius = 22.0;
                        let mut track = PathBuilder::stroke(px(3.0));
                        for step in 0..=48 {
                            let angle = -std::f32::consts::FRAC_PI_2
                                + step as f32 / 48.0 * std::f32::consts::TAU;
                            let p =
                                point(px(cx + radius * angle.cos()), px(cy + radius * angle.sin()));
                            if step == 0 {
                                track.move_to(p);
                            } else {
                                track.line_to(p);
                            }
                        }
                        if let Ok(path) = track.build() {
                            window.paint_path(path, rgba(0xf7f3ed55));
                        }
                        if progress > 0.0 {
                            let mut arc = PathBuilder::stroke(px(3.5));
                            let steps = ((progress * 48.0).ceil() as usize).max(1);
                            for step in 0..=steps {
                                let angle = -std::f32::consts::FRAC_PI_2
                                    + progress * step as f32 / steps as f32 * std::f32::consts::TAU;
                                let p = point(
                                    px(cx + radius * angle.cos()),
                                    px(cy + radius * angle.sin()),
                                );
                                if step == 0 {
                                    arc.move_to(p);
                                } else {
                                    arc.line_to(p);
                                }
                            }
                            if let Ok(path) = arc.build() {
                                window.paint_path(path, rgba(0x87a0f4ff));
                            }
                        }
                    },
                )
                .absolute()
                .left(px(lx - 28.0))
                .top(px(ly - 28.0))
                .w(px(56.0))
                .h(px(56.0));
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .child(canvas)
            }
            GesturePhase::Grabbed => {
                let target = view.target.as_ref()?;
                let prefs = crate::surface_prefs::current();
                let form = prefs.deck_look.card_form;
                let face = prefs.deck_look.card_face;
                let (width, height) = match form {
                    crate::surface_prefs::CardForm::Tile => (48.0, 48.0),
                    crate::surface_prefs::CardForm::Playing => (48.0, 67.0),
                    crate::surface_prefs::CardForm::Tarot => (48.0, 84.0),
                };
                let held = crate::deck::held_card(form, face, width, height);
                let bg = if held.dark {
                    crate::theme::fixed(0x252b31ff)
                } else {
                    crate::theme::fixed(0xf7f3edff)
                };
                let border = if held.dark {
                    crate::theme::fixed(0x87a0f4ff)
                } else {
                    crate::theme::fixed(0x4466bbff)
                };
                let ink = if held.dark {
                    crate::theme::fixed(0xf7f3edff)
                } else {
                    crate::theme::fixed(0x111418ff)
                };
                let initial = target
                    .label()
                    .chars()
                    .find(|c| c.is_alphanumeric())
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_else(|| "?".to_owned());
                let card_el = div()
                    .absolute()
                    .left(px(lx - width / 2.0))
                    .top(px(ly - height / 2.0))
                    .w(px(width))
                    .h(px(height))
                    .rounded(px(held.radius))
                    .bg(bg)
                    .border_2()
                    .border_color(border)
                    .shadow(vec![
                        gpui::BoxShadow::new(px(0.0), px(10.0), rgba(0x00000080).into())
                            .blur_radius(px(22.0)),
                    ])
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                    .text_size(px(16.0))
                    .text_color(ink)
                    .child(initial);
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .child(card_el)
            }
            GesturePhase::Idle => return None,
        };
        Some(layer)
    }
}
