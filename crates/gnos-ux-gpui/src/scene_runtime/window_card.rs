//! ADR-027: the scene's window → card gesture: helper events, arming ring,
//! held card flight/drop/cancel through the existing stash/restore/discard
//! paths, and the drop targets (Deck/cache, desktop, AppStack, Bar workspace,
//! discard).

use super::*;
use crate::motion_contracts::{Flight, MotionContract, Pose};
use crate::window_card_gesture::{GesturePhase, GestureResult};
use crate::window_card_host::{
    DropTargetGeometry, WindowCardDropTarget, WindowCardEvent, WindowCardTarget, parse_event,
    shared_window_card,
};
use gpui::{ParentElement, Styled, point, px};

/// ADR-027: the one flight from the open window's tile to the held card
/// (`desktop.window -> held.card`), under the contract tuned in Mouvements.
#[derive(Clone)]
pub(super) struct WindowCardFlight {
    contract: MotionContract,
    from: Pose,
    started: Instant,
}

impl SceneHost {
    pub(super) fn clear_window_card_flight(&mut self) {
        self.window_card_flight = None;
    }

    fn start_window_card_flight(&mut self, rect: [f32; 4], cx: &mut Context<Self>) {
        if self.effective_reduced_motion() {
            return;
        }
        let Some(contract) =
            crate::surface_prefs::current().motion_for("desktop.window", "held.card")
        else {
            return;
        };
        let [x, y, w, h] = rect;
        if w < 8.0 || h < 8.0 {
            return;
        }
        let from = Pose {
            x: x - self.output_origin.0 as f32,
            y: y - self.output_origin.1 as f32,
            w,
            h,
            rot: 0.0,
        };
        println!(
            "GNOS_UX_WINDOW_CARD state=flight contract={} dur_ms={:.0} path={:?} turn={:?} from=[{:.0},{:.0},{:.0},{:.0}]",
            contract.key(),
            contract.dur_ms,
            contract.path,
            contract.turn,
            from.x,
            from.y,
            from.w,
            from.h
        );
        self.window_card_flight = Some(WindowCardFlight {
            contract,
            from,
            started: Instant::now(),
        });
        self.start_motion_driver(cx);
    }

    /// A JSON line from `gnosix-window-card-helper` arrived on the shell
    /// socket. The helper only reports input; the state machine lives here.
    pub(super) fn on_window_card_line(&mut self, line: &str, cx: &mut Context<Self>) {
        let Some(event) = parse_event(line) else {
            return;
        };
        let card = shared_window_card();
        let mut changed = false;
        match event {
            WindowCardEvent::Press { target, x, y, rect } => {
                let hold = crate::window_card_host::hold_ms();
                let outcome = card.press_with_source(target.clone(), x, y, rect);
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
                    self.clear_window_card_flight();
                    println!("GNOS_UX_WINDOW_CARD state=cancel reason=modifier");
                    changed = true;
                }
            }
            WindowCardEvent::LeftUp => {
                let outcome = card.left_up();
                match outcome.result {
                    GestureResult::Dropped { .. } => {
                        self.clear_window_card_flight();
                        if let Some(target) = outcome.target {
                            self.finish_window_card_drop(
                                &target,
                                outcome.drop_target,
                                outcome.discard_armed,
                            );
                        }
                        changed = true;
                    }
                    GestureResult::Cancelled { .. } => {
                        self.clear_window_card_flight();
                        println!("GNOS_UX_WINDOW_CARD state=cancel reason=left_button");
                        changed = true;
                    }
                    _ => {}
                }
            }
            WindowCardEvent::RightClick => {
                let outcome = card.right_click();
                if matches!(outcome.result, GestureResult::Stashed { .. }) {
                    self.clear_window_card_flight();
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
                self.clear_window_card_flight();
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
        if let Some(flight) = &self.window_card_flight {
            let elapsed_ms = flight.started.elapsed().as_secs_f32() * 1000.0;
            if elapsed_ms >= flight.contract.dur_ms.max(1.0) {
                println!(
                    "GNOS_UX_WINDOW_CARD state=flight_settled contract={}",
                    flight.contract.key()
                );
                self.window_card_flight = None;
            }
        }
        let outcome = shared_window_card().tick(Instant::now());
        match outcome.result {
            GestureResult::Grabbed { .. } => {
                if let Some(target) = outcome.target {
                    let stash_result =
                        crate::product_stash::stash_window(&target.class, &target.title);
                    println!(
                        "GNOS_UX_WINDOW_CARD state=grab class={} title={:?} outcome={stash_result:?}",
                        target.class, target.title
                    );
                    if let Some(rect) = outcome.source_rect {
                        self.start_window_card_flight(rect, cx);
                    }
                    if let Some(shape) = &self.deck_shape {
                        let handle = crate::product_stash::handle_rect(shape.base);
                        let discard = crate::product_stash::discard_rect(shape.base, handle);
                        println!(
                            "GNOS_UX_WINDOW_CARD state=discard rect=[{:.0},{:.0},{:.0},{:.0}] dwell_ms={}",
                            discard.x,
                            discard.y,
                            discard.width,
                            discard.height,
                            crate::window_card_host::discard_dwell_ms()
                        );
                    }
                    self.refresh_product_runtime();
                    cx.notify();
                    notify_stash_scenes(cx);
                }
            }
            GestureResult::Cancelled { .. } => {
                self.clear_window_card_flight();
                println!("GNOS_UX_WINDOW_CARD state=cancel reason=early");
                cx.notify();
                notify_stash_scenes(cx);
            }
            _ => {}
        }
    }

    fn finish_window_card_drop(
        &mut self,
        target: &WindowCardTarget,
        drop: WindowCardDropTarget,
        discard_armed: bool,
    ) {
        match drop {
            WindowCardDropTarget::Deck => {
                println!(
                    "GNOS_UX_WINDOW_CARD state=drop target=deck class={} title={:?} outcome=cached",
                    target.class, target.title
                );
            }
            WindowCardDropTarget::AppStack => {
                let outcome = crate::product_stash::restore_window(&target.class, &target.title);
                println!(
                    "GNOS_UX_WINDOW_CARD state=drop target=appstack class={} title={:?} outcome={outcome:?}",
                    target.class, target.title
                );
            }
            WindowCardDropTarget::Workspace(index) => {
                self.move_window_card_to_workspace(target, index);
            }
            WindowCardDropTarget::Discard => {
                if discard_armed {
                    let outcome =
                        crate::product_stash::discard_window(&target.class, &target.title);
                    println!(
                        "GNOS_UX_WINDOW_CARD state=drop target=discard armed=true class={} title={:?} outcome={outcome:?}",
                        target.class, target.title
                    );
                } else {
                    let outcome =
                        crate::product_stash::restore_window(&target.class, &target.title);
                    println!(
                        "GNOS_UX_WINDOW_CARD state=drop target=discard armed=false class={} title={:?} outcome={outcome:?}",
                        target.class, target.title
                    );
                }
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

    /// Drop the held window card on one Bar workspace cell: move the stashed
    /// window there through the R13 activation authority.
    fn move_window_card_to_workspace(&mut self, target: &WindowCardTarget, index: usize) {
        let window = self
            .product_runtime
            .stashed_applications()
            .iter()
            .find(|a| a.class == target.class && a.title == target.title)
            .cloned();
        let destination = self
            .product_runtime
            .workspace_manager_targets()
            .get(index)
            .cloned();
        let (Some(window), Some(destination)) = (window, destination) else {
            println!(
                "GNOS_UX_WINDOW_CARD state=drop target=workspace ws={index} class={} title={:?} outcome=STALE",
                target.class, target.title
            );
            return;
        };
        #[cfg(feature = "r13-production-client")]
        {
            let record = self.product_controller.move_application(
                &mut self.product_runtime,
                window.clone(),
                destination,
            );
            println!(
                "GNOS_UX_WINDOW_CARD state=drop target=workspace ws={index} class={} title={:?} pid={} outcome={}",
                target.class,
                target.title,
                window.process_id,
                record.terminal.map_or("NONE", |t| t.as_str())
            );
        }
        #[cfg(not(feature = "r13-production-client"))]
        {
            let _ = (window, destination);
            println!(
                "GNOS_UX_WINDOW_CARD state=drop target=workspace ws={index} class={} title={:?} outcome=NO_CLIENT",
                target.class, target.title
            );
        }
    }

    /// The drop target under the pointer for this output: discard wins, then
    /// a Bar workspace cell, then the Deck/cache, then an open AppStack.
    fn window_card_drop_target_at(&self, lx: f32, ly: f32) -> WindowCardDropTarget {
        let rect = |r: blobin_ui_core::layout::Rect| r;
        let (deck, cache, discard) = match &self.deck_shape {
            Some(shape) => {
                let handle = crate::product_stash::handle_rect(shape.base);
                let discard = crate::product_stash::discard_rect(shape.base, handle);
                (Some(rect(shape.base)), Some(handle), Some(discard))
            }
            None => (None, None, None),
        };
        let workspace = self
            .bar_popout
            .workspace_rect_at(lx, ly)
            .filter(|(index, _)| {
                self.product_runtime
                    .workspace_manager_targets()
                    .get(*index)
                    .is_some()
            });
        let appstack = self.stack.frame().map(|frame| {
            let e = frame.envelope;
            blobin_ui_core::layout::Rect::new(e.x, e.y, e.width, e.height)
        });
        DropTargetGeometry {
            discard,
            workspace,
            deck,
            cache,
            appstack,
        }
        .target_at(lx, ly)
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
        let drop_target = self.window_card_drop_target_at(lx, ly);
        card.set_drop_target(drop_target);
        let view = card.view();
        let discard_rect = self.deck_shape.as_ref().map(|shape| {
            let handle = crate::product_stash::handle_rect(shape.base);
            crate::product_stash::discard_rect(shape.base, handle)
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
                // ADR-027: while the flight runs, the folded card travels
                // from the window tile to the pointer under the declared
                // `desktop.window -> held.card` contract.
                let (mut card_x, mut card_y, mut card_w, mut card_h, mut turn) =
                    (lx - width / 2.0, ly - height / 2.0, width, height, 0.0_f32);
                if let Some(flight) = &self.window_card_flight {
                    let elapsed_ms = flight.started.elapsed().as_secs_f32() * 1000.0;
                    let duration = flight.contract.dur_ms.max(1.0);
                    let p = (elapsed_ms / duration).clamp(0.0, 1.0);
                    if p < 1.0 {
                        let to = Pose {
                            x: lx - width / 2.0,
                            y: ly - height / 2.0,
                            w: width,
                            h: height,
                            rot: 0.0,
                        };
                        let pose = Flight::new(flight.contract.clone(), flight.from, to).pose_at(p);
                        card_x = pose.x;
                        card_y = pose.y;
                        card_w = pose.w;
                        card_h = pose.h;
                        turn = pose.turn;
                    }
                }
                let scale = turn.to_radians().cos().abs().clamp(0.06, 1.0);
                let draw_w = (card_w * scale).max(1.0);
                let draw_x = card_x + card_w / 2.0 - draw_w / 2.0;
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
                    .left(px(draw_x))
                    .top(px(card_y))
                    .w(px(draw_w))
                    .h(px(card_h))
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
                let discard_el = discard_rect.map(|rect| {
                    let fill = view.discard_fill.clamp(0.0, 1.0);
                    let armed = view.discard_armed;
                    let edge = if armed {
                        rgba(0xff6a00ff)
                    } else if view.drop_target == WindowCardDropTarget::Discard {
                        rgba(0xff6a00cc)
                    } else {
                        rgba(0xf7f3ed77)
                    };
                    let mut face = div()
                        .absolute()
                        .left(px(rect.x))
                        .top(px(rect.y))
                        .w(px(rect.width))
                        .h(px(rect.height))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(edge)
                        .bg(rgba(0x252b31cc));
                    if fill > 0.0 {
                        face = face.child(
                            div()
                                .absolute()
                                .left(px(0.0))
                                .bottom(px(0.0))
                                .w(px(rect.width))
                                .h(px(rect.height * fill))
                                .rounded(px(7.0))
                                .bg(if armed {
                                    rgba(0xff6a00cc)
                                } else {
                                    rgba(0xff6a0088)
                                }),
                        );
                    }
                    face
                });
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .when_some(discard_el, |layer, discard| layer.child(discard))
                    .child(card_el)
            }
            GesturePhase::Idle => return None,
        };
        Some(layer)
    }
}
