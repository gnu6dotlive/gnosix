//! DECK-01D: the scene side of appcard actions (D04, D10, D11).
//!
//! The pure models live in `deck::sheet` (the action sheet and its dwell)
//! and `deck::drag` (drop targets, gaps and the pins a drop leaves). This
//! module routes the pointer to them and carries their outcomes out through
//! the typed capabilities: a window's focus request, a launch naming a
//! desktop action, and the pins store.

use super::*;
use crate::deck::drag::{
    DRAG_SLOP, DeckDrag, DragSource, DropTarget, drop_target, pins_after_drop, unpin_target,
};
use crate::deck::sheet::{SheetItem, row_at, sheet_height, sheet_items, sheet_rows};
use crate::deck::{DeckSpacing, current_look};
use crate::theme::rgba;
use blobin_ui_core::layout::Rect;

/// V-006: a rounded rectangle rotated `angle` radians about `(cx, cy)`,
/// for the leaning held card's canvas face (same path law as the fan).
fn add_held_round_rect(
    builder: &mut gpui::PathBuilder,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    radius: f32,
    angle: f32,
) {
    let hw = w / 2.0;
    let hh = h / 2.0;
    let r = radius.clamp(0.0, hw.min(hh));
    let k = 0.552_284_8 * r;
    let (sin, cos) = angle.sin_cos();
    let at = |x: f32, y: f32| {
        gpui::point(
            gpui::px(cx + x * cos - y * sin),
            gpui::px(cy + x * sin + y * cos),
        )
    };
    builder.move_to(at(-hw + r, -hh));
    builder.line_to(at(hw - r, -hh));
    builder.cubic_bezier_to(at(hw, -hh + r), at(hw - r + k, -hh), at(hw, -hh + r - k));
    builder.line_to(at(hw, hh - r));
    builder.cubic_bezier_to(at(hw - r, hh), at(hw, hh - r + k), at(hw - r + k, hh));
    builder.line_to(at(-hw + r, hh));
    builder.cubic_bezier_to(at(-hw, hh - r), at(-hw + r - k, hh), at(-hw, hh - r + k));
    builder.line_to(at(-hw, -hh + r));
    builder.cubic_bezier_to(at(-hw + r, -hh), at(-hw, -hh + r - k), at(-hw + r - k, -hh));
    builder.close();
}

/// V-006: the leaning held card painted by canvas (face, pip, ring).
struct TiltedHeld {
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    radius: f32,
    angle: f32,
    fill: gpui::Rgba,
    border: gpui::Rgba,
    border_w: f32,
    pip: Option<(f32, f32, f32, f32, gpui::Rgba)>,
}

impl TiltedHeld {
    fn paint(&self, window: &mut gpui::Window, offset: (f32, f32)) {
        let cx = self.cx + offset.0;
        let cy = self.cy + offset.1;
        // Soft held shadow: two wider dark passes under the face.
        for (spread, alpha) in [(6.0, 0x1f), (2.0, 0x2e)] {
            let mut shadow = gpui::PathBuilder::fill();
            add_held_round_rect(
                &mut shadow,
                cx,
                cy + 8.0,
                self.w + spread,
                self.h + spread,
                self.radius + spread / 2.0,
                self.angle,
            );
            if let Ok(path) = shadow.build() {
                window.paint_path(path, gpui::rgba(alpha << 24));
            }
        }
        let mut fill = gpui::PathBuilder::fill();
        add_held_round_rect(&mut fill, cx, cy, self.w, self.h, self.radius, self.angle);
        if let Ok(path) = fill.build() {
            window.paint_path(path, self.fill);
        }
        let mut border = gpui::PathBuilder::stroke(gpui::px(self.border_w));
        add_held_round_rect(&mut border, cx, cy, self.w, self.h, self.radius, self.angle);
        if let Ok(path) = border.build() {
            window.paint_path(path, self.border);
        }
        if let Some((px_cx, px_cy, pw, ph, colour)) = self.pip {
            let mut pip = gpui::PathBuilder::fill();
            add_held_round_rect(
                &mut pip,
                px_cx + offset.0,
                px_cy + offset.1,
                pw,
                ph,
                pw * 0.30,
                self.angle,
            );
            if let Ok(path) = pip.build() {
                window.paint_path(path, colour);
            }
        }
    }
}

/// A primary press on an appcard, waiting to become a click or a drag.
#[derive(Clone, Debug)]
pub(super) struct DeckPress {
    key: String,
    x: f32,
    y: f32,
    /// The pointer within the card, and the card's painted size.
    grab: (f32, f32),
    size: f32,
    height: f32,
    suit: &'static str,
}

/// ADR-013/V-006: a vertical drag of one drawer row; a release reorders the
/// stash, a plain press restores the entry.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct StashRowDrag {
    pub(super) from: usize,
    pub(super) start: (f32, f32),
    pub(super) pointer: (f32, f32),
    pub(super) target: usize,
    pub(super) moved: bool,
}

impl SceneHost {
    /// The row's spacing while a drag reshapes it.
    pub(super) fn deck_spacing(&self) -> DeckSpacing {
        let mut spacing = self
            .deck_drag
            .as_ref()
            .map(|drag| drag.spacing(&self.deck_cards))
            .unwrap_or_default();
        // DECK-MOD-01: the row's modules, as pinned.
        spacing.modules = Some(self.deck_pins.modules.order().to_vec());
        spacing
    }

    /// The sheet's rows where they stand this frame, and its clip.
    pub(super) fn deck_sheet_rows(
        &self,
    ) -> Option<(Vec<crate::deck::sheet::SheetRow>, Vec<Rect>, Rect)> {
        let shape = self.deck_shape.as_ref()?;
        let tab = shape.tab.as_ref()?;
        if self.deck_sheet_items.is_empty() || self.deck_wave.sheet_shown().is_none() {
            return None;
        }
        let (rows, lines) = sheet_rows(&self.deck_sheet_items, tab.body, shape.grows_up);
        Some((rows, lines, tab.clip))
    }

    /// The pointer moved while a sheet is out: above the Deck's row it holds
    /// the wave and hovers the sheet's rows. Returns whether it held.
    pub(super) fn deck_sheet_hold(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        if !self.deck_sheet.is_open() {
            return false;
        }
        let Some(shape) = &self.deck_shape else {
            return false;
        };
        if !shape.bounds.contains(x, y) || shape.base.contains(x, y) {
            return false;
        }
        let row = self
            .deck_sheet_rows()
            .and_then(|(rows, _, clip)| row_at(&rows, clip, x, y));
        if self.deck_sheet.set_hovered(row) {
            cx.notify();
        }
        true
    }

    /// The card under the pointer changed: a new card closes any sheet and
    /// starts its dwell.
    pub(super) fn deck_sheet_hover(&mut self, key: Option<&str>, cx: &mut Context<Self>) {
        let was_open = self.deck_sheet.is_open();
        let token = self.deck_sheet.hover(key);
        if was_open && !self.deck_sheet.is_open() {
            self.deck_wave.set_sheet(None);
            self.report_deck_sheet_closed("card");
            self.deck_sheet_moved(cx);
        }
        let idle = self.deck_drag.is_none() && self.deck_press.is_none();
        if let Some(token) = token.filter(|_| idle) {
            cx.spawn(async move |this, cx| {
                let dwell = crate::surface_prefs::current().behaviour.sheet_dwell();
                cx.background_executor().timer(dwell).await;
                let _ = this.update(cx, |view, cx| view.deck_dwell_elapsed(token, cx));
            })
            .detach();
        }
    }

    fn deck_dwell_elapsed(&mut self, token: u64, cx: &mut Context<Self>) {
        let busy = self.deck_drag.is_some()
            || self.deck_press.is_some()
            || self.settings.is_open()
            || self.stack.is_visible();
        if busy || !self.deck_sheet.dwell_elapsed(token) {
            return;
        }
        self.open_deck_sheet("dwell", cx);
    }

    /// Grow the sheet's card tab into its sheet.
    fn open_deck_sheet(&mut self, trigger: &str, cx: &mut Context<Self>) {
        let Some(key) = self.deck_sheet.card().map(str::to_owned) else {
            return;
        };
        let Some(card) = self.deck_cards.iter().find(|c| c.key == key).cloned() else {
            self.deck_sheet.close();
            return;
        };
        let actions = card
            .entry
            .as_ref()
            .and_then(|(entry, generation)| {
                self.product_runtime
                    .installed_applications()
                    .into_iter()
                    .find(|c| {
                        c.reference.entry() == entry && c.reference.generation() == generation
                    })
            })
            .map(|content| content.actions)
            .unwrap_or_default();
        let runtime = &self.product_runtime;
        let items = sheet_items(&card, &actions, |w| runtime.application_is_focused(w));
        if items.is_empty() {
            self.deck_sheet.close();
            return;
        }
        let fitted = self.fit_deck_sheet_height(sheet_height(&items));
        self.deck_wave.set_sheet(Some(fitted));
        println!(
            "GNOS_UX_DECK_SHEET state=open trigger={trigger} key={key} items=[{}]",
            items
                .iter()
                .map(SheetItem::receipt)
                .collect::<Vec<_>>()
                .join(";")
        );
        self.deck_sheet_items = items;
        self.deck_sheet_reported = None;
        self.deck_sheet_moved(cx);
    }

    pub(super) fn close_deck_sheet(&mut self, reason: &str, cx: &mut Context<Self>) -> bool {
        let was_menu = self.deck_sheet.card() == Some("modmenu");
        if !self.deck_sheet.close() {
            return false;
        }
        self.deck_wave.set_sheet(None);
        if was_menu {
            self.deck_wave.hover(None);
        }
        self.report_deck_sheet_closed(reason);
        self.deck_sheet_moved(cx);
        true
    }

    /// ADR-018: whether the modules' menu sheet is open.
    pub(super) fn deck_menu_sheet_open(&self) -> bool {
        self.deck_sheet.is_open() && self.deck_sheet.card() == Some("modmenu")
    }

    /// ADR-018: open the modules' menu sheet (one row per pinned module).
    fn open_deck_menu_sheet(&mut self, trigger: &str, cx: &mut Context<Self>) {
        let items: Vec<SheetItem> = self
            .deck_pins
            .modules
            .order()
            .iter()
            .copied()
            .map(SheetItem::Module)
            .collect();
        if items.is_empty() {
            return;
        }
        if !self.deck_sheet.toggle("modmenu") {
            return;
        }
        let label = gnos_i18n::t("Modules").to_owned();
        self.deck_wave.hover(Some((usize::MAX, label)));
        let fitted = self.fit_deck_sheet_height(crate::deck::sheet::sheet_height(&items));
        self.deck_wave.set_sheet(Some(fitted));
        println!(
            "GNOS_UX_DECK_SHEET state=open trigger={trigger} key=modmenu items=[{}]",
            items
                .iter()
                .map(SheetItem::receipt)
                .collect::<Vec<_>>()
                .join(";")
        );
        self.deck_sheet_items = items;
        self.deck_sheet_reported = None;
        self.deck_sheet_moved(cx);
    }

    /// ADR-018: a press on the « Modules » token opens or closes its sheet.
    pub(super) fn toggle_deck_menu_sheet(&mut self, cx: &mut Context<Self>) {
        if self.deck_menu_sheet_open() {
            self.close_deck_sheet("press", cx);
        } else {
            self.close_deck_sheet("press", cx);
            self.open_deck_menu_sheet("press", cx);
        }
        cx.notify();
    }

    /// The sheet's target changed: the wave retracts or extrudes it.
    fn deck_sheet_moved(&mut self, cx: &mut Context<Self>) {
        if self.effective_reduced_motion() {
            self.tick_deck();
        }
        self.start_motion_driver(cx);
        cx.notify();
    }

    fn report_deck_sheet_closed(&mut self, reason: &str) {
        println!("GNOS_UX_DECK_SHEET state=closed reason={reason}");
        self.deck_sheet_reported = None;
    }

    /// `GNOS_UX_DECK_SHEET state=settled` once an open sheet stands still:
    /// its extent and every row, for the harness to aim at.
    pub(super) fn report_deck_sheet(&mut self) {
        if !self.deck_sheet.is_open() {
            return;
        }
        let Some((rows, _, clip)) = self.deck_sheet_rows() else {
            return;
        };
        let r = |r: &Rect| format!("[{:.1},{:.1},{:.1},{:.1}]", r.x, r.y, r.width, r.height);
        let rows = rows
            .iter()
            .map(|row| {
                format!(
                    "{{{} rect={}}}",
                    self.deck_sheet_items[row.item].receipt(),
                    r(&row.rect)
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        let line = format!(
            "key={} sheet={} rows=[{rows}]",
            self.deck_sheet.card().unwrap_or("None"),
            r(&clip)
        );
        if self.deck_sheet_reported.as_deref() != Some(line.as_str()) {
            println!("GNOS_UX_DECK_SHEET state=settled {line}");
            self.deck_sheet_reported = Some(line);
        }
    }

    /// `GNOS_UX_DECK_DRAG state=settled` once a drag's gaps stand still: its
    /// target, the open gap and the cards that stand, as painted.
    pub(super) fn report_deck_drag(&mut self) {
        let Some(drag) = &self.deck_drag else {
            self.deck_drag_reported = None;
            return;
        };
        let Some(shape) = &self.deck_shape else {
            return;
        };
        if drag.needs_frame() || self.deck_wave.needs_frame() {
            return;
        }
        let r = |r: &Rect| format!("[{:.1},{:.1},{:.1},{:.1}]", r.x, r.y, r.width, r.height);
        let cards = self
            .deck_cards
            .iter()
            .zip(&shape.cards)
            .filter(|(card, _)| card.key != drag.key)
            .map(|(card, rect)| format!("{{{} rect={}}}", card.key, r(rect)))
            .collect::<Vec<_>>()
            .join(";");
        let gaps = shape.gaps.iter().map(r).collect::<Vec<_>>().join(";");
        let line = format!(
            "key={} target={} base={} gaps=[{gaps}] cards=[{cards}]",
            drag.key,
            drag.target().receipt(),
            r(&shape.base)
        );
        if self.deck_drag_reported.as_deref() != Some(line.as_str()) {
            println!("GNOS_UX_DECK_DRAG state=settled {line}");
            self.deck_drag_reported = Some(line);
        }
    }

    /// A press that has travelled past the slop becomes a drag of its card,
    /// when the card is a catalog entry.
    pub(super) fn deck_press_moved(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let Some(press) = self.deck_press.clone() else {
            return;
        };
        if (x - press.x).hypot(y - press.y) <= DRAG_SLOP {
            return;
        }
        let Some(card) = self.deck_cards.iter().find(|c| c.key == press.key).cloned() else {
            return;
        };
        if card.entry.is_none()
            && card.windows.is_empty()
            && crate::macros::joker_macro(&card.key).is_none()
        {
            return;
        }
        self.deck_press = None;
        let icon = card.icon.as_deref().and_then(|name| self.app_icon(name));
        let drag = DeckDrag::new(
            DragSource::Card {
                pinned: card.pinned,
            },
            card.key.clone(),
            card.name.clone(),
            icon,
            (x, y),
            press.grab,
            press.size,
            press.height,
            press.suit,
        );
        self.begin_deck_drag(drag, "card", cx);
    }

    /// A tile pulled out of the AppStack's grid.
    pub(super) fn deck_tile_drag(
        &mut self,
        row: crate::deck::stack::AppRow,
        cx: &mut Context<Self>,
    ) {
        let pointer = self.deck_last_pointer.unwrap_or((0.0, 0.0));
        // V-008 (K6/O8): a Joker tile is carried by its joker key, so its
        // ghost paints the Joker face and a drop on the desktop plays the
        // macro; an application tile keeps its catalog entry.
        let key = row
            .joker
            .map(crate::macros::joker_key)
            .unwrap_or_else(|| row.entry.as_str().to_owned());
        let suit = if row.joker.is_some() {
            "★"
        } else {
            crate::deck::suit_for_categories(&row.categories)
        };
        let drag = DeckDrag::new(
            DragSource::Tile,
            key,
            row.name.clone(),
            row.icon.clone(),
            pointer,
            (current_look().card_w / 2.0, current_look().card_w / 2.0),
            current_look().card_w,
            current_look().card_h,
            suit,
        );
        self.begin_deck_drag(drag, "tile", cx);
    }

    fn begin_deck_drag(&mut self, drag: DeckDrag, source: &str, cx: &mut Context<Self>) {
        self.close_deck_sheet("drag", cx);
        self.deck_wave.hover(None);
        println!(
            "GNOS_UX_DECK_DRAG state=start source={source} key={}",
            drag.key
        );
        self.deck_drag = Some(drag);
        self.deck_drag_moved(None, cx);
    }

    /// The carried app follows the pointer; the Deck aims its gap.
    pub(super) fn deck_drag_moved(&mut self, pointer: Option<(f32, f32)>, cx: &mut Context<Self>) {
        let Some(mut drag) = self.deck_drag.take() else {
            return;
        };
        let reduced = self.effective_reduced_motion();
        if let Some(pointer) = pointer {
            drag.point(pointer, Instant::now(), reduced);
        }
        if let Some(shape) = &self.deck_shape {
            // DECK-FORM-01D: a turned Deck is asked unturned.
            let (shape, pointer) = shape.localised(drag.pointer);
            let target = drop_target(shape, &self.deck_cards, &drag, pointer);
            if drag.retarget(target) {
                println!(
                    "GNOS_UX_DECK_DRAG state=target key={} target={} pointer={:.1},{:.1}",
                    drag.key,
                    target.receipt(),
                    drag.pointer.0,
                    drag.pointer.1
                );
            }
        }
        let snap = self.effective_reduced_motion();
        self.deck_drag = Some(drag);
        if snap {
            self.tick_deck();
        }
        self.start_motion_driver(cx);
        cx.notify();
    }

    /// The release of a drag: pin, move, unpin or nothing.
    fn deck_drop(&mut self, pointer: (f32, f32), window: &mut Window, cx: &mut Context<Self>) {
        self.deck_drag_moved(Some(pointer), cx);
        let Some(drag) = self.deck_drag.take() else {
            return;
        };
        // ADR-025: a running window card dropped on a Bar workspace cell
        // flies there under `held.card->bar.ws` and asks the activation
        // authority to move its window to that workspace.
        if matches!(drag.source, DragSource::Card { .. })
            && self
                .deck_cards
                .iter()
                .find(|c| c.key == drag.key)
                .is_some_and(|c| !c.windows.is_empty())
            && let Some((ws_index, ws_rect)) =
                self.bar_popout.workspace_rect_at(pointer.0, pointer.1)
        {
            self.start_bar_ws_flight(&drag, ws_rect, cx);
            let card = self.deck_cards.iter().find(|c| c.key == drag.key).cloned();
            if let Some(card) = card {
                let focused = card
                    .windows
                    .iter()
                    .find(|w| self.product_runtime.application_is_focused(w))
                    .or_else(|| card.windows.first())
                    .cloned();
                let destination = self
                    .product_runtime
                    .workspace_manager_targets()
                    .get(ws_index)
                    .cloned();
                if let (Some(window), Some(destination)) = (focused, destination) {
                    let record = self.product_controller.move_application(
                        &mut self.product_runtime,
                        window.clone(),
                        destination,
                    );
                    println!(
                        "GNOS_UX_BAR_WS action=move key={} ws={ws_index} pid={} outcome={}",
                        drag.key,
                        window.process_id,
                        record.terminal.map_or("NONE", |t| t.as_str())
                    );
                } else {
                    println!(
                        "GNOS_UX_BAR_WS action=move key={} ws={ws_index} outcome=NO_TARGET",
                        drag.key
                    );
                }
            }
            self.deck_wave_reported = None;
            cx.notify();
            return;
        }
        let target = drag.target();
        println!(
            "GNOS_UX_DECK_DRAG state=drop key={} target={}",
            drag.key,
            target.receipt()
        );
        if target == DropTarget::Stash {
            // ADR-025: a running window card flies to the stash card under
            // `desktop.window->deck.stash.card`.
            self.start_stash_flight(&drag, cx);
            self.drop_on_stash(&drag.key, cx);
            self.deck_wave_reported = None;
            cx.notify();
            return;
        }
        if target == DropTarget::Launch && !drag.key.starts_with("class:") {
            self.start_launch_flight(&drag, pointer, cx);
        }
        let op = match (target, drag.source) {
            (DropTarget::Cancel, _) => None,
            (DropTarget::Launch, _) => {
                // V-008 (K6/O8): a Joker dropped on the desktop plays its
                // macro (the mockup's `launchAt` / `dropStackCard`).
                if let Some(macro_id) = crate::macros::joker_macro(&drag.key) {
                    // V-008: the drop place decides: the macro's workspace
                    // step is skipped and its first window opens on the
                    // workspace under the drop (or the active one).
                    let ws = self
                        .bar_popout
                        .workspace_rect_at(pointer.0, pointer.1)
                        .map(|(index, _)| index)
                        .or_else(|| {
                            let targets = self.product_runtime.workspace_manager_targets();
                            targets
                                .iter()
                                .position(|w| self.product_runtime.workspace_manager_is_active(w))
                        });
                    self.run_macro(
                        macro_id,
                        Some(super::macros_host::MacroPlace { ws }),
                        window,
                        cx,
                    );
                } else {
                    self.launch_entry_key(&drag.key, cx);
                }
                None
            }
            (DropTarget::Remove, _) => Some("unpin"),
            (DropTarget::Insert(_), DragSource::Card { pinned: true }) => Some("move"),
            (DropTarget::Insert(_), _) => Some("pin"),
            (DropTarget::Stash, _) => None,
        };
        // ADR-025: a drop that lands in the Deck flies from the held card to
        // its slot under the resolved `held.card->deck.*` contract; the cards
        // already there retile under `desktop.layout` before it lands.
        let old_cards: Vec<(String, blobin_ui_core::layout::Rect)> = self
            .deck_shape
            .as_ref()
            .map(|shape| {
                self.deck_cards
                    .iter()
                    .zip(shape.cards.iter())
                    .map(|(card, rect)| (card.key.clone(), *rect))
                    .collect()
            })
            .unwrap_or_default();
        if matches!(target, DropTarget::Insert(_)) {
            self.start_deck_flight(&drag, target, cx);
            if let Some(landing_ms) = self
                .deck_flight
                .as_ref()
                .map(|flight| flight.flight.contract.dur_ms)
            {
                self.start_deck_retile(old_cards, landing_ms, cx);
            }
        }
        if let Some(op) = op {
            self.drop_on_pins(&drag.key, target, op, cx);
        }
        // The wave picks the pointer up again where the drop left it.
        self.deck_wave_reported = None;
        cx.notify();
    }

    /// DECK-04: launch a new instance of the application `key` names (an
    /// entry id), as the AppStack does.
    fn launch_entry_key(&mut self, key: &str, cx: &mut Context<Self>) {
        self.refresh_product_runtime();
        let Some(selected) = self
            .product_runtime
            .installed_applications()
            .into_iter()
            .find(|c| c.reference.entry().as_str() == key)
        else {
            println!("GNOS_UX_DECK_LAUNCH entry={key} outcome=STALE detail=not_installed");
            return;
        };
        let entry = selected.reference.entry().clone();
        let record =
            crate::product_launch::launch_application(&mut self.product_runtime, &selected);
        // CURSOR-01B: the pointer says it is starting until its window is
        // there.
        #[cfg(feature = "component-lab")]
        self.note_launch(&record, cx);
        let launched = record.terminal.as_ref().is_some_and(|t| t.is_launched());
        println!(
            "GNOS_UX_DECK_LAUNCH entry={} via=drop outcome={} detail={}",
            record.entry.as_str(),
            record.terminal.as_ref().map_or("NONE", |t| t.code()),
            record.detail
        );
        if launched {
            self.stack.record_launch(&entry);
        }
        cx.notify();
    }

    /// ADR-014/V-006: a running card dropped on the stash handle puts its
    /// focused window (else its first) in `special:stash`.
    fn drop_on_stash(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(card) = self.deck_cards.iter().find(|c| c.key == key).cloned() else {
            return;
        };
        let focused = card
            .windows
            .iter()
            .find(|window| self.product_runtime.application_is_focused(window))
            .or_else(|| card.windows.first())
            .cloned();
        let Some(window) = focused else {
            println!("GNOS_UX_DECK_DRAG state=drop key={key} target=stash outcome=no_window");
            return;
        };
        let title = if window.title.trim().is_empty() {
            card.name.clone()
        } else {
            window.title.clone()
        };
        let outcome = crate::product_stash::stash_window(&window.class, &title);
        println!(
            "GNOS_UX_DECK_DRAG state=drop key={key} target=stash class={} outcome={outcome:?}",
            window.class
        );
        self.refresh_product_runtime();
        cx.notify();
    }

    /// Apply a drop to the pins store.
    fn drop_on_pins(&mut self, key: &str, target: DropTarget, op: &str, cx: &mut Context<Self>) {
        let visible: Vec<String> = self
            .deck_cards
            .iter()
            .filter(|c| c.pinned)
            .map(|c| c.key.clone())
            .collect();
        let pins = pins_after_drop(&self.deck_pins.pinned, &visible, key, target);
        self.save_deck_pins(pins, op, key, cx);
    }

    /// Persist new pins. With a writable durable profile (R12, DECK-01F)
    /// they are a profile edit; otherwise the pins store (DeckPins,
    /// `gnosix.deck.v1`). A store that was refused at start is never
    /// rewritten; a failed write keeps the pins as they were.
    fn save_deck_pins(&mut self, pins: Vec<String>, op: &str, key: &str, cx: &mut Context<Self>) {
        // ADR-015: while the default hand is shown, its visible cards are
        // the baseline; the first edit turns them into an explicit list.
        let defaults_active = self.deck_defaults_allowed && self.deck_pins.pinned.is_empty();
        let current: Vec<String> = if defaults_active {
            self.deck_cards
                .iter()
                .filter(|card| card.pinned)
                .map(|card| card.key.clone())
                .collect()
        } else {
            self.deck_pins.pinned.clone()
        };
        #[cfg(feature = "r12-production-client")]
        if pins != current && self.deck_pins_profiled(cx) {
            let outcome = self.write_deck_pins(&pins, cx);
            if outcome == "SENT" {
                self.deck_pins_pending = Some((pins.clone(), Instant::now()));
                self.deck_pins.pinned = pins;
                self.deck_defaults_allowed = false;
            }
            println!(
                "GNOS_UX_DECK_PIN op={op} key={key} outcome={outcome} store=profile pins=[{}]",
                self.deck_pins.pinned.join(";")
            );
            return;
        }
        #[cfg(not(feature = "r12-production-client"))]
        let _ = &cx;
        let outcome = if pins == current {
            "UNCHANGED".to_owned()
        } else if !self.deck_pins_writable {
            "REFUSED detail=store_unreadable".to_owned()
        } else if let Some(path) = crate::deck::DeckPins::default_path() {
            let next = crate::deck::DeckPins {
                pinned: pins,
                modules: self.deck_pins.modules.clone(),
            };
            match next.save(&path) {
                Ok(()) => {
                    self.deck_pins = next;
                    self.deck_defaults_allowed = false;
                    "SAVED".to_owned()
                }
                Err(error) => format!("FAILED detail={error}"),
            }
        } else {
            "REFUSED detail=no_state_dir".to_owned()
        };
        println!(
            "GNOS_UX_DECK_PIN op={op} key={key} outcome={outcome} pins=[{}]",
            self.deck_pins.pinned.join(";")
        );
    }

    /// DECK-MOD-01: persist the Deck's modules. They live in the pins store
    /// (`gnosix.deck.v1`) even when the pins themselves are a profile edit:
    /// the stored pins are read back and kept as they are, only the modules
    /// change. A store refused at start is never rewritten; a failed write
    /// keeps the modules as they were.
    pub(super) fn save_deck_modules(
        &mut self,
        modules: crate::deck::modules::DeckModules,
        cx: &mut Context<Self>,
    ) -> String {
        if modules == self.deck_pins.modules {
            return "UNCHANGED".to_owned();
        }
        if !self.deck_pins_writable {
            return "REFUSED detail=store_unreadable".to_owned();
        }
        let Some(path) = crate::deck::DeckPins::default_path() else {
            return "REFUSED detail=no_state_dir".to_owned();
        };
        let mut stored = match crate::deck::DeckPins::load(&path) {
            Ok(stored) => stored,
            Err(error) => return format!("REFUSED detail=store_{error}"),
        };
        stored.modules = modules.clone();
        // ADR-015: if the default hand fills the Deck, record what is shown
        // with the modules so a restart does not lose the cards.
        if self.deck_defaults_allowed && self.deck_pins.pinned.is_empty() {
            stored.pinned = self
                .deck_cards
                .iter()
                .filter(|card| card.pinned)
                .map(|card| card.key.clone())
                .collect();
        }
        match stored.save(&path) {
            Ok(()) => {
                self.deck_pins.pinned = stored.pinned;
                self.deck_pins.modules = modules;
                self.deck_defaults_allowed = false;
                self.deck_module_press = None;
                self.start_motion_driver(cx);
                cx.notify();
                "SAVED".to_owned()
            }
            Err(error) => format!("FAILED detail={error}"),
        }
    }

    /// DECK-MOD-01: a click on a module's card.
    pub(super) fn deck_module_activate(
        &mut self,
        module: crate::deck::modules::DeckModuleId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::deck::modules::DeckModuleId;
        println!(
            "GNOS_UX_DECK_MODULE module={} op=activate",
            module.manifest_id()
        );
        match module {
            DeckModuleId::AppStack => {
                // SETTINGS-DECK-01 (P02): from Settings, the magnifier
                // switches the panel to the AppStack; Settings goes in.
                let from_settings = self.settings.is_open()
                    && matches!(
                        self.stack.content(),
                        crate::deck::stack::PanelContent::Hosted { .. }
                    );
                let outcome = self.stack.toggle();
                self.apply_stack_outcome(outcome, window, cx);
                if from_settings {
                    self.attention_close(&[crate::attention::Attendant::Settings], cx);
                }
            }
            DeckModuleId::Settings => {
                self.attention_toggle(crate::attention::Attendant::Settings, cx);
            }
            DeckModuleId::Dictation => self.dictation_toggle_from_deck(),
        }
    }

    /// HANDY-03: what the dictation card shows, read from the observed
    /// publishers (INDICATOR1). Without the indicator client there is no
    /// publisher to read, and the card says so.
    pub(super) fn dictation_face(&self) -> crate::deck::modules::DictationFace {
        use crate::deck::modules::DictationFace;
        #[cfg(feature = "indicator-production-client")]
        {
            use gnos_ux_indicator_client::IndicatorState;
            let registry = crate::product_indicator::registry();
            let active = registry
                .active_publisher()
                .map(|snapshot| match snapshot.state {
                    IndicatorState::Recording => DictationFace::Recording,
                    IndicatorState::Transcribing => DictationFace::Transcribing,
                    IndicatorState::Idle => DictationFace::Idle,
                });
            DictationFace::from_published(registry.publishers().len(), active)
        }
        #[cfg(not(feature = "indicator-production-client"))]
        DictationFace::Unavailable
    }

    /// HANDY-03: a click on the dictation card asks the publisher to toggle
    /// (`gnos.ux.Indicator1Control.Toggle`, the advanced compatibility
    /// support Gnosix offers Handy). The call leaves the UI thread: a
    /// publisher that does not answer must not freeze the scene. Its
    /// outcome is a receipt; the card changes only when the publisher
    /// publishes a new state.
    fn dictation_toggle_from_deck(&self) {
        use crate::deck::modules::DictationActivation;
        let face = self.dictation_face();
        match face.activation() {
            DictationActivation::Refused(detail) => println!(
                "GNOS_UX_DECK_DICTATION op=toggle face={} outcome=REFUSED detail={detail}",
                face.as_str()
            ),
            DictationActivation::Toggle => {
                #[cfg(feature = "indicator-production-client")]
                {
                    let Some(target) = crate::product_indicator::registry().control_target() else {
                        println!(
                            "GNOS_UX_DECK_DICTATION op=toggle face={} outcome=REFUSED detail=no_target",
                            face.as_str()
                        );
                        return;
                    };
                    let face = face.as_str();
                    std::thread::spawn(move || {
                        match crate::product_indicator::toggle_publisher(&target) {
                            Ok(()) => println!(
                                "GNOS_UX_DECK_DICTATION op=toggle face={face} target={target} outcome=SENT"
                            ),
                            Err(error) => println!(
                                "GNOS_UX_DECK_DICTATION op=toggle face={face} target={target} outcome=FAILED detail={error}"
                            ),
                        }
                    });
                }
                #[cfg(not(feature = "indicator-production-client"))]
                println!(
                    "GNOS_UX_DECK_DICTATION op=toggle face={} outcome=REFUSED detail=no_indicator_client",
                    face.as_str()
                );
            }
        }
    }

    /// ADR-012/V-006: the drawer's ordered entries, synced with the observed
    /// stash and enriched from the application catalogue (the icon and suit
    /// of the card's face when the window class resolves to an entry).
    pub(super) fn sync_stash_entries(&mut self) -> Vec<crate::product_stash::StashEntry> {
        // ADR-029: one cache state (open + order) shared by all monitors and
        // scenes — the global handle owns the order and the drawer flag.
        let stashed = self.product_runtime.stashed_applications();
        let keys = crate::product_stash::stash_keys(stashed);
        self.global_stash.merge_observed(&keys);
        let order = self.global_stash.order();
        let mut entries = crate::product_stash::entries_in_order(stashed, &order);
        let catalog = self.product_runtime.application_catalog();
        let installed = self.product_runtime.installed_applications();
        for entry in &mut entries {
            if let Some(id) = crate::reference_bar::resolve_window_entry(catalog, &entry.class)
                && let Some(app) = installed.iter().find(|app| app.reference.entry() == &id)
            {
                entry.icon = app.icon.clone();
                entry.suit = crate::deck::suit_for_categories(&app.categories);
            }
        }
        entries
    }

    /// Primary press. Returns whether the Deck took it.
    pub(super) fn deck_pointer_down(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        if self.bar_panel_open() {
            return false;
        }
        // ADR-011/ADR-012/V-006: the stash handle toggles its drawer; a row
        // of the drawer draws that window back; an outside press closes it.
        if !self.settings.is_open() && !self.stack.is_visible() {
            if self
                .deck_shape
                .as_ref()
                .is_some_and(|shape| crate::product_stash::handle_rect(shape.base).contains(x, y))
            {
                let open = self.global_stash.toggle_open();
                notify_stash_scenes(cx);
                println!(
                    "GNOS_UX_STASH state=drawer open={} count={}",
                    open,
                    self.product_runtime.stashed_applications().len()
                );
                self.refresh_product_runtime();
                cx.notify();
                return true;
            }
            if self.global_stash.is_open()
                && let Some(shape) = self.deck_shape.as_ref().cloned()
            {
                let entries = self.sync_stash_entries();
                let face_h = crate::product_stash::drawer_face_height(
                    crate::surface_prefs::current().deck_look.card_form,
                );
                let drawer =
                    crate::product_stash::drawer_rect(shape.base, shape.grows_up, entries.len());
                if drawer.contains(x, y) {
                    for index in 0..entries.len() {
                        if crate::product_stash::drawer_card_rect(
                            drawer,
                            index,
                            entries.len(),
                            face_h,
                        )
                        .contains(x, y)
                        {
                            self.stash_drag = Some(StashRowDrag {
                                from: index,
                                start: (x, y),
                                pointer: (x, y),
                                target: index,
                                moved: false,
                            });
                            return true;
                        }
                    }
                    return true;
                }
                self.global_stash.set_open(false);
                notify_stash_scenes(cx);
                println!("GNOS_UX_STASH state=drawer open=false reason=outside");
                self.refresh_product_runtime();
                cx.notify();
                return true;
            }
        }
        // SETTINGS-DECK-01 (P02): while the Deck's panel is out, its
        // buttons still choose (the gear, the magnifier when it is a card,
        // the microphone); the appcards wait.
        if self.settings.is_open() || self.stack.is_visible() {
            // Folded, the AppStack's card is the search field; beside a
            // turned Deck it stays the button (DECK-FORM-01D).
            let appstack_field = self.stack.is_visible()
                && self.stack.content() == crate::deck::stack::PanelContent::AppStack
                && self.deck_turn.is_none();
            let module = self
                .deck_shape
                .as_ref()
                .and_then(|shape| shape.module_at(x, y))
                .filter(|module| {
                    !(appstack_field && *module == crate::deck::modules::DeckModuleId::AppStack)
                });
            if module.is_some() {
                self.deck_module_press = module;
                return true;
            }
            // Q4 (M6): a press on the hand closes the AppStack unless the
            // Deck keeps it open for a card to be dropped and disarmed.
            #[cfg(feature = "component-lab")]
            if !self.settings.is_open()
                && self.stack.is_visible()
                && self.stack.content() == crate::deck::stack::PanelContent::AppStack
                && !crate::surface_prefs::current().appstack.keep_on_hand
                && self
                    .deck_shape
                    .as_ref()
                    .is_some_and(|shape| shape.card_at(x, y).is_some())
            {
                let outcome = self.stack.close();
                if outcome.closed {
                    self.appstack_search
                        .update(cx, |search, cx| search.clear(cx));
                    self.report_stack("closed");
                    self.start_motion_driver(cx);
                    cx.notify();
                }
                return true;
            }
            return false;
        }
        if self
            .deck_shape
            .as_ref()
            .is_some_and(|shape| shape.menu_at(x, y))
        {
            self.toggle_deck_menu_sheet(cx);
            return true;
        }
        if self.deck_sheet.is_open() {
            let in_sheet = self
                .deck_shape
                .as_ref()
                .and_then(|s| s.tab.as_ref())
                .is_some_and(|tab| tab.clip.contains(x, y));
            if in_sheet {
                let row = self
                    .deck_sheet_rows()
                    .and_then(|(rows, _, clip)| row_at(&rows, clip, x, y));
                self.deck_sheet.press(row);
                return true;
            }
            if self.deck_menu_sheet_open() {
                self.close_deck_sheet("press", cx);
                return true;
            }
        }
        let Some(shape) = &self.deck_shape else {
            return false;
        };
        // DECK-MOD-01: a module's card is its own button.
        if let Some(module) = shape.module_at(x, y) {
            self.deck_module_press = Some(module);
            self.close_deck_sheet("press", cx);
            return true;
        }
        let Some(index) = shape.card_at(x, y) else {
            self.close_deck_sheet("press", cx);
            return false;
        };
        let (Some(card), Some(rect)) = (self.deck_cards.get(index), shape.cards.get(index)) else {
            return false;
        };
        self.deck_press = Some(DeckPress {
            key: card.key.clone(),
            x,
            y,
            grab: (x - rect.x, y - rect.y),
            size: rect.width.max(1.0),
            height: rect.height.max(1.0),
            suit: card.suit,
        });
        self.close_deck_sheet("press", cx);
        true
    }

    /// Primary release. Returns whether the Deck took it.
    pub(super) fn deck_pointer_up(
        &mut self,
        x: f32,
        y: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(drag) = self.stash_drag.take() {
            if drag.moved {
                let drawer = self.deck_shape.as_ref().map(|shape| {
                    crate::product_stash::drawer_rect(
                        shape.base,
                        shape.grows_up,
                        self.product_runtime.stashed_applications().len(),
                    )
                });
                let dropped_outside = drawer.is_some_and(|drawer| !drawer.contains(x, y));
                if dropped_outside {
                    let entries = self.sync_stash_entries();
                    let face_h = crate::product_stash::drawer_face_height(
                        crate::surface_prefs::current().deck_look.card_form,
                    );
                    let card_rect = self.deck_shape.as_ref().map(|shape| {
                        let drawer = crate::product_stash::drawer_rect(
                            shape.base,
                            shape.grows_up,
                            entries.len(),
                        );
                        crate::product_stash::drawer_card_rect(
                            drawer,
                            drag.from,
                            entries.len(),
                            face_h,
                        )
                    });
                    if let Some(entry) = entries.get(drag.from) {
                        let outcome =
                            crate::product_stash::restore_window(&entry.class, &entry.title);
                        println!(
                            "GNOS_UX_STASH state=restore entry={} via=drag class={} title={:?} outcome={outcome:?}",
                            drag.from, entry.class, entry.title
                        );
                        if let Some(rect) = card_rect {
                            self.start_stash_restore_flight(entry, rect, Some((x, y)), cx);
                        }
                    }
                    self.global_stash.set_open(false);
                    notify_stash_scenes(cx);
                    self.refresh_product_runtime();
                    cx.notify();
                    return true;
                }
                let (from, to) = (drag.from, drag.target);
                if self.global_stash.move_entry(from, to) {
                    notify_stash_scenes(cx);
                    let order = self
                        .sync_stash_entries()
                        .iter()
                        .map(|entry| entry.label().to_owned())
                        .collect::<Vec<_>>()
                        .join(";");
                    println!("GNOS_UX_STASH state=reorder from={from} to={to} order=[{order}]");
                } else {
                    println!("GNOS_UX_STASH state=reorder from={from} to={to} changed=false");
                }
                self.refresh_product_runtime();
                cx.notify();
            } else {
                let entries = self.sync_stash_entries();
                let face_h = crate::product_stash::drawer_face_height(
                    crate::surface_prefs::current().deck_look.card_form,
                );
                let card_rect = self.deck_shape.as_ref().map(|shape| {
                    let drawer = crate::product_stash::drawer_rect(
                        shape.base,
                        shape.grows_up,
                        entries.len(),
                    );
                    crate::product_stash::drawer_card_rect(drawer, drag.from, entries.len(), face_h)
                });
                if let Some(entry) = entries.get(drag.from) {
                    let outcome = crate::product_stash::restore_window(&entry.class, &entry.title);
                    println!(
                        "GNOS_UX_STASH state=restore entry={} class={} title={:?} outcome={outcome:?}",
                        drag.from, entry.class, entry.title
                    );
                    if let Some(rect) = card_rect {
                        self.start_stash_restore_flight(entry, rect, None, cx);
                    }
                }
                self.global_stash.set_open(false);
                notify_stash_scenes(cx);
                self.refresh_product_runtime();
                cx.notify();
            }
            return true;
        }
        if self.deck_drag.is_some() {
            self.deck_drop((x, y), window, cx);
            return true;
        }
        if self.deck_sheet.pressing() {
            let row = self
                .deck_sheet_rows()
                .and_then(|(rows, _, clip)| row_at(&rows, clip, x, y));
            if let Some(index) = self.deck_sheet.release(row) {
                self.run_sheet_item(index, window, cx);
            }
            return true;
        }
        if let Some(pressed) = self.deck_module_press.take() {
            let released = self
                .deck_shape
                .as_ref()
                .and_then(|shape| shape.module_at(x, y));
            if released == Some(pressed) {
                self.deck_module_activate(pressed, window, cx);
            }
            return true;
        }
        let Some(press) = self.deck_press.take() else {
            return false;
        };
        let same = self
            .deck_shape
            .as_ref()
            .and_then(|shape| shape.card_at(x, y))
            .and_then(|i| self.deck_cards.get(i))
            .is_some_and(|card| card.key == press.key);
        if same {
            self.activate_deck_card(&press.key, window, cx);
        }
        true
    }

    /// Secondary press: a card's sheet opens at once, or closes.
    pub(super) fn deck_secondary(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        // DECK-FORM-01D: a turned Deck shows no sheet.
        if self.settings.is_open()
            || self.stack.is_visible()
            || self.bar_panel_open()
            || self.deck_drag.is_some()
            || self.deck_turn.is_some()
        {
            return false;
        }
        let Some(key) = self
            .deck_shape
            .as_ref()
            .and_then(|shape| shape.card_at(x, y))
            .and_then(|i| self.deck_cards.get(i))
            .map(|card| card.key.clone())
        else {
            return false;
        };
        if self.deck_sheet.toggle(&key) {
            self.open_deck_sheet("secondary", cx);
        } else {
            self.deck_wave.set_sheet(None);
            self.report_deck_sheet_closed("secondary");
            self.deck_sheet_moved(cx);
        }
        true
    }

    /// Escape: cancel a drag, else close the sheet. Returns whether it did.
    pub(super) fn deck_escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.stash_drag.take().is_some() {
            println!("GNOS_UX_STASH state=drag outcome=cancelled");
            cx.notify();
            return true;
        }
        if let Some(drag) = self.deck_drag.take() {
            println!(
                "GNOS_UX_DECK_DRAG state=drop key={} target=cancel reason=escape",
                drag.key
            );
            cx.notify();
            return true;
        }
        if self.close_deck_sheet("escape", cx) {
            return true;
        }
        false
    }

    /// Carry out a sheet row; the sheet closes.
    fn run_sheet_item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let _ = &window;
        let Some(item) = self.deck_sheet_items.get(index).cloned() else {
            return;
        };
        let Some(key) = self.deck_sheet.card().map(str::to_owned) else {
            return;
        };
        self.close_deck_sheet("item", cx);
        self.refresh_product_runtime();
        if let SheetItem::Module(module) = &item {
            println!(
                "GNOS_UX_DECK_SHEET_ACTION key={key} item={} action=module outcome=Ok",
                item.receipt()
            );
            self.deck_module_activate(*module, window, cx);
            cx.notify();
            return;
        }
        let Some(card) = self.deck_cards.iter().find(|c| c.key == key).cloned() else {
            return;
        };
        let receipt = item.receipt();
        match item {
            SheetItem::Window { index, .. } => {
                let Some(target) = card.windows.get(index).cloned() else {
                    println!(
                        "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} outcome=STALE detail=window_gone"
                    );
                    return;
                };
                #[cfg(feature = "r13-production-client")]
                {
                    let record = self
                        .product_controller
                        .focus_application(&mut self.product_runtime, target.clone());
                    println!(
                        "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} action=focus pid={} outcome={}",
                        target.process_id,
                        record.terminal.map_or("NONE", |t| t.as_str())
                    );
                }
                #[cfg(not(feature = "r13-production-client"))]
                println!(
                    "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} action=focus pid={} outcome=NO_CLIENT",
                    target.process_id
                );
            }
            SheetItem::Action { id, .. } => {
                let Some((entry, generation)) = card.entry else {
                    return;
                };
                let selected = self
                    .product_runtime
                    .installed_applications()
                    .into_iter()
                    .find(|c| {
                        c.reference.entry() == &entry && c.reference.generation() == &generation
                    });
                let Some(selected) = selected else {
                    println!(
                        "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} outcome=STALE detail=catalog_changed"
                    );
                    return;
                };
                let record = crate::product_launch::launch_application_action(
                    &mut self.product_runtime,
                    &selected,
                    &id,
                );
                // CURSOR-01B: the pointer says it is starting.
                self.note_launch(&record, cx);
                let launched = record.terminal.as_ref().is_some_and(|t| t.is_launched());
                println!(
                    "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} outcome={} detail={}",
                    record.terminal.as_ref().map_or("NONE", |t| t.code()),
                    record.detail
                );
                if launched {
                    self.stack.record_launch(&entry);
                }
            }
            SheetItem::Stash { index } => {
                let Some(target) = card.windows.get(index).cloned() else {
                    println!(
                        "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} outcome=STALE detail=window_gone"
                    );
                    return;
                };
                let title = if target.title.trim().is_empty() {
                    card.name.clone()
                } else {
                    target.title.clone()
                };
                let outcome = crate::product_stash::stash_window(&target.class, &title);
                println!(
                    "GNOS_UX_DECK_SHEET_ACTION key={key} item={receipt} action=stash class={} outcome={outcome:?}",
                    target.class
                );
                self.refresh_product_runtime();
            }
            SheetItem::Pin => {
                let shown = self.deck_cards.iter().filter(|c| c.pinned).count();
                self.drop_on_pins(&key, DropTarget::Insert(shown), "pin", cx);
            }
            SheetItem::Unpin => self.drop_on_pins(&key, DropTarget::Remove, "unpin", cx),
            SheetItem::Module(_) => {}
        }
        cx.notify();
    }

    /// The sheet's rows and dividers, placed relative to `origin` (the
    /// tab's clip). A hovered row takes the primary tint; the focused
    /// window carries a primary dot. Nothing fades. Painted inside the
    /// product Dock, which the R13 client builds.
    #[cfg(feature = "r13-production-client")]
    pub(super) fn deck_sheet_children(
        &self,
        rows: Vec<crate::deck::sheet::SheetRow>,
        lines: Vec<Rect>,
        origin: (f32, f32),
    ) -> Vec<gpui::AnyElement> {
        use crate::deck::sheet::{ITEM_INSET, ITEM_PX};
        use crate::reference_bar::{
            COLOR_ON_SURFACE, COLOR_ON_SURFACE_VARIANT, COLOR_OUTLINE_VARIANT, COLOR_PRIMARY,
        };
        let place = |r: Rect| {
            div()
                .absolute()
                .left(px(r.x - origin.0))
                .top(px(r.y - origin.1))
                .w(px(r.width))
                .h(px(r.height))
        };
        let mut out: Vec<gpui::AnyElement> = lines
            .into_iter()
            .map(|line| {
                place(line)
                    .bg(rgba(COLOR_OUTLINE_VARIANT))
                    .into_any_element()
            })
            .collect();
        for row in rows {
            let Some(item) = self.deck_sheet_items.get(row.item) else {
                continue;
            };
            let hovered = self.deck_sheet.hovered() == Some(row.item);
            let focused = matches!(item, SheetItem::Window { focused: true, .. });
            let mut element = place(row.rect)
                .rounded(px(crate::panel_rail::radius()))
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(ITEM_INSET))
                .overflow_hidden()
                .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                .text_size(px(ITEM_PX))
                .text_color(rgba(COLOR_ON_SURFACE))
                .whitespace_nowrap();
            if hovered {
                element = element.bg(crate::notification_view::with_alpha(COLOR_PRIMARY, 0x29));
            }
            if focused {
                element = element.child(
                    div()
                        .flex_none()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(rgba(COLOR_PRIMARY)),
                );
            }
            out.push(
                element
                    .child(crate::icons::icon(
                        item.icon(),
                        15.0,
                        COLOR_ON_SURFACE_VARIANT,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(item.text().to_owned()),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    /// The ghost a drag carries: the app's icon on a card, ringed in primary
    /// over a landing place, in error with a minus badge where it would be
    /// unpinned. V-006: it keeps the Deck's form and face and leans into its
    /// horizontal speed (`DeckDrag::tilt`).
    pub(super) fn deck_ghost_layer(&self) -> Option<gpui::Div> {
        use crate::reference_bar::{
            COLOR_ERROR, COLOR_ON_SURFACE, COLOR_PRIMARY, COLOR_SURFACE_CONTAINER,
        };
        use crate::surface_prefs::CardForm;
        let drag = self.deck_drag.as_ref()?;
        let ghost = drag.ghost();
        let prefs = crate::surface_prefs::current();
        let form = prefs.deck_look.card_form;
        let face = prefs.deck_look.card_face;
        let held = crate::deck::held_card(form, face, ghost.width, ghost.height);
        let face_bg = || {
            if held.dark {
                crate::theme::fixed(0x252b31ff)
            } else {
                crate::theme::fixed(0xf7f3edff)
            }
        };
        let face_border = || {
            if held.dark {
                crate::theme::fixed(0x454c54ff)
            } else {
                crate::theme::fixed(crate::theme::edge_warm())
            }
        };
        let face_ink = || {
            if held.dark {
                crate::theme::fixed(0xf7f3edff)
            } else {
                crate::theme::fixed(0x111418ff)
            }
        };
        let joker = crate::macros::joker_macro(&drag.key).and_then(crate::macros::get);
        let red = drag.suit == "♦" || drag.suit == "♥";
        let idx_ink = if !red {
            face_ink()
        } else if held.dark {
            crate::theme::fixed(0xffb4abff)
        } else {
            crate::theme::fixed(0xb3261eff)
        };
        let initial = drag
            .name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        let glyph_size = held.pip * 0.70;
        let make_glyph = || -> gpui::AnyElement {
            if let Some(def) = joker {
                return crate::icons::icon(
                    def.icon,
                    glyph_size,
                    if held.tile {
                        crate::macros::JOKER_COLOUR
                    } else {
                        0x111418ff
                    },
                )
                .into_any_element();
            }
            match &drag.icon {
                Some(path) => gpui::img(path.clone())
                    .w(px(glyph_size))
                    .h(px(glyph_size))
                    .rounded(px(4.0))
                    .into_any_element(),
                None => div()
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
                    .into_any_element(),
            }
        };
        let pip_colour = crate::theme::fixed(if joker.is_some() {
            (crate::macros::JOKER_COLOUR << 8) | 0xff
        } else {
            crate::deck::stack_view::pip_colour(&drag.key)
        });
        let target = drag.target();
        let (ring, ring_w) = match target {
            DropTarget::Insert(_) | DropTarget::Stash | DropTarget::Launch => {
                (rgba(COLOR_PRIMARY), 2.0)
            }
            DropTarget::Remove => (rgba(COLOR_ERROR), 2.0),
            DropTarget::Cancel => (face_border(), 1.0),
        };
        let angle = drag.tilt().to_radians();
        let rotated = angle.abs() > 0.001;
        let minus_badge = |left: f32, top: f32| {
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .size(px(18.0))
                .rounded_full()
                .bg(rgba(COLOR_ERROR))
                .flex()
                .items_center()
                .justify_center()
                .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                .text_size(px(14.0))
                .text_color(rgba(0xffffffff))
                .child("\u{2212}")
        };
        let card = if rotated {
            let cx = ghost.x + ghost.width / 2.0;
            let cy = ghost.y + ghost.height / 2.0;
            let (sin, cos) = angle.sin_cos();
            let pip_centre = (cx + held.pip_lift * sin, cy - held.pip_lift * cos);
            let spec = TiltedHeld {
                cx,
                cy,
                w: ghost.width,
                h: ghost.height,
                radius: held.radius,
                angle,
                fill: face_bg(),
                border: ring,
                border_w: ring_w,
                pip: (!held.tile).then_some((
                    pip_centre.0,
                    pip_centre.1,
                    held.pip,
                    held.pip,
                    pip_colour,
                )),
            };
            let layer = gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    spec.paint(
                        window,
                        (f32::from(bounds.origin.x), f32::from(bounds.origin.y)),
                    );
                },
            )
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .size_full();
            let mut card = div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .size_full()
                .child(layer)
                .child(
                    div()
                        .absolute()
                        .left(px(pip_centre.0 - glyph_size / 2.0))
                        .top(px(pip_centre.1 - glyph_size / 2.0))
                        .w(px(glyph_size))
                        .h(px(glyph_size))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(make_glyph()),
                );
            if held.corners {
                let corner_at = |lx: f32, ly: f32| {
                    let sx = cx + lx * cos - ly * sin;
                    let sy = cy + lx * sin + ly * cos;
                    div()
                        .absolute()
                        .left(px(sx - 8.0))
                        .top(px(sy - 11.0))
                        .w(px(16.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(
                            div()
                                .font_family(crate::product_fonts::PRODUCT_FONT_BOLD)
                                .text_size(px(10.0))
                                .line_height(px(10.0))
                                .text_color(idx_ink)
                                .child(initial.clone()),
                        )
                        .child(
                            div()
                                .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                                .text_size(px(9.0))
                                .line_height(px(9.0))
                                .text_color(idx_ink)
                                .child(drag.suit),
                        )
                };
                card = card.child(corner_at(
                    -ghost.width / 2.0 + 14.0,
                    -ghost.height / 2.0 + 15.0,
                ));
                if form != CardForm::Tarot {
                    card = card.child(corner_at(
                        ghost.width / 2.0 - 14.0,
                        ghost.height / 2.0 - 15.0,
                    ));
                }
            }
            if matches!(target, DropTarget::Remove) {
                let lx = ghost.width / 2.0 - 2.0;
                let ly = -ghost.height / 2.0 + 2.0;
                let sx = cx + lx * cos - ly * sin;
                let sy = cy + lx * sin + ly * cos;
                card = card.child(minus_badge(sx - 9.0, sy - 9.0));
            }
            card
        } else {
            let pip_el = div()
                .absolute()
                .left(px((ghost.width - held.pip) / 2.0))
                .top(px((ghost.height - held.pip) / 2.0 - held.pip_lift))
                .w(px(held.pip))
                .h(px(held.pip))
                .when(!held.tile, |d| {
                    d.rounded(px(held.pip * 0.30)).bg(pip_colour)
                })
                .flex()
                .items_center()
                .justify_center()
                .child(make_glyph());
            let mut card = div()
                .absolute()
                .left(px(ghost.x))
                .top(px(ghost.y))
                .w(px(ghost.width))
                .h(px(ghost.height))
                .rounded(px(held.radius))
                .bg(face_bg())
                .border_1()
                .border_color(face_border())
                .shadow(vec![
                    gpui::BoxShadow::new(px(0.0), px(8.0), rgba(0x00000073).into())
                        .blur_radius(px(20.0)),
                ])
                .flex()
                .items_center()
                .justify_center()
                .child(pip_el);
            if held.corners {
                let corner = |top_left: bool| {
                    div()
                        .absolute()
                        .when(top_left, |d| d.left(px(3.0)).top(px(3.0)))
                        .when(!top_left, |d| d.right(px(3.0)).bottom(px(3.0)))
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(
                            div()
                                .font_family(crate::product_fonts::PRODUCT_FONT_BOLD)
                                .text_size(px(10.0))
                                .line_height(px(10.0))
                                .text_color(idx_ink)
                                .child(initial.clone()),
                        )
                        .child(
                            div()
                                .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                                .text_size(px(9.0))
                                .line_height(px(9.0))
                                .text_color(idx_ink)
                                .child(drag.suit),
                        )
                };
                card = card.child(corner(true));
                if form != CardForm::Tarot {
                    card = card.child(corner(false));
                }
            }
            match target {
                DropTarget::Insert(_) | DropTarget::Stash => {
                    card = card.border_2().border_color(rgba(COLOR_PRIMARY))
                }
                DropTarget::Remove => {
                    card = card
                        .border_2()
                        .border_color(rgba(COLOR_ERROR))
                        .child(minus_badge(ghost.width - 12.0, -6.0));
                }
                DropTarget::Launch => card = card.border_2().border_color(rgba(COLOR_PRIMARY)),
                DropTarget::Cancel => {}
            }
            card
        };
        // DECK-04: while a pinned card is carried, the unpin target stands
        // beyond the Deck; it fills in error when the drop would land on it.
        let unpin = (drag.source == DragSource::Card { pinned: true })
            .then(|| self.deck_shape.as_ref().map(unpin_target))
            .flatten()
            .map(|r| {
                let over = drag.target() == DropTarget::Remove;
                let (fill, ink) = if over {
                    (COLOR_ERROR, 0xffffffff)
                } else {
                    (COLOR_SURFACE_CONTAINER, COLOR_ERROR)
                };
                div()
                    .absolute()
                    .left(px(r.x))
                    .top(px(r.y))
                    .size(px(r.width))
                    .rounded_full()
                    .bg(rgba(fill))
                    .border_2()
                    .border_color(rgba(COLOR_ERROR))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                    .text_size(px(26.0))
                    .text_color(rgba(ink))
                    .child("\u{2212}")
                    .child(
                        div()
                            .absolute()
                            .top(px(r.height + 6.0))
                            .left(px(-60.0))
                            .w(px(r.width + 120.0))
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .px(px(10.0))
                                    .py(px(3.0))
                                    .rounded_full()
                                    .bg(rgba(COLOR_SURFACE_CONTAINER))
                                    .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                                    .text_size(px(12.0))
                                    .text_color(rgba(COLOR_ON_SURFACE))
                                    .child(gnos_i18n::t("Unpin from the Deck")),
                            ),
                    )
            });
        // In scene coordinates, as the other layers.
        Some(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .size_full()
                .child(card)
                .children(unpin),
        )
    }

    /// DECK-01F (B10): whether a writable durable profile owns the pins.
    #[cfg(feature = "r12-production-client")]
    fn deck_pins_profiled(&self, cx: &mut Context<Self>) -> bool {
        self.review_native_rail
            && crate::product_profile::ProfileSession::shared(cx)
                .read(cx)
                .snapshot
                .is_some()
    }

    /// Send pins to the profile authority (the `pins` override, written
    /// over the profile's own overrides).
    #[cfg(feature = "r12-production-client")]
    fn write_deck_pins(&mut self, pins: &[String], cx: &mut Context<Self>) -> &'static str {
        let Ok(list) = in_gnu_os_settings_read_model::DeckPinList::from_ids(pins.iter().cloned())
        else {
            return "INVALID";
        };
        let session = crate::product_profile::ProfileSession::shared(cx);
        let Some(mut overrides) = session
            .read(cx)
            .snapshot
            .as_ref()
            .map(|s| s.preferences.clone())
        else {
            return "NO_PROFILE";
        };
        overrides.pins = Some(list);
        session.update(cx, |session, cx| session.select_preferences(overrides, cx));
        "SENT"
    }

    /// DECK-01F (B10): the profile's pins are the Deck's. The first time a
    /// profile without pins is seen, the pins of `deck.json` are offered to
    /// it (the valid, distinct ones, at most 32); `deck.json` itself is
    /// never rewritten or read again while a profile owns the pins.
    #[cfg(feature = "r12-production-client")]
    pub(super) fn sync_deck_pins(&mut self, cx: &mut Context<Self>) {
        const PENDING: Duration = Duration::from_secs(3);
        if !self.deck_pins_profiled(cx) {
            return;
        }
        let profile: Option<Vec<String>> = crate::product_profile::ProfileSession::shared(cx)
            .read(cx)
            .snapshot
            .as_ref()
            .and_then(|s| s.preferences.pins.as_ref())
            .map(|list| list.ids().iter().map(|id| id.as_str().to_owned()).collect());
        if let Some((pending, since)) = &self.deck_pins_pending {
            if profile.as_ref() == Some(pending) {
                self.deck_pins_pending = None;
            } else if since.elapsed() > PENDING {
                println!("GNOS_UX_DECK_PINS status=reverted reason=profile_unchanged");
                self.deck_pins_pending = None;
            } else {
                return;
            }
        }
        match profile {
            Some(ids) => {
                self.deck_pins_imported = true;
                // ADR-015: an explicit profile list (even empty) replaces the
                // default hand.
                self.deck_defaults_allowed = false;
                if ids != self.deck_pins.pinned {
                    println!(
                        "GNOS_UX_DECK_PINS status=profile count={} pins=[{}]",
                        ids.len(),
                        ids.join(";")
                    );
                    self.deck_pins.pinned = ids;
                }
            }
            None if !self.deck_pins_imported => {
                self.deck_pins_imported = true;
                let mut ids: Vec<String> = Vec::new();
                for id in &self.deck_pins.pinned {
                    let valid =
                        in_gnu_os_settings_read_model::DeckPinId::try_from(id.clone()).is_ok();
                    if valid
                        && !ids.contains(id)
                        && ids.len() < in_gnu_os_settings_read_model::DeckPinList::MAX
                    {
                        ids.push(id.clone());
                    }
                }
                let dropped = self.deck_pins.pinned.len() - ids.len();
                if ids.is_empty() {
                    return;
                }
                let outcome = self.write_deck_pins(&ids, cx);
                if outcome == "SENT" {
                    self.deck_pins_pending = Some((ids.clone(), Instant::now()));
                    self.deck_pins.pinned = ids.clone();
                    self.deck_defaults_allowed = false;
                }
                println!(
                    "GNOS_UX_DECK_PINS status=importing source=deck.json count={} dropped={dropped} outcome={outcome}",
                    ids.len()
                );
            }
            None => {}
        }
    }
}
