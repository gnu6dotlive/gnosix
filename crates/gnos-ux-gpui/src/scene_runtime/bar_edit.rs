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

    /// A primary press on a `+` slot: open the hidden-module menu for that
    /// zone. Returns whether the press was a slot's.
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
        let Some(order) = self.bar_rest_order.as_ref() else {
            return false;
        };
        let hidden = hidden_modules(order);
        match crate::scene_runtime::bar_menu::BarMenu::open_add(
            zone,
            (x, y),
            self.bar_viewport,
            &hidden,
        ) {
            Some(menu) => {
                println!(
                    "GNOS_UX_BAR_EDIT action=slot zone={zone} hidden={}",
                    hidden.len()
                );
                self.bar_menu = Some(menu);
                cx.notify();
            }
            None => {
                println!("GNOS_UX_BAR_EDIT action=slot zone={zone} hidden=0");
            }
        }
        self.swallow_click = true;
        true
    }

    /// Escape leaves the edit mode; returns whether it was on.
    pub(super) fn bar_edit_escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.bar_edit_mode {
            self.bar_edit_mode = false;
            println!("GNOS_UX_BAR_EDIT state=stop reason=escape");
            cx.notify();
            return true;
        }
        false
    }

    /// The `+` slots painted over the Bar while edit mode lasts.
    pub(super) fn bar_edit_layer(&self) -> Option<gpui::Div> {
        if !self.bar_edit_mode || self.bar_travelling {
            return None;
        }
        use crate::notification_view::{line, with_alpha};
        use crate::reference_bar::COLOR_PRIMARY;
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
        let ring_color = with_alpha(COLOR_PRIMARY, 0xb0);
        Some(
            gpui::div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(viewport.0))
                .h(px(viewport.1))
                .children(rings.into_iter().map(move |r| {
                    gpui::div()
                        .absolute()
                        .left(px(r.x - 2.0))
                        .top(px(r.y - 2.0))
                        .w(px(r.width + 4.0))
                        .h(px(r.height + 4.0))
                        .rounded(px(crate::panel_rail::radius() + 2.0))
                        .border_1()
                        .border_color(ring_color)
                }))
                .children(slots.into_iter().map(|slot| {
                    gpui::div()
                        .absolute()
                        .left(px(slot.x))
                        .top(px(slot.y))
                        .w(px(slot.size))
                        .h(px(slot.size))
                        .rounded(px(crate::panel_rail::radius()))
                        .border_1()
                        .border_color(rgba(COLOR_PRIMARY))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(line("+", COLOR_PRIMARY, 18.0, 20.0))
                })),
        )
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
}
