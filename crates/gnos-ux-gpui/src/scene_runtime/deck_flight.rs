//! ADR-025 / S-006: a drop on the Deck lands on a declared flight contract.
//!
//! Dragging a Deck card (or an AppStack tile) and releasing it on the Deck
//! starts a short flight from the held card to the landing slot, under the
//! resolved contract `held.card->deck.*` (or `* -> *` for a tile). The
//! contract carries the duration, path (straight or arc) and turn (none /
//! flipX / flipY / fold) the operator tuned on Mouvements; reduced motion
//! snaps (the default `snap` skips the flight, `short` shortens it).

use super::*;
use crate::deck::drag::{DragSource, DropTarget};
use crate::motion_contracts::{Flight, Pose};
use std::path::PathBuf;

#[derive(Clone)]
pub(super) struct DeckFlight {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) icon: Option<PathBuf>,
    pub(super) suit: &'static str,
    pub(super) flight: Flight,
    pub(super) started: Instant,
}

/// ADR-025: the Deck's cards sliding from their old slots to their new ones
/// under the layout contract (`desktop.layout`) while the landing card flies.
#[derive(Clone)]
pub(super) struct DeckRetile {
    old: Vec<(String, blobin_ui_core::layout::Rect)>,
    contract: crate::motion_contracts::MotionContract,
    duration_ms: f32,
    started: Instant,
    frames: u32,
}

fn pose(rect: blobin_ui_core::layout::Rect) -> crate::motion_contracts::LayoutRect {
    crate::motion_contracts::LayoutRect {
        x: rect.x,
        y: rect.y,
        w: rect.width,
        h: rect.height,
    }
}

impl SceneHost {
    /// ADR-025: a running window card dropped on the stash handle flies to
    /// the stash card under `desktop.window->deck.stash.card`, reading the
    /// operator's override from Mouvements.
    pub(super) fn start_stash_flight(
        &mut self,
        drag: &crate::deck::drag::DeckDrag,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut contract) =
            crate::surface_prefs::current().motion_for("desktop.window", "deck.stash.card")
        else {
            return false;
        };
        if self.effective_reduced_motion() {
            let Some(reduced) = crate::motion_contracts::reduced_contract(&contract) else {
                return false;
            };
            contract = reduced;
        }
        let Some(shape) = self.deck_shape.as_ref() else {
            return false;
        };
        let handle = crate::product_stash::handle_rect(shape.base);
        let to = Pose {
            x: handle.x,
            y: handle.y,
            w: handle.width,
            h: handle.height,
            rot: 0.0,
        };
        let ghost = drag.ghost();
        let from = Pose {
            x: ghost.x,
            y: ghost.y,
            w: ghost.width,
            h: ghost.height,
            rot: 0.0,
        };
        let flight = Flight::new(contract.clone(), from, to);
        println!(
            "GNOS_UX_FLIGHT state=start key={} contract={} dur_ms={:.0} path={:?} turn={:?} arc={:.1}",
            drag.key,
            contract.key(),
            contract.dur_ms,
            contract.path,
            contract.turn,
            contract.arc
        );
        self.deck_flight = Some(DeckFlight {
            key: drag.key.clone(),
            name: drag.name.clone(),
            icon: drag.icon.clone(),
            suit: drag.suit,
            flight,
            started: Instant::now(),
        });
        self.start_motion_driver(cx);
        true
    }

    /// ADR-025: a card or AppStack tile dropped on the desktop launches its
    /// application and flies to the drop's window slot under
    /// `held.card->desktop.window` or `appstack.card->desktop.window`.
    pub(super) fn start_launch_flight(
        &mut self,
        drag: &crate::deck::drag::DeckDrag,
        pointer: (f32, f32),
        cx: &mut Context<Self>,
    ) -> bool {
        // ADR-030: before the launch opens a window, delegate the workspace
        // retile to Hyprland (windowsMove duration from motion_retile_ms).
        crate::hypr_retile::apply_for_launch_logged(self.effective_reduced_motion());
        let from_place = match drag.source {
            DragSource::Card { .. } => "held.card",
            DragSource::Tile => "appstack.card",
        };
        let Some(mut contract) =
            crate::surface_prefs::current().motion_for(from_place, "desktop.window")
        else {
            return false;
        };
        if self.effective_reduced_motion() {
            let Some(reduced) = crate::motion_contracts::reduced_contract(&contract) else {
                return false;
            };
            contract = reduced;
        }
        let (vw, vh) = self.bar_viewport;
        let vw = vw.max(320.0);
        let vh = vh.max(320.0);
        // The drop opens the window where the pointer released it: a tile
        // half the workspace, centred on the drop and kept on screen.
        let w = vw * 0.5;
        let h = vh * 0.5;
        let x = (pointer.0 - w / 2.0).clamp(0.0, (vw - w).max(0.0));
        let y = (pointer.1 - h / 2.0).clamp(0.0, (vh - h).max(0.0));
        let to = Pose {
            x,
            y,
            w,
            h,
            rot: 0.0,
        };
        let ghost = drag.ghost();
        let from = Pose {
            x: ghost.x,
            y: ghost.y,
            w: ghost.width,
            h: ghost.height,
            rot: 0.0,
        };
        let flight = Flight::new(contract.clone(), from, to);
        println!(
            "GNOS_UX_FLIGHT state=start key={} contract={} dur_ms={:.0} path={:?} turn={:?} arc={:.1}",
            drag.key,
            contract.key(),
            contract.dur_ms,
            contract.path,
            contract.turn,
            contract.arc
        );
        self.deck_flight = Some(DeckFlight {
            key: drag.key.clone(),
            name: drag.name.clone(),
            icon: drag.icon.clone(),
            suit: drag.suit,
            flight,
            started: Instant::now(),
        });
        self.start_motion_driver(cx);
        true
    }

    /// ADR-025: a stashed window restored from the drawer flies from its
    /// drawer card to its workspace slot under `deck.*->desktop.window`
    /// (resolved `deck.stash.card->desktop.window`), reading the override.
    pub(super) fn start_stash_restore_flight(
        &mut self,
        entry: &crate::product_stash::StashEntry,
        from_rect: blobin_ui_core::layout::Rect,
        pointer: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut contract) =
            crate::surface_prefs::current().motion_for("deck.stash.card", "desktop.window")
        else {
            return false;
        };
        if self.effective_reduced_motion() {
            let Some(reduced) = crate::motion_contracts::reduced_contract(&contract) else {
                return false;
            };
            contract = reduced;
        }
        let (vw, vh) = self.bar_viewport;
        let vw = vw.max(320.0);
        let vh = vh.max(320.0);
        let w = vw * 0.5;
        let h = vh * 0.5;
        let (px, py) = pointer.unwrap_or((vw / 2.0, vh / 2.0));
        let x = (px - w / 2.0).clamp(0.0, (vw - w).max(0.0));
        let y = (py - h / 2.0).clamp(0.0, (vh - h).max(0.0));
        let to = Pose {
            x,
            y,
            w,
            h,
            rot: 0.0,
        };
        let from = Pose {
            x: from_rect.x,
            y: from_rect.y,
            w: from_rect.width,
            h: from_rect.height,
            rot: 0.0,
        };
        let flight = Flight::new(contract.clone(), from, to);
        println!(
            "GNOS_UX_FLIGHT state=start key={} contract={} dur_ms={:.0} path={:?} turn={:?} arc={:.1}",
            entry.class,
            contract.key(),
            contract.dur_ms,
            contract.path,
            contract.turn,
            contract.arc
        );
        self.deck_flight = Some(DeckFlight {
            key: entry.class.clone(),
            name: entry.label().to_owned(),
            icon: None,
            suit: entry.suit,
            flight,
            started: Instant::now(),
        });
        self.start_motion_driver(cx);
        true
    }

    /// ADR-025: a running window card dropped on a Bar workspace cell flies
    /// to that cell under `held.card->bar.ws`, reading the override.
    pub(super) fn start_bar_ws_flight(
        &mut self,
        drag: &crate::deck::drag::DeckDrag,
        target_rect: blobin_ui_core::layout::Rect,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut contract) = crate::surface_prefs::current().motion_for("held.card", "bar.ws")
        else {
            return false;
        };
        if self.effective_reduced_motion() {
            let Some(reduced) = crate::motion_contracts::reduced_contract(&contract) else {
                return false;
            };
            contract = reduced;
        }
        let to = Pose {
            x: target_rect.x,
            y: target_rect.y,
            w: target_rect.width,
            h: target_rect.height,
            rot: 0.0,
        };
        let ghost = drag.ghost();
        let from = Pose {
            x: ghost.x,
            y: ghost.y,
            w: ghost.width,
            h: ghost.height,
            rot: 0.0,
        };
        let flight = Flight::new(contract.clone(), from, to);
        println!(
            "GNOS_UX_FLIGHT state=start key={} contract={} dur_ms={:.0} path={:?} turn={:?} arc={:.1}",
            drag.key,
            contract.key(),
            contract.dur_ms,
            contract.path,
            contract.turn,
            contract.arc
        );
        self.deck_flight = Some(DeckFlight {
            key: drag.key.clone(),
            name: drag.name.clone(),
            icon: drag.icon.clone(),
            suit: drag.suit,
            flight,
            started: Instant::now(),
        });
        self.start_motion_driver(cx);
        true
    }

    /// ADR-025: retile the Deck's cards from their old slots to the new ones
    /// under `desktop.layout`, for `retile_ms` but ending 40 ms before the
    /// landing. Returns false under reduced motion or with a 0 setting.
    pub(super) fn start_deck_retile(
        &mut self,
        old: Vec<(String, blobin_ui_core::layout::Rect)>,
        landing_ms: f32,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.effective_reduced_motion() || old.len() < 2 {
            return false;
        }
        let prefs = crate::surface_prefs::current();
        let Some(contract) = prefs.motion_for("desktop.layout", "desktop.layout") else {
            return false;
        };
        let duration_ms =
            crate::motion_contracts::retile_duration(prefs.motion_retile_ms as f32, landing_ms);
        if duration_ms <= 0.0 {
            return false;
        }
        println!(
            "GNOS_UX_RETILE state=start dur_ms={duration_ms:.0} contract={} cards={}",
            contract.key(),
            old.len()
        );
        self.deck_retile = Some(DeckRetile {
            old,
            contract,
            duration_ms,
            started: Instant::now(),
            frames: 0,
        });
        self.start_motion_driver(cx);
        true
    }

    /// Apply the running retile to the freshly laid out Deck shape: every
    /// card that was there slides from its old slot to the new one.
    pub(super) fn apply_deck_retile(&self, shape: &mut crate::deck::wave::DeckShape) {
        let Some(retile) = &self.deck_retile else {
            return;
        };
        let elapsed_ms = retile.started.elapsed().as_secs_f32() * 1000.0;
        let p = (elapsed_ms / retile.duration_ms.max(1.0)).clamp(0.0, 1.0);
        for (index, card) in self.deck_cards.iter().enumerate() {
            let Some((_, old)) = retile.old.iter().find(|(key, _)| key == &card.key) else {
                continue;
            };
            let Some(rect) = shape.cards.get_mut(index) else {
                continue;
            };
            let slide = crate::motion_contracts::Retile {
                from: pose(*old),
                to: pose(*rect),
            };
            let at = slide.pose_at(&retile.contract, p);
            *rect = blobin_ui_core::layout::Rect::new(at.x, at.y, at.w, at.h);
        }
    }

    /// Advance the retile; true while it still slides.
    pub(super) fn tick_deck_retile(&mut self) -> bool {
        let Some(retile) = &mut self.deck_retile else {
            return false;
        };
        retile.frames += 1;
        let elapsed_ms = retile.started.elapsed().as_secs_f32() * 1000.0;
        if elapsed_ms >= retile.duration_ms {
            let frames = retile.frames;
            let contract = retile.contract.key();
            println!("GNOS_UX_RETILE state=settled frames={frames} contract={contract}");
            self.deck_retile = None;
            false
        } else {
            true
        }
    }

    /// Start a landing flight for a drop that lands in the Deck's pins.
    /// Returns whether a flight was started (false under a snapping reduced
    /// motion or when there is no resolved contract/slot).
    pub(super) fn start_deck_flight(
        &mut self,
        drag: &crate::deck::drag::DeckDrag,
        target: DropTarget,
        cx: &mut Context<Self>,
    ) -> bool {
        let DropTarget::Insert(at) = target else {
            return false;
        };
        let from_place = match drag.source {
            DragSource::Card { .. } => "held.card",
            DragSource::Tile => "appstack.card",
        };
        let Some(mut contract) = crate::surface_prefs::current().motion_for(from_place, "deck.*")
        else {
            return false;
        };
        if self.effective_reduced_motion() {
            let Some(reduced) = crate::motion_contracts::reduced_contract(&contract) else {
                return false;
            };
            contract = reduced;
        }
        let Some(to) = self.deck_flight_target(drag, at) else {
            return false;
        };
        let ghost = drag.ghost();
        let from = Pose {
            x: ghost.x,
            y: ghost.y,
            w: ghost.width,
            h: ghost.height,
            rot: 0.0,
        };
        let flight = Flight::new(contract.clone(), from, to);
        println!(
            "GNOS_UX_FLIGHT state=start key={} contract={} dur_ms={:.0} path={:?} turn={:?} arc={:.1}",
            drag.key,
            contract.key(),
            contract.dur_ms,
            contract.path,
            contract.turn,
            contract.arc
        );
        self.deck_flight = Some(DeckFlight {
            key: drag.key.clone(),
            name: drag.name.clone(),
            icon: drag.icon.clone(),
            suit: drag.suit,
            flight,
            started: Instant::now(),
        });
        self.start_motion_driver(cx);
        true
    }

    fn deck_flight_target(&self, drag: &crate::deck::drag::DeckDrag, at: usize) -> Option<Pose> {
        let shape = self.deck_shape.as_ref()?;
        let mut rects = shape.cards.clone();
        if matches!(drag.source, DragSource::Card { .. })
            && let Some(index) = self.deck_cards.iter().position(|c| c.key == drag.key)
            && index < rects.len()
        {
            rects.remove(index);
        }
        let rect = if let Some(rect) = rects.get(at) {
            *rect
        } else {
            let last = rects.last()?;
            blobin_ui_core::layout::Rect::new(
                last.x + last.width + crate::deck::gap(),
                last.y,
                last.width,
                last.height,
            )
        };
        Some(Pose {
            x: rect.x,
            y: rect.y,
            w: rect.width,
            h: rect.height,
            rot: 0.0,
        })
    }

    /// Advance the landing flight; true while it still moves.
    pub(super) fn tick_deck_flight(&mut self) -> bool {
        let Some(flight) = &self.deck_flight else {
            return false;
        };
        let elapsed_ms = flight.started.elapsed().as_secs_f32() * 1000.0;
        let duration = flight.flight.contract.dur_ms.max(1.0);
        if elapsed_ms / duration >= 1.0 {
            println!(
                "GNOS_UX_FLIGHT state=settled key={} contract={} p=1.000",
                flight.key,
                flight.flight.contract.key()
            );
            self.deck_flight = None;
            false
        } else {
            true
        }
    }

    /// The landing card, above the Deck and its ghost layer.
    pub(super) fn deck_flight_layer(&self) -> Option<gpui::Div> {
        use crate::motion_contracts::FlightPose;
        use gpui::{IntoElement, ParentElement, Styled, px};
        let active = self.deck_flight.as_ref()?;
        let elapsed_ms = active.started.elapsed().as_secs_f32() * 1000.0;
        let duration = active.flight.contract.dur_ms.max(1.0);
        let p = (elapsed_ms / duration).clamp(0.0, 1.0);
        let pose: FlightPose = active.flight.pose_at(p);
        let prefs = crate::surface_prefs::current();
        let form = prefs.deck_look.card_form;
        let face = prefs.deck_look.card_face;
        let held = crate::deck::held_card(form, face, pose.w, pose.h);
        // The face turns edge-on: its width follows cos(turn), never zero.
        let scale = pose.turn.to_radians().cos().abs().clamp(0.06, 1.0);
        let width = (pose.w * scale).max(1.0);
        let centre = pose.x + pose.w / 2.0;
        let left = centre - width / 2.0;
        let dark = held.dark;
        let bg = if dark {
            crate::theme::fixed(0x252b31ff)
        } else {
            crate::theme::fixed(0xf7f3edff)
        };
        let border = if dark {
            crate::theme::fixed(0x454c54ff)
        } else {
            crate::theme::fixed(crate::theme::edge_warm())
        };
        let ink = if dark {
            crate::theme::fixed(0xf7f3edff)
        } else {
            crate::theme::fixed(0x111418ff)
        };
        let joker = crate::macros::joker_macro(&active.key).and_then(crate::macros::get);
        let red = active.suit == "♦" || active.suit == "♥";
        let idx_ink = if !red {
            ink
        } else if dark {
            crate::theme::fixed(0xffb4abff)
        } else {
            crate::theme::fixed(0xb3261eff)
        };
        let initial = active
            .name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        let glyph_size = held.pip * 0.70;
        let glyph: gpui::AnyElement = if let Some(def) = joker {
            crate::icons::icon(
                def.icon,
                glyph_size,
                if held.tile {
                    crate::macros::JOKER_COLOUR
                } else {
                    0x111418ff
                },
            )
            .into_any_element()
        } else if let Some(path) = &active.icon {
            gpui::img(path.clone())
                .w(px(glyph_size))
                .h(px(glyph_size))
                .rounded(px(4.0))
                .into_any_element()
        } else {
            gpui::div()
                .size(px(glyph_size))
                .rounded(px(if held.tile { 6.0 } else { 7.0 }))
                .bg(if held.tile {
                    crate::theme::fixed(0x252b31ff)
                } else {
                    crate::theme::fixed(0x111418ff)
                })
                .flex()
                .items_center()
                .justify_center()
                .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                .text_size(px(if held.tile { 14.0 } else { 12.0 }))
                .text_color(if held.tile {
                    crate::theme::fixed(0xf7f3edff)
                } else {
                    crate::theme::fixed(0x111418ff)
                })
                .child(initial.clone())
                .into_any_element()
        };
        let pip_colour = crate::theme::fixed(if joker.is_some() {
            (crate::macros::JOKER_COLOUR << 8) | 0xff
        } else {
            crate::deck::stack_view::pip_colour(&active.key)
        });
        let pip = gpui::div()
            .absolute()
            .left(px((width - held.pip) / 2.0))
            .top(px((pose.h - held.pip) / 2.0 - held.pip_lift))
            .w(px(held.pip))
            .h(px(held.pip))
            .when(!held.tile, |d| {
                d.rounded(px(held.pip * 0.30)).bg(pip_colour)
            })
            .flex()
            .items_center()
            .justify_center()
            .child(glyph);
        let card = gpui::div()
            .absolute()
            .left(px(left))
            .top(px(pose.y))
            .w(px(width))
            .h(px(pose.h))
            .rounded(px(held.radius))
            .bg(bg)
            .border_1()
            .border_color(border)
            .shadow(vec![
                gpui::BoxShadow::new(px(0.0), px(8.0), rgba(0x00000073).into())
                    .blur_radius(px(20.0)),
            ])
            .flex()
            .items_center()
            .justify_center()
            .child(pip);
        let card = if held.corners {
            let corner = |top_left: bool| {
                gpui::div()
                    .absolute()
                    .when(top_left, |d| d.left(px(3.0)).top(px(3.0)))
                    .when(!top_left, |d| d.right(px(3.0)).bottom(px(3.0)))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        gpui::div()
                            .font_family(crate::product_fonts::PRODUCT_FONT_BOLD)
                            .text_size(px(10.0))
                            .line_height(px(10.0))
                            .text_color(idx_ink)
                            .child(initial.clone()),
                    )
                    .child(
                        gpui::div()
                            .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                            .text_size(px(9.0))
                            .line_height(px(9.0))
                            .text_color(idx_ink)
                            .child(active.suit),
                    )
            };
            let mut card = card.child(corner(true));
            if form != crate::surface_prefs::CardForm::Tarot {
                card = card.child(corner(false));
            }
            card
        } else {
            card
        };
        Some(
            gpui::div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .size_full()
                .child(card),
        )
    }
}
