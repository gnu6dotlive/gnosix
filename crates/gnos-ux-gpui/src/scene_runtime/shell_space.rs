//! Shell-space negotiation in the scene: the other shell components a
//! contextual menu or sheet must give way to (ADR shell extrusion).

use super::*;
use crate::rail_topology::RailSide;
use crate::shell_space::{Axis, Negotiation, fit_sheet_height, negotiate};

impl SceneHost {
    /// Every shell component currently standing on this output besides the
    /// Deck's own row (which is handled separately by the Deck layout).
    pub(super) fn shell_space_obstacles(
        &self,
        include_tray: bool,
    ) -> Vec<blobin_ui_core::layout::Rect> {
        let mut out = Vec::new();
        if let Some(shape) = &self.deck_shape {
            let base = shape.base;
            out.push(base);
            out.push(crate::product_stash::handle_rect(base));
            if self.global_stash.is_open() {
                let count = self.product_runtime.stashed_applications().len();
                out.push(crate::product_stash::drawer_rect(
                    base,
                    shape.grows_up,
                    count,
                ));
            }
        }
        if let Some(frame) = self.stack.frame() {
            let e = frame.envelope;
            out.push(blobin_ui_core::layout::Rect::new(
                e.x, e.y, e.width, e.height,
            ));
        }
        if let Some(frame) = self.settings.frame() {
            out.push(frame.panel);
        }
        let visible = |frame: &crate::bar_popout_host::PopoutFrame| {
            blobin_ui_core::layout::Rect::new(
                frame.visible.left(),
                frame.visible.top(),
                frame.visible.right() - frame.visible.left(),
                frame.visible.bottom() - frame.visible.top(),
            )
        };
        if let Some(frame) = self.workspaces.frame() {
            out.push(visible(&frame));
        }
        if let Some(frame) = self.overflow.frame() {
            out.push(visible(&frame));
        }
        if let Some(frame) = self.bar_popout.frame() {
            out.push(visible(&frame));
        }
        // FOCUS-01D panels: the quick-settings envelope, the session drawer,
        // the volume/brightness OSD and the notification centre are shell
        // components too; contextual menus give way to them as well.
        for frame in [
            self.utilities.frame(),
            self.session.frame(),
            self.bar_osd.frame(),
        ]
        .into_iter()
        .flatten()
        {
            out.push(visible(&frame));
        }
        if let Some(frame) = self.notification_centre.frame() {
            let p = frame.panel;
            out.push(blobin_ui_core::layout::Rect::new(
                p.x, p.y, p.width, p.height,
            ));
        }
        if include_tray && let Some(frame) = self.tray_menu.frame() {
            out.push(visible(&frame));
        }
        out.retain(|rect| rect.width > 0.5 && rect.height > 0.5);
        out
    }

    /// Negotiate the open Bar menu's place against the shell components: it
    /// slides along its rail to a free slot instead of covering the Deck;
    /// if no free slot exists it takes the least-overlapping place.
    pub(super) fn negotiate_bar_menu(&self, menu: &mut bar_menu::BarMenu) -> Option<Negotiation> {
        let obstacles = self.shell_space_obstacles(true);
        let axis = match menu.side {
            RailSide::Left | RailSide::Right => Axis::Vertical,
            RailSide::Top | RailSide::Bottom => Axis::Horizontal,
        };
        let preferred = blobin_ui_core::layout::Rect::new(
            menu.rect.x,
            menu.rect.y,
            menu.rect.width,
            menu.rect.height,
        );
        let negotiated = negotiate(preferred, self.bar_viewport, &obstacles, axis, 8.0, 8.0);
        if !negotiated.moved {
            return None;
        }
        menu.rect = bar_menu::MenuRect {
            x: negotiated.rect.x,
            y: negotiated.rect.y,
            width: negotiated.rect.width,
            height: negotiated.rect.height,
        };
        Some(negotiated)
    }

    /// The height available to a Deck sheet before it would meet the opposite
    /// shell edge (the Bar on that edge, or the viewport margin).
    pub(super) fn deck_sheet_room(&self) -> f32 {
        let Some(shape) = self.deck_shape.as_ref() else {
            return self.bar_viewport.1;
        };
        let rail = crate::rail_topology::rail_width();
        let margin = 8.0;
        let side = self.rail_side();
        if shape.grows_up {
            let top = if side == RailSide::Top {
                rail + margin
            } else {
                margin
            };
            (shape.base.y - top).max(0.0)
        } else {
            let bottom = if side == RailSide::Bottom {
                rail + margin
            } else {
                margin
            };
            (self.bar_viewport.1 - (shape.base.y + shape.base.height) - bottom).max(0.0)
        }
    }

    /// Fit a Deck sheet's wanted height to the room between the Deck and the
    /// opposite shell edge (`deckRoom` of the mockup).
    pub(super) fn fit_deck_sheet_height(&self, wanted: f32) -> f32 {
        use crate::deck::sheet::{ITEM, SHEET_PAD};
        let minimum = crate::deck::wave::TAB + ITEM + SHEET_PAD;
        let fitted = fit_sheet_height(wanted, self.deck_sheet_room(), minimum);
        if (fitted - wanted).abs() > 0.5 {
            println!(
                "GNOS_UX_SHELL_SPACE surface=deck_sheet strategy=fit wanted={wanted:.0} fitted={fitted:.0} available={:.0}",
                self.deck_sheet_room()
            );
        }
        fitted
    }
}
