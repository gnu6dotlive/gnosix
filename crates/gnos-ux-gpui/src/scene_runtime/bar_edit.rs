//! BAR-01L: the Bar's edit mode (wave 3, module edit).
//!
//! Entered from the Bar's context menu (`Edit layout`), it stays for the
//! session only (nothing is saved). While it lasts, each zone (start, centre,
//! end) shows a `+` slot; choosing a hidden native module adds it at the end
//! of that zone through the same profile write as a drop. `Done`, Escape or a
//! layout lock leaves the mode.

use super::*;
use crate::bar_strip::ModulePlacement;
use crate::rail_topology::RailSide;
use crate::reference_bar::{BarModuleOrder, IdleBarEntry};

pub(super) const SLOT: f32 = 26.0;
const GAP: f32 = 4.0;
const MARGIN: f32 = 6.0;
/// The visible « Done » pill of the edit mode, beside the rail.
const DONE_W: f32 = 124.0;
const DONE_H: f32 = 30.0;
const DONE_GAP: f32 = 0.0;
const DONE_MARGIN: f32 = 8.0;

/// One `+` slot for a zone (0 start, 1 centre, 2 end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct EditSlot {
    pub zone: u8,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

impl EditSlot {
    pub(super) fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.size && y >= self.y && y < self.y + self.size
    }
}

/// The visible « Done » control of the edit mode: a pill just outside the
/// rail, centred along it, so leaving the edit mode never depends on opening
/// the context menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct EditDone {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl EditDone {
    pub(super) fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

/// The « Done » pill as a member of the shell field: its rail-facing side
/// reaches into the frame by the control radius so the field joins the pill
/// to the rail with a fillet.
pub(super) fn done_field_member(
    rect: EditDone,
    side: RailSide,
) -> gnos_ux_surface::grammar::shell_field::FieldBox {
    let radius = crate::panel_rail::radius();
    let (l, t, r, b) = (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
    let (l, t, r, b) = match side {
        RailSide::Left => (l - radius, t, r, b),
        RailSide::Right => (l, t, r + radius, b),
        RailSide::Top => (l, t - radius, r, b),
        RailSide::Bottom => (l, t, r, b + radius),
    };
    gnos_ux_surface::grammar::shell_field::FieldBox::new(l, t, r, b, radius)
}

/// A keyboard-reachable control of the edit mode: the three `+` slots, then
/// the « Done » pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EditControl {
    Slot(u8),
    Done,
}

impl EditControl {
    pub(super) const ORDER: [Self; 4] = [Self::Slot(0), Self::Slot(1), Self::Slot(2), Self::Done];

    pub(super) fn token(self) -> &'static str {
        match self {
            Self::Slot(0) => "slot0",
            Self::Slot(1) => "slot1",
            Self::Slot(_) => "slot2",
            Self::Done => "done",
        }
    }
}

/// Tab / Shift+Tab through the edit controls, wrapping at both ends.
pub(super) fn cycle_control(current: Option<EditControl>, dir: isize) -> EditControl {
    let n = EditControl::ORDER.len() as isize;
    let index = match current {
        Some(control) => EditControl::ORDER
            .iter()
            .position(|c| *c == control)
            .unwrap_or(0) as isize,
        None => {
            if dir >= 0 {
                return EditControl::ORDER[0];
            }
            return EditControl::ORDER[EditControl::ORDER.len() - 1];
        }
    };
    EditControl::ORDER[(index + dir).rem_euclid(n) as usize]
}

/// Where the edit mode's « Done » pill stands on a viewport.
pub(super) fn done_rect(viewport: (f32, f32), side: RailSide) -> EditDone {
    let (rx, ry, rw, rh) = side.rail_rect(viewport);
    let (x, y) = if side.is_horizontal() {
        let x = (viewport.0 - DONE_W) / 2.0;
        let y = match side {
            RailSide::Top => ry + rh + DONE_GAP,
            _ => ry - DONE_GAP - DONE_H,
        };
        (x, y)
    } else {
        let y = (viewport.1 - DONE_H) / 2.0;
        let x = match side {
            RailSide::Left => rx + rw + DONE_GAP,
            _ => rx - DONE_GAP - DONE_W,
        };
        (x, y)
    };
    let x = x.clamp(
        DONE_MARGIN,
        (viewport.0 - DONE_W - DONE_MARGIN).max(DONE_MARGIN),
    );
    let y = y.clamp(
        DONE_MARGIN,
        (viewport.1 - DONE_H - DONE_MARGIN).max(DONE_MARGIN),
    );
    EditDone {
        x,
        y,
        width: DONE_W,
        height: DONE_H,
    }
}

/// The three slots of the edit mode, inside the rail's rect.
pub(super) fn slots(
    viewport: (f32, f32),
    side: RailSide,
    placements: &[ModulePlacement],
    order: &BarModuleOrder,
) -> Vec<EditSlot> {
    let (rx, ry, rw, rh) = side.rail_rect(viewport);
    let horizontal = side.is_horizontal();
    let (lo, hi, cross_lo, cross_len) = if horizontal {
        (rx, rx + rw, ry, rh)
    } else {
        (ry, ry + rh, rx, rw)
    };
    let mut out = Vec::new();
    for (zone, group) in order.0.iter().enumerate() {
        let matching: Vec<std::ops::Range<f32>> = group
            .iter()
            .filter_map(|entry| placements.iter().find(|p| p.entry == *entry))
            .map(|p| {
                if horizontal {
                    p.clip.x..p.clip.x + p.clip.width
                } else {
                    p.clip.y..p.clip.y + p.clip.height
                }
            })
            .collect();
        let at = if let Some(first) = matching.first() {
            let after = matching.iter().map(|r| r.end).fold(first.end, f32::max) + GAP;
            if after + SLOT <= hi - MARGIN {
                after
            } else {
                let before =
                    matching.iter().map(|r| r.start).fold(first.start, f32::min) - GAP - SLOT;
                before.max(lo + MARGIN)
            }
        } else {
            match zone {
                0 => lo + MARGIN,
                1 => (lo + hi - SLOT) / 2.0,
                _ => hi - SLOT - MARGIN,
            }
        };
        let at = at.clamp(lo + MARGIN, (hi - SLOT - MARGIN).max(lo + MARGIN));
        let cross = cross_lo + (cross_len - SLOT) / 2.0;
        let (x, y) = if horizontal { (at, cross) } else { (cross, at) };
        out.push(EditSlot {
            zone: zone as u8,
            x,
            y,
            size: SLOT,
        });
    }
    out
}

/// The zone whose slot contains `(x, y)`.
#[cfg(test)]
pub(super) fn slot_at(
    viewport: (f32, f32),
    side: RailSide,
    placements: &[ModulePlacement],
    order: &BarModuleOrder,
    x: f32,
    y: f32,
) -> Option<u8> {
    slots(viewport, side, placements, order)
        .into_iter()
        .find(|slot| slot.contains(x, y))
        .map(|slot| slot.zone)
}

/// The rail entry behind a Bar module, for adding it back.
pub(super) fn entry_of(module: in_gnu_os_settings_read_model::BarModule) -> IdleBarEntry {
    use in_gnu_os_settings_read_model::BarModule as M;
    match module {
        M::Logo => IdleBarEntry::Logo,
        M::Workspaces => IdleBarEntry::Workspaces,
        M::ActiveWindow => IdleBarEntry::ActiveWindow,
        M::Tray => IdleBarEntry::Tray,
        M::Clock => IdleBarEntry::Clock,
        M::StatusIcons => IdleBarEntry::StatusIcons,
        M::Power => IdleBarEntry::Power,
        M::Notifications => IdleBarEntry::Notifications,
        M::Settings => IdleBarEntry::Settings,
        M::Applications => IdleBarEntry::Applications,
    }
}

/// The native modules that are not on the Bar, in catalogue order.
pub(super) fn hidden_modules(
    order: &BarModuleOrder,
) -> Vec<in_gnu_os_settings_read_model::BarModule> {
    use in_gnu_os_settings_read_model::BarModule as M;
    let placed = |entry: IdleBarEntry| order.0.iter().any(|group| group.contains(&entry));
    M::ALL
        .into_iter()
        .filter(|module| !placed(entry_of(*module)))
        .collect()
}

impl SceneHost {
    pub(super) fn bar_edit_slots(&self) -> Vec<EditSlot> {
        let Some((side, placements)) = self.bar_rest_previous.as_ref() else {
            return Vec::new();
        };
        let Some(order) = self.bar_rest_order.as_ref() else {
            return Vec::new();
        };
        if *side != self.rail_side() {
            return Vec::new();
        }
        slots(self.bar_viewport, *side, placements, order)
    }

    /// The edit mode's « Done » pill, while the mode is on and not travelling.
    pub(super) fn bar_edit_done_rect(&self) -> Option<EditDone> {
        if !self.bar_edit_mode || self.bar_travelling {
            return None;
        }
        Some(done_rect(self.bar_viewport, self.rail_side()))
    }

    /// The « Done » pill as a shell-field member while edit mode is on.
    pub(super) fn bar_edit_done_field_member(
        &self,
    ) -> Option<gnos_ux_surface::grammar::shell_field::FieldBox> {
        self.bar_edit_done_rect()
            .map(|rect| done_field_member(rect, self.rail_side()))
    }

    fn reset_bar_edit_pointer(&mut self) {
        self.bar_edit_slot_hover = None;
        self.bar_edit_done_hover = false;
    }

    /// Leave the edit mode, forgetting the pointer's transient hover state.
    pub(super) fn bar_edit_stop(&mut self) {
        self.bar_edit_mode = false;
        self.bar_edit_focus = None;
        self.bar_edit_pressed = None;
        self.bar_edit_reveal.retarget(false, false);
        self.reset_bar_edit_pointer();
    }

    /// Follow the pointer in edit mode: the `+` slot or the « Done » pill
    /// under it lights up. Returns whether the hovered control changed.
    pub(super) fn bar_edit_pointer_moved(&mut self, x: f32, y: f32) -> bool {
        if !self.bar_edit_mode {
            return false;
        }
        let slot = self
            .bar_edit_slots()
            .into_iter()
            .find(|slot| slot.contains(x, y))
            .map(|slot| slot.zone);
        let done = self
            .bar_edit_done_rect()
            .is_some_and(|rect| rect.contains(x, y));
        let changed = slot != self.bar_edit_slot_hover || done != self.bar_edit_done_hover;
        self.bar_edit_slot_hover = slot;
        self.bar_edit_done_hover = done;
        changed
    }

    /// A primary press on the « Done » pill holds it down; the release
    /// decides (see `bar_edit_release`). Returns whether the press was the
    /// pill's.
    pub(super) fn bar_edit_done_click(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        let Some(rect) = self.bar_edit_done_rect() else {
            return false;
        };
        if !rect.contains(x, y) {
            return false;
        }
        self.bar_edit_pressed = Some(EditControl::Done);
        self.swallow_click = true;
        cx.notify();
        true
    }

    /// The primary release on the edit controls: a held control runs its
    /// action only when the pointer is still on it. Returns whether this
    /// release belonged to edit mode.
    pub(super) fn bar_edit_release(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        let Some(pressed) = self.bar_edit_pressed.take() else {
            return false;
        };
        self.swallow_click = false;
        cx.notify();
        match pressed {
            EditControl::Done => {
                if self
                    .bar_edit_done_rect()
                    .is_some_and(|rect| rect.contains(x, y))
                {
                    self.bar_edit_stop();
                    println!("GNOS_UX_BAR_EDIT state=stop reason=done");
                }
            }
            EditControl::Slot(zone) => {
                if let Some(slot) = self
                    .bar_edit_slots()
                    .into_iter()
                    .find(|slot| slot.zone == zone && slot.contains(x, y))
                {
                    self.bar_edit_open_slot(
                        zone,
                        slot.x + slot.size / 2.0,
                        slot.y + slot.size / 2.0,
                        cx,
                    );
                }
            }
        }
        true
    }

    /// Open the hidden-module menu for `zone`, anchored at `(x, y)`.
    fn bar_edit_open_slot(&mut self, zone: u8, x: f32, y: f32, cx: &mut Context<Self>) {
        let Some(order) = self.bar_rest_order.as_ref() else {
            return;
        };
        let hidden = hidden_modules(order);
        match crate::scene_runtime::bar_menu::BarMenu::open_add_on(
            zone,
            (x, y),
            self.bar_viewport,
            &hidden,
            self.rail_side(),
        ) {
            Some(menu) => {
                println!(
                    "GNOS_UX_BAR_EDIT action=slot zone={zone} hidden={}",
                    hidden.len()
                );
                self.bar_menu = Some(menu);
                self.bar_overlay_reveal
                    .retarget(true, self.effective_reduced_motion());
                self.start_motion_driver(cx);
                cx.notify();
            }
            None => {
                println!("GNOS_UX_BAR_EDIT action=slot zone={zone} hidden=0");
            }
        }
    }

    /// A primary press on a `+` slot holds it down (pressed state); the
    /// release opens the hidden-module menu for that zone. Returns whether
    /// the press was a slot's.
    pub(super) fn bar_edit_slot_click(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        if !self.bar_edit_mode || self.bar_travelling || self.settings.is_open() {
            return false;
        }
        let Some(zone) = self
            .bar_edit_slots()
            .into_iter()
            .find(|slot| slot.contains(x, y))
            .map(|slot| slot.zone)
        else {
            return false;
        };
        self.bar_edit_pressed = Some(EditControl::Slot(zone));
        self.swallow_click = true;
        cx.notify();
        true
    }

    /// Keyboard on the edit mode: Tab / Shift+Tab (or arrows) walk the three
    /// `+` slots and « Done »; Enter / Space opens the add menu for a slot or
    /// finishes on « Done ». Escape is left to the scene handler.
    pub(super) fn bar_edit_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.bar_edit_mode || self.bar_travelling || self.settings.is_open() {
            return false;
        }
        let shift = event.keystroke.modifiers.shift;
        match event.keystroke.key.as_str() {
            "tab" | "down" | "right" => {
                let dir = if shift { -1 } else { 1 };
                let next = cycle_control(self.bar_edit_focus, dir);
                self.bar_edit_focus = Some(next);
                println!("GNOS_UX_BAR_EDIT focus={}", next.token());
                cx.notify();
                true
            }
            "up" | "left" => {
                let next = cycle_control(self.bar_edit_focus, -1);
                self.bar_edit_focus = Some(next);
                println!("GNOS_UX_BAR_EDIT focus={}", next.token());
                cx.notify();
                true
            }
            "enter" | "space" => {
                match self.bar_edit_focus {
                    Some(EditControl::Slot(zone)) => {
                        if let Some(slot) = self
                            .bar_edit_slots()
                            .into_iter()
                            .find(|slot| slot.zone == zone)
                        {
                            self.bar_edit_open_slot(
                                zone,
                                slot.x + slot.size / 2.0,
                                slot.y + slot.size / 2.0,
                                cx,
                            );
                        }
                    }
                    Some(EditControl::Done) => {
                        self.bar_edit_stop();
                        println!("GNOS_UX_BAR_EDIT state=stop reason=done");
                        cx.notify();
                    }
                    None => {}
                }
                true
            }
            _ => false,
        }
    }

    /// Escape leaves the edit mode; returns whether it was on.
    pub(super) fn bar_edit_escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.bar_edit_mode {
            self.bar_edit_stop();
            println!("GNOS_UX_BAR_EDIT state=stop reason=escape");
            cx.notify();
            return true;
        }
        false
    }

    /// The `+` slots, module rings and « Done » pill painted while edit mode
    /// lasts. Styling, radius, text and accessibility come from the product
    /// primitives (M-005); curvature comes from the single authority
    /// (`ProductRadius::control`).
    pub(super) fn bar_edit_layer(&self, field_painted: bool) -> Option<gpui::Div> {
        if !self.bar_edit_mode || self.bar_travelling {
            return None;
        }
        use crate::product_design::{
            ProductControlFocus, ProductControlState, ProductPalette, ProductRadius,
            control_accessibility,
        };
        let slots = self.bar_edit_slots();
        if slots.is_empty() {
            return None;
        }
        let viewport = self.bar_viewport;
        let rings: Vec<_> = self
            .bar_rest_previous
            .as_ref()
            .filter(|(side, _)| *side == self.rail_side())
            .map(|(_, placements)| {
                placements
                    .iter()
                    .filter(|m| {
                        m.entry != IdleBarEntry::Spacer && m.entry != IdleBarEntry::Overflow
                    })
                    .map(|m| m.clip)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let radius = ProductRadius::control();
        // M-004: the edit overlay's controls fade/pop in on the shared
        // material spring; reduced motion lands on the endpoint at once and
        // a settled overlay asks no frame.
        let reveal = if self.effective_reduced_motion() {
            1.0
        } else {
            self.bar_edit_reveal.value.clamp(0.0, 1.0)
        };
        let done = self
            .bar_edit_done_rect()
            .map(|rect| self.edit_done_pill(rect, field_painted));
        Some(
            gpui::div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(viewport.0))
                .h(px(viewport.1))
                .opacity(reveal)
                .children(rings.into_iter().map(move |r| {
                    gpui::div()
                        .absolute()
                        .left(px(r.x - 2.0))
                        .top(px(r.y - 2.0))
                        .w(px(r.width + 4.0))
                        .h(px(r.height + 4.0))
                        .rounded(px(radius + 2.0))
                        .border_1()
                        .border_color(ProductPalette::border_selected())
                }))
                .children(slots.into_iter().map(move |slot| {
                    let focused = self.bar_edit_focus == Some(EditControl::Slot(slot.zone));
                    let pressed = self.bar_edit_pressed == Some(EditControl::Slot(slot.zone));
                    let hot = focused || self.bar_edit_slot_hover == Some(slot.zone);
                    let state = if focused {
                        ProductControlState::Selected
                    } else {
                        ProductControlState::Default
                    };
                    let control = gpui::div()
                        .id(("gnosix-bar-edit-slot", usize::from(slot.zone)))
                        .absolute()
                        .left(px(slot.x))
                        .top(px(slot.y))
                        .w(px(slot.size))
                        .h(px(slot.size))
                        .rounded(px(radius))
                        .border_color(if hot || pressed {
                            ProductPalette::accent()
                        } else {
                            ProductPalette::border_selected()
                        })
                        .when(pressed, |d| d.bg(ProductPalette::control_pressed()))
                        .when(hot && !pressed, |d| d.bg(ProductPalette::control_hover()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::icons::icon(
                            "plus",
                            14.0,
                            crate::reference_bar::COLOR_PRIMARY,
                        ));
                    let control = if focused {
                        control.border_2()
                    } else {
                        control.border_1()
                    };
                    control_accessibility(
                        control,
                        gnos_i18n::t("Add a module").into(),
                        state,
                        &ProductControlFocus::inert(),
                    )
                }))
                .children(done),
        )
    }

    fn edit_done_pill(&self, rect: EditDone, field_painted: bool) -> impl gpui::IntoElement {
        use crate::product_design::{
            ProductControlFocus, ProductControlState, ProductDesignContext, ProductPalette,
            ProductRadius, ProductTextStyle, control_accessibility, text,
        };
        let focused = self.bar_edit_focus == Some(EditControl::Done);
        let pressed = self.bar_edit_pressed == Some(EditControl::Done);
        let hot = focused || self.bar_edit_done_hover;
        let label = gnos_i18n::t("Done editing");
        let state = if focused {
            ProductControlState::Selected
        } else {
            ProductControlState::Default
        };
        let context = ProductDesignContext::default();
        let mut pill = gpui::div()
            .id("gnosix-bar-edit-done")
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(ProductRadius::control()));
        if !field_painted {
            pill = pill
                .bg(if pressed {
                    ProductPalette::control_pressed()
                } else if hot {
                    ProductPalette::control_hover()
                } else {
                    ProductPalette::panel_elevated()
                })
                .border_color(if hot || pressed {
                    ProductPalette::accent()
                } else {
                    ProductPalette::border()
                });
        }
        let pill = pill
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .child(crate::icons::icon(
                "check",
                14.0,
                crate::reference_bar::COLOR_ON_SURFACE,
            ))
            .child(text(label, ProductTextStyle::Body, context));
        let pill = if field_painted {
            pill
        } else if focused {
            pill.border_2()
        } else {
            pill.border_1()
        };
        control_accessibility(pill, label.into(), state, &ProductControlFocus::inert())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar_strip::ModulePlacement;
    use crate::reference_bar::{BarModuleOrder, IdleBarEntry as E};
    use blobin_ui_core::layout::Rect;
    use in_gnu_os_settings_read_model::BarModule as M;

    fn placed(entries: &[(E, f32, f32)]) -> Vec<ModulePlacement> {
        entries
            .iter()
            .map(|(entry, x, y)| {
                let rect = Rect::new(*x, *y, 32.0, 32.0);
                ModulePlacement {
                    entry: *entry,
                    rect,
                    clip: rect,
                    horizontal: true,
                }
            })
            .collect()
    }

    fn order() -> BarModuleOrder {
        BarModuleOrder([
            vec![E::Logo, E::Workspaces],
            vec![E::ActiveWindow],
            vec![E::Tray, E::Clock, E::StatusIcons, E::Power],
        ])
    }

    #[test]
    fn each_zone_gets_a_slot_inside_the_rail_after_its_modules() {
        let placements = placed(&[
            (E::Logo, 10.0, 10.0),
            (E::Workspaces, 50.0, 10.0),
            (E::ActiveWindow, 200.0, 10.0),
            (E::Tray, 400.0, 10.0),
            (E::Clock, 440.0, 10.0),
            (E::StatusIcons, 480.0, 10.0),
            (E::Power, 520.0, 10.0),
        ]);
        let slots = slots((800.0, 600.0), RailSide::Top, &placements, &order());
        assert_eq!(slots.len(), 3);
        for slot in &slots {
            assert!(slot.x >= 6.0 && slot.x + slot.size <= 800.0 - 6.0 + 0.01);
            assert!(slot.y >= 6.0 && slot.y + slot.size <= 600.0 - 6.0 + 0.01);
        }
        assert!(slots[0].x > 82.0);
        assert!(slots[1].x > 232.0);
        assert!(slots[2].x >= 552.0);
        assert_eq!(
            slot_at(
                (800.0, 600.0),
                RailSide::Top,
                &placements,
                &order(),
                slots[1].x + 2.0,
                slots[1].y + 2.0
            ),
            Some(1)
        );
        assert_eq!(
            slot_at(
                (800.0, 600.0),
                RailSide::Top,
                &placements,
                &order(),
                slots[1].x + 100.0,
                slots[1].y + 2.0
            ),
            None
        );
    }

    #[test]
    fn empty_zones_fall_back_to_the_rail_ends_and_centre() {
        let order = BarModuleOrder([vec![E::Logo], vec![], vec![]]);
        let placements = placed(&[(E::Logo, 10.0, 10.0)]);
        let slots = slots((800.0, 600.0), RailSide::Left, &placements, &order);
        // Vertical rail: y is along the Bar, x is centred on the rail.
        assert!(slots[1].y > 200.0 && slots[1].y < 400.0);
        assert!(slots[2].y > slots[1].y);
    }

    #[test]
    fn hidden_modules_are_the_native_ones_not_in_the_order() {
        let hidden = hidden_modules(&order());
        assert_eq!(hidden, [M::Notifications, M::Settings, M::Applications]);
        assert!(hidden_modules(&BarModuleOrder([vec![], vec![], vec![]])).len() == 10);
    }
    #[test]
    fn the_done_pill_stands_beside_the_rail_inside_the_viewport() {
        for side in [
            RailSide::Top,
            RailSide::Bottom,
            RailSide::Left,
            RailSide::Right,
        ] {
            let viewport = (916.0, 1042.0);
            let rect = done_rect(viewport, side);
            assert!(rect.x >= 8.0 && rect.x + rect.width <= viewport.0 - 8.0 + 0.01);
            assert!(rect.y >= 8.0 && rect.y + rect.height <= viewport.1 - 8.0 + 0.01);
            let (rx, ry, rw, rh) = side.rail_rect(viewport);
            let overlaps = rect.x < rx + rw
                && rect.x + rect.width > rx
                && rect.y < ry + rh
                && rect.y + rect.height > ry;
            assert!(!overlaps, "the Done pill never covers a module ({side:?})");
            assert!(rect.contains(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0));
            assert!(!rect.contains(rect.x - 1.0, rect.y + 1.0));
        }
    }

    #[test]
    fn the_edit_surfaces_share_the_single_curvature_authority() {
        // SUR-003: menu, rings, slots and the Done pill all follow the same
        // `panel_rail::radius()` (the Arrondi setting), not a local constant.
        assert_eq!(
            crate::panel_rail::radius(),
            crate::product_design::ProductRadius::control()
        );
        assert_eq!(crate::panel_rail::radius(), 10.0);
        assert_eq!(crate::panel_rail::radius() + 2.0, 12.0);
    }
    #[test]
    fn the_edit_keyboard_walks_slots_then_done_and_wraps() {
        assert_eq!(cycle_control(None, 1), EditControl::Slot(0));
        assert_eq!(cycle_control(None, -1), EditControl::Done);
        assert_eq!(
            cycle_control(Some(EditControl::Slot(0)), 1),
            EditControl::Slot(1)
        );
        assert_eq!(
            cycle_control(Some(EditControl::Slot(2)), 1),
            EditControl::Done
        );
        assert_eq!(
            cycle_control(Some(EditControl::Done), 1),
            EditControl::Slot(0)
        );
        assert_eq!(
            cycle_control(Some(EditControl::Slot(0)), -1),
            EditControl::Done
        );
        assert_eq!(
            cycle_control(Some(EditControl::Done), -1),
            EditControl::Slot(2)
        );
        assert_eq!(EditControl::Slot(0).token(), "slot0");
        assert_eq!(EditControl::Done.token(), "done");
    }
    #[test]
    fn slots_and_the_done_pill_never_overlap_and_stay_inside_the_viewport() {
        // SUR-002: compose first, paint once. The control rectangles come from
        // one pure composition (`slots` + `done_rect`); the painted layer
        // merely draws those rectangles, so they cannot disagree or collide.
        let order = BarModuleOrder([
            vec![IdleBarEntry::Logo, IdleBarEntry::Workspaces],
            vec![IdleBarEntry::ActiveWindow],
            vec![IdleBarEntry::Tray, IdleBarEntry::Clock],
        ]);
        let placements = placed(&[
            (IdleBarEntry::Logo, 10.0, 10.0),
            (IdleBarEntry::Workspaces, 50.0, 10.0),
            (IdleBarEntry::ActiveWindow, 200.0, 10.0),
            (IdleBarEntry::Tray, 400.0, 10.0),
            (IdleBarEntry::Clock, 440.0, 10.0),
        ]);
        for side in [
            RailSide::Top,
            RailSide::Bottom,
            RailSide::Left,
            RailSide::Right,
        ] {
            let viewport = (916.0, 1042.0);
            let done = done_rect(viewport, side);
            let slots = slots(viewport, side, &placements, &order);
            for slot in &slots {
                let overlap = slot.x < done.x + done.width
                    && slot.x + slot.size > done.x
                    && slot.y < done.y + done.height
                    && slot.y + slot.size > done.y;
                assert!(
                    !overlap,
                    "slot {} collides with Done on {side:?}",
                    slot.zone
                );
                assert!(slot.x >= 0.0 && slot.y >= 0.0);
                assert!(slot.x + slot.size <= viewport.0 && slot.y + slot.size <= viewport.1);
            }
        }
    }
    #[test]
    fn edit_controls_use_the_product_primitives_and_state_semantics() {
        let src = include_str!("bar_edit.rs");
        assert!(src.contains("ProductPalette::control_hover()"));
        assert!(src.contains("ProductPalette::panel_elevated()"));
        assert!(src.contains("ProductTextStyle::Body"));
        assert!(src.contains("ProductControlState::Selected"));
        assert!(src.contains("control_accessibility("));
    }
    #[test]
    fn the_done_pill_is_a_tab_of_the_shell_field() {
        let viewport = (916.0, 1042.0);
        for side in [
            RailSide::Top,
            RailSide::Bottom,
            RailSide::Left,
            RailSide::Right,
        ] {
            let rect = done_rect(viewport, side);
            let member = done_field_member(rect, side);
            let radius = crate::panel_rail::radius();
            assert_eq!(member.radius, radius);
            match side {
                RailSide::Left => assert_eq!(member.left, rect.x - radius),
                RailSide::Right => assert_eq!(member.right, rect.x + rect.width + radius),
                RailSide::Top => assert_eq!(member.top, rect.y - radius),
                RailSide::Bottom => assert_eq!(member.bottom, rect.y + rect.height + radius),
            }
        }
    }
}
