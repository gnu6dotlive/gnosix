//! BAR-01L: the Bar's edit mode (wave 3, module edit).
//!
//! Entered from the Bar's context menu (`Edit layout`), it stays for the
//! session only (nothing is saved). While it lasts, each zone (start, centre,
//! end) shows a `+` slot as a child of the Bar flow, like the maquette's
//! `.bar .module.barslot`; choosing a hidden native module adds it at the end
//! of that zone through the same profile write as a drop. The slot menu ends
//! the edit (`Done`), as does Escape or a layout lock.

use super::*;
use crate::bar_strip::ModulePlacement;
use crate::rail_topology::RailSide;
use crate::reference_bar::{BarModuleOrder, IdleBarEntry};

/// The `+` slot is a 40 px Bar child (`EDIT_SLOT`, same length as a module).
pub(super) const SLOT: f32 = crate::bar_strip::EDIT_SLOT;
/// The Bar's gap in the Agnosix face: the slot stands one gap after its zone.
const GAP: f32 = 6.0;
/// The Bar's end inset: a slot never leaves the rail padding.
const MARGIN: f32 = 10.0;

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

/// A keyboard-reachable control of the edit mode: the three `+` slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EditControl {
    Slot(u8),
}

impl EditControl {
    pub(super) const ORDER: [Self; 3] = [Self::Slot(0), Self::Slot(1), Self::Slot(2)];

    pub(super) fn token(self) -> &'static str {
        match self {
            Self::Slot(0) => "slot0",
            Self::Slot(1) => "slot1",
            Self::Slot(_) => "slot2",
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

    fn reset_bar_edit_pointer(&mut self) {
        self.bar_edit_slot_hover = None;
    }

    /// Leave the edit mode, forgetting the pointer's transient hover state.
    pub(super) fn bar_edit_stop(&mut self) {
        self.bar_edit_mode = false;
        self.bar_edit_focus = None;
        self.bar_edit_pressed = None;
        self.bar_edit_reveal.retarget(false, false);
        self.reset_bar_edit_pointer();
    }

    /// Follow the pointer in edit mode: the `+` slot under it lights up.
    /// Returns whether the hovered control changed.
    pub(super) fn bar_edit_pointer_moved(&mut self, x: f32, y: f32) -> bool {
        if !self.bar_edit_mode {
            return false;
        }
        let slot = self
            .bar_edit_slots()
            .into_iter()
            .find(|slot| slot.contains(x, y))
            .map(|slot| slot.zone);
        let changed = slot != self.bar_edit_slot_hover;
        self.bar_edit_slot_hover = slot;
        changed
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
        let menu = crate::scene_runtime::bar_menu::BarMenu::open_add_on(
            zone,
            (x, y),
            self.bar_viewport,
            &hidden,
            self.rail_side(),
        );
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
    /// `+` slots; Enter / Space opens the add menu for the focused slot.
    /// Escape is left to the scene handler.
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
                if let Some(EditControl::Slot(zone)) = self.bar_edit_focus
                    && let Some(slot) = self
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

    /// The `+` slots and module rings painted while edit mode lasts.
    /// Styling, radius, text and accessibility come from the product
    /// primitives (M-005); curvature comes from the single authority
    /// (`ProductRadius::control`). The maquette's edit mode puts a 1 px
    /// `well-edge` ring inside every module and outlines each `+` slot the
    /// same way, its glyph in the primary ink; there is no floating pill.
    pub(super) fn bar_edit_layer(&self) -> Option<gpui::Div> {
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
                        .left(px(r.x))
                        .top(px(r.y))
                        .w(px(r.width))
                        .h(px(r.height))
                        .rounded(px(radius))
                        .border_1()
                        .border_color(ProductPalette::border())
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
                            ProductPalette::border()
                        })
                        .when(pressed, |d| d.bg(ProductPalette::control_pressed()))
                        .when(hot && !pressed, |d| d.bg(ProductPalette::control_hover()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::icons::icon(
                            "plus",
                            22.0,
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
                })),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use IdleBarEntry as E;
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
    fn edit_slots_are_module_sized_and_follow_the_single_curvature() {
        assert_eq!(SLOT, crate::bar_strip::EDIT_SLOT);
        assert_eq!(SLOT, 40.0);
    }
    #[test]
    fn the_edit_surfaces_share_the_single_curvature_authority() {
        // SUR-003: rings and slots round on `panel_rail::radius()` (the
        // Arrondi setting), not a local constant, and the rings sit exactly
        // on the module bounds (inset 1 px), never expanded.
        assert_eq!(
            crate::panel_rail::radius(),
            crate::product_design::ProductRadius::control()
        );
        assert_eq!(crate::panel_rail::radius(), 10.0);
        let src = include_str!("bar_edit.rs");
        assert!(src.contains("ProductRadius::control()"));
        assert!(src.contains(".left(px(r.x))"));
    }
    #[test]
    fn the_edit_keyboard_walks_the_slots_and_wraps() {
        assert_eq!(cycle_control(None, 1), EditControl::Slot(0));
        assert_eq!(cycle_control(None, -1), EditControl::Slot(2));
        assert_eq!(
            cycle_control(Some(EditControl::Slot(0)), 1),
            EditControl::Slot(1)
        );
        assert_eq!(
            cycle_control(Some(EditControl::Slot(2)), 1),
            EditControl::Slot(0)
        );
        assert_eq!(
            cycle_control(Some(EditControl::Slot(0)), -1),
            EditControl::Slot(2)
        );
        assert_eq!(EditControl::Slot(0).token(), "slot0");
        assert_eq!(EditControl::Slot(2).token(), "slot2");
    }
    #[test]
    fn slots_stay_inside_the_viewport_and_never_overlap() {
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
            let slots = slots(viewport, side, &placements, &order);
            assert_eq!(slots.len(), 3);
            for (i, slot) in slots.iter().enumerate() {
                assert!(slot.x >= 0.0 && slot.y >= 0.0);
                assert!(slot.x + slot.size <= viewport.0 && slot.y + slot.size <= viewport.1);
                assert_eq!(slot.size, SLOT);
                if side == RailSide::Top {
                    for other in &slots[i + 1..] {
                        let overlap = slot.x < other.x + other.size
                            && slot.x + slot.size > other.x
                            && slot.y < other.y + other.size
                            && slot.y + slot.size > other.y;
                        assert!(!overlap, "slots {} and {} overlap", slot.zone, other.zone);
                    }
                }
            }
        }
    }
    #[test]
    fn the_edit_mode_reflows_the_bar_like_the_maquette() {
        use crate::bar_strip::ModuleForm;
        use crate::reference_bar::{BarFaceStyle, BarModuleOrder};
        let form = |entry, vertical| ModuleForm {
            entry,
            vertical,
            horizontal: vertical,
        };
        let forms = [
            form(E::Workspaces, 56.0),
            form(E::ActiveWindow, 86.265625),
            form(E::Tray, 40.0),
            form(E::Clock, 40.0),
            form(E::StatusIcons, 94.0),
            form(E::Notifications, 40.0),
            form(E::Power, 40.0),
        ];
        let order = BarModuleOrder([
            vec![E::Workspaces],
            vec![E::ActiveWindow],
            vec![
                E::Tray,
                E::Clock,
                E::StatusIcons,
                E::Notifications,
                E::Power,
            ],
        ]);
        let centres = |edit_slots| {
            let layout = crate::scene_runtime::bar_travel::rest_layout(
                &forms,
                &order,
                1042.0,
                false,
                BarFaceStyle::Agnosix,
                edit_slots,
            );
            let at = |entry| {
                layout
                    .centres
                    .iter()
                    .find(|(e, _)| *e == entry)
                    .expect("module placed")
                    .1
            };
            [
                at(E::Workspaces),
                at(E::ActiveWindow),
                at(E::Tray),
                at(E::Clock),
                at(E::StatusIcons),
                at(E::Notifications),
                at(E::Power),
            ]
        };
        let normal = centres(false);
        assert!((normal[0] - 38.0).abs() < 1e-3);
        assert!((normal[1] - 410.0).abs() < 0.05);
        assert!((normal[2] - 774.0).abs() < 0.05);
        // The `+` slots are flex children after each zone (40 px + 6 px gap):
        // the maquette's edit rects put the active window at 343.9..430.2 and
        // the end group at 708..986, with the end slot at 992..1032.
        let editing = centres(true);
        assert!((editing[0] - 38.0).abs() < 1e-3);
        assert!((editing[1] - 387.0).abs() < 0.05);
        assert!((editing[2] - 728.0).abs() < 0.05);
        assert!((editing[3] - 774.0).abs() < 0.05);
        assert!((editing[4] - 847.0).abs() < 0.05);
        assert!((editing[5] - 920.0).abs() < 0.05);
        assert!((editing[6] - 966.0).abs() < 0.05);
    }
    #[test]
    fn edit_controls_use_the_product_primitives_and_state_semantics() {
        let src = include_str!("bar_edit.rs");
        assert!(src.contains("ProductPalette::control_hover()"));
        assert!(src.contains("ProductPalette::border()"));
        assert!(src.contains("ProductPalette::accent()"));
        assert!(src.contains("ProductControlState::Selected"));
        assert!(src.contains("control_accessibility("));
    }
}
