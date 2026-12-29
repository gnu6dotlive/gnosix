//! BAR-01K: the Bar's context menu (wave 3, module edit).
//!
//! A secondary click on a Bar module opens its menu; a secondary click on
//! the bare Bar opens the Bar's own. The menu is a pure list of actions
//! (earlier, later, hide, lock the layout, Bar settings), anchored to the
//! press and kept inside the viewport. It changes only what the palette
//! already owns: the module order through the profile authority (as a drag
//! does), the layout lock through `SurfacePrefs`, and the Settings page.

use super::*;
use crate::reference_bar::{BarModuleOrder, IdleBarEntry};
use in_gnu_os_settings_read_model::BarModule;

pub(super) const WIDTH: f32 = 216.0;
const ROW: f32 = 30.0;
const HEADER: f32 = 26.0;
const PAD: f32 = 6.0;
const MARGIN: f32 = 8.0;

/// A rectangle in scene coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MenuRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl MenuRect {
    pub(super) fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

/// What choosing a row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BarMenuAction {
    Earlier,
    Later,
    Hide,
    ToggleEdit,
    ToggleLock,
    OpenSettings,
    /// Add this hidden module to the zone (0 start, 1 centre, 2 end).
    Add {
        module: BarModule,
        zone: u8,
    },
}

/// One clickable row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BarMenuItem {
    pub action: BarMenuAction,
    pub label: String,
}

/// The open menu.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BarMenu {
    pub entry: Option<IdleBarEntry>,
    pub locked: bool,
    pub title: String,
    pub items: Vec<BarMenuItem>,
    pub rect: MenuRect,
    /// Row under the pointer (mouse mode).
    pub hovered: Option<usize>,
    /// Row selected from the keyboard (arrow mode).
    pub selected: usize,
    /// The keyboard has driven the selection since the menu opened.
    pub keyboard: bool,
}

/// The Bar module behind a rail entry, if any.
pub(super) fn entry_module(entry: IdleBarEntry) -> Option<BarModule> {
    match entry {
        IdleBarEntry::Logo => Some(BarModule::Logo),
        IdleBarEntry::Workspaces => Some(BarModule::Workspaces),
        IdleBarEntry::ActiveWindow => Some(BarModule::ActiveWindow),
        IdleBarEntry::Tray => Some(BarModule::Tray),
        IdleBarEntry::Clock => Some(BarModule::Clock),
        IdleBarEntry::StatusIcons => Some(BarModule::StatusIcons),
        IdleBarEntry::Power => Some(BarModule::Power),
        IdleBarEntry::Notifications => Some(BarModule::Notifications),
        IdleBarEntry::Settings => Some(BarModule::Settings),
        IdleBarEntry::Applications => Some(BarModule::Applications),
        IdleBarEntry::Spacer | IdleBarEntry::Overflow => None,
    }
}

fn in_order(order: &BarModuleOrder, entry: IdleBarEntry) -> bool {
    order.0.iter().any(|group| group.contains(&entry))
}

/// The Wayland input region the Bar's overlays need: an open menu takes the
/// whole viewport (so a press outside closes it), while edit mode takes its
/// `+` slots. Without this the surface's hit region stops at the modules and
/// the compositor sends presses on the drawn panel to what lies below.
pub(super) fn overlay_input_regions(
    viewport: (f32, f32),
    menu: Option<&BarMenu>,
    edit_slots: &[super::bar_edit::EditSlot],
) -> Vec<MenuRect> {
    if menu.is_some() {
        return vec![MenuRect {
            x: 0.0,
            y: 0.0,
            width: viewport.0,
            height: viewport.1,
        }];
    }
    edit_slots
        .iter()
        .map(|slot| MenuRect {
            x: slot.x,
            y: slot.y,
            width: slot.size,
            height: slot.size,
        })
        .collect()
}

fn anchor(at: (f32, f32), viewport: (f32, f32), rows: usize) -> MenuRect {
    let height = PAD * 2.0 + HEADER + ROW * rows as f32;
    let x = if at.0 + WIDTH + MARGIN > viewport.0 {
        (at.0 - WIDTH).max(MARGIN)
    } else {
        at.0.max(MARGIN)
    };
    let y = if at.1 + height + MARGIN > viewport.1 {
        (at.1 - height).max(MARGIN)
    } else {
        at.1.min((viewport.1 - height - MARGIN).max(MARGIN))
    };
    MenuRect {
        x,
        y,
        width: WIDTH,
        height,
    }
}

impl BarMenu {
    /// Build the menu for a press at `at` in a viewport, for a Bar module
    /// (`Some(entry)`) or the bare Bar (`None`).
    pub(super) fn open(
        entry: Option<IdleBarEntry>,
        at: (f32, f32),
        viewport: (f32, f32),
        order: Option<&BarModuleOrder>,
        locked: bool,
        editing: bool,
    ) -> Self {
        let mut items = Vec::new();
        if editing {
            items.push(BarMenuItem {
                action: BarMenuAction::ToggleEdit,
                label: gnos_i18n::t("Done").to_owned(),
            });
            items.push(BarMenuItem {
                action: BarMenuAction::OpenSettings,
                label: gnos_i18n::t("Bar settings").to_owned(),
            });
        } else {
            if let Some(entry) = entry
                && !locked
                && let Some(order) = order
                && in_order(order, entry)
            {
                if super::bar_keys::move_target(order, entry, -1).is_ok() {
                    items.push(BarMenuItem {
                        action: BarMenuAction::Earlier,
                        label: gnos_i18n::t("Move earlier").to_owned(),
                    });
                }
                if super::bar_keys::move_target(order, entry, 1).is_ok() {
                    items.push(BarMenuItem {
                        action: BarMenuAction::Later,
                        label: gnos_i18n::t("Move later").to_owned(),
                    });
                }
                if entry_module(entry).is_some() {
                    items.push(BarMenuItem {
                        action: BarMenuAction::Hide,
                        label: gnos_i18n::t("Hide from bar").to_owned(),
                    });
                }
            }
            if !locked {
                items.push(BarMenuItem {
                    action: BarMenuAction::ToggleEdit,
                    label: gnos_i18n::t("Edit layout").to_owned(),
                });
            }
            items.push(BarMenuItem {
                action: BarMenuAction::ToggleLock,
                label: if locked {
                    gnos_i18n::t("Unlock the layout")
                } else {
                    gnos_i18n::t("Lock the layout")
                }
                .to_owned(),
            });
            items.push(BarMenuItem {
                action: BarMenuAction::OpenSettings,
                label: gnos_i18n::t("Bar settings").to_owned(),
            });
        }
        let title = match entry.and_then(entry_module) {
            Some(module) => crate::settings_pages::module_label(module).to_owned(),
            None => gnos_i18n::t("Bar").to_owned(),
        };
        let rect = anchor(at, viewport, items.len());
        Self {
            entry,
            locked,
            title,
            items,
            rect,
            hovered: None,
            selected: 0,
            keyboard: false,
        }
    }

    /// The menu listing the native modules that are not on the Bar, to add
    /// one to `zone`. `None` when every module is already there.
    pub(super) fn open_add(
        zone: u8,
        at: (f32, f32),
        viewport: (f32, f32),
        hidden: &[BarModule],
    ) -> Option<Self> {
        if hidden.is_empty() {
            return None;
        }
        let items: Vec<BarMenuItem> = hidden
            .iter()
            .map(|module| BarMenuItem {
                action: BarMenuAction::Add {
                    module: *module,
                    zone,
                },
                label: crate::settings_pages::module_label(*module).to_owned(),
            })
            .collect();
        let rect = anchor(at, viewport, items.len());
        Some(Self {
            entry: None,
            locked: false,
            title: gnos_i18n::t("Add a module").to_owned(),
            items,
            rect,
            hovered: None,
            selected: 0,
            keyboard: false,
        })
    }

    /// The row index under a scene point, if any.
    pub(super) fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        if !self.rect.contains(x, y) {
            return None;
        }
        let top = self.rect.y + PAD + HEADER;
        let row = ((y - top) / ROW).floor();
        if row < 0.0 {
            return None;
        }
        let index = usize::try_from(row as i64).ok()?;
        (index < self.items.len()).then_some(index)
    }

    /// The action under a scene point, if any.
    pub(super) fn hit(&self, x: f32, y: f32) -> Option<BarMenuAction> {
        self.row_at(x, y).map(|index| self.items[index].action)
    }

    /// Follow the pointer: returns whether the highlighted row changed.
    pub(super) fn set_hover(&mut self, x: f32, y: f32) -> bool {
        let hovered = self.row_at(x, y);
        if hovered == self.hovered {
            return false;
        }
        self.hovered = hovered;
        if hovered.is_some() {
            self.keyboard = false;
        }
        true
    }

    /// Move the keyboard selection by `dir`, wrapping at the ends.
    pub(super) fn move_selection(&mut self, dir: isize) -> usize {
        let n = self.items.len() as isize;
        if n == 0 {
            return 0;
        }
        let next = (self.selected as isize + dir).rem_euclid(n);
        self.selected = next as usize;
        self.keyboard = true;
        self.selected
    }

    /// The highlighted row, whichever input mode drives it.
    pub(super) fn highlighted(&self) -> Option<usize> {
        if self.keyboard {
            (self.selected < self.items.len()).then_some(self.selected)
        } else {
            self.hovered
        }
    }

    pub(super) fn selected_action(&self) -> Option<BarMenuAction> {
        self.items.get(self.selected).map(|item| item.action)
    }

    /// The panel painted over the scene.
    pub(super) fn layer(&self) -> gpui::Div {
        use crate::notification_view::{line, with_alpha};
        use crate::reference_bar::{
            COLOR_ON_SURFACE, COLOR_ON_SURFACE_VARIANT, COLOR_OUTLINE_VARIANT, COLOR_PRIMARY,
            COLOR_SURFACE_CONTAINER_HIGHEST,
        };
        let highlighted = self.highlighted();
        div()
            .absolute()
            .left(px(self.rect.x))
            .top(px(self.rect.y))
            .w(px(self.rect.width))
            .h(px(self.rect.height))
            .flex()
            .flex_col()
            .p(px(PAD))
            .rounded(px(crate::panel_rail::radius()))
            .bg(rgba(COLOR_SURFACE_CONTAINER_HIGHEST))
            .border_1()
            .border_color(rgba(COLOR_OUTLINE_VARIANT))
            .child(
                div()
                    .h(px(HEADER))
                    .flex()
                    .items_center()
                    .px(px(8.0))
                    .child(line(&self.title, COLOR_ON_SURFACE_VARIANT, 11.0, 14.0)),
            )
            .children(self.items.iter().enumerate().map(|(index, item)| {
                let hot = highlighted == Some(index);
                div()
                    .h(px(ROW))
                    .rounded(px(8.0))
                    .when(hot, |d| d.bg(with_alpha(COLOR_PRIMARY, 0x30)))
                    .flex()
                    .items_center()
                    .px(px(8.0))
                    .child(line(&item.label, COLOR_ON_SURFACE, 13.0, 16.0))
            }))
    }
}

impl SceneHost {
    /// A secondary press on the Bar: open the module menu, or the Bar menu
    /// on the bare Bar; a second press closes it. Returns whether it was the
    /// menu's.
    pub(super) fn bar_menu_secondary(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        if self.bar_menu.is_some() {
            self.bar_menu = None;
            self.bar_menu_swallow_up = true;
            println!("GNOS_UX_BAR_MENU state=closed reason=second_press");
            cx.notify();
            return true;
        }
        if self.settings.is_open() || self.bar_travelling {
            return false;
        }
        let module = self.bar_module_at(x, y);
        let on_bar = module.is_some() || {
            let side = self.rail_side();
            let (rx, ry, rw, rh) = side.rail_rect(self.bar_viewport);
            x >= rx && x <= rx + rw && y >= ry && y <= ry + rh
        };
        if !on_bar {
            return false;
        }
        let prefs = crate::surface_prefs::current();
        let order = self.bar_rest_order.clone();
        let menu = BarMenu::open(
            module.map(|m| m.entry),
            (x, y),
            self.bar_viewport,
            order.as_ref(),
            prefs.bar_layout_locked,
            self.bar_edit_mode,
        );
        println!(
            "GNOS_UX_BAR_MENU state=open target={:?} items={}",
            menu.entry,
            menu.items.len()
        );
        self.bar_menu = Some(menu);
        self.bar_menu_swallow_up = true;
        // The menu is modal: the Bar's hover panels go back in instead of
        // lingering behind it.
        self.close_bar_overlays(cx);
        cx.notify();
        true
    }

    /// Put the Bar's transient surfaces back in before a modal menu or the
    /// edit mode covers them.
    fn close_bar_overlays(&mut self, cx: &mut Context<Self>) {
        use crate::attention::Attendant;
        self.attention_close(
            &[
                Attendant::Dashboard,
                Attendant::Workspaces,
                Attendant::Session,
                Attendant::Utilities,
                Attendant::Overflow,
            ],
            cx,
        );
    }

    /// A primary press while the menu is open: choose the row, or close it
    /// on a press outside; either way the press does not reach what is
    /// beneath.
    pub(super) fn bar_menu_pointer(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.bar_menu.as_ref() else {
            return false;
        };
        let action = menu.hit(x, y);
        if let Some(action) = action {
            self.bar_menu_apply(action, cx);
        } else {
            self.bar_menu = None;
            println!("GNOS_UX_BAR_MENU state=closed reason=press_outside");
            cx.notify();
        }
        // The release of this press acts on nothing beneath the menu either.
        self.swallow_click = true;
        true
    }

    /// Keyboard on an open menu: arrows select, Enter/Space chooses, Escape
    /// closes; the menu owns the keyboard while it is out.
    pub(super) fn bar_menu_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(menu) = self.bar_menu.as_mut() else {
            return false;
        };
        match event.keystroke.key.as_str() {
            "up" => {
                let index = menu.move_selection(-1);
                println!("GNOS_UX_BAR_MENU state=select index={index}");
                cx.notify();
            }
            "down" => {
                let index = menu.move_selection(1);
                println!("GNOS_UX_BAR_MENU state=select index={index}");
                cx.notify();
            }
            "enter" | "space" => {
                if let Some(action) = menu.selected_action() {
                    self.bar_menu_apply(action, cx);
                }
            }
            "escape" => {
                self.bar_menu_escape(cx);
            }
            _ => {}
        }
        true
    }

    /// Escape closes the menu; returns whether it was open.
    pub(super) fn bar_menu_escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.bar_menu.take().is_some() {
            println!("GNOS_UX_BAR_MENU state=closed reason=escape");
            cx.notify();
            return true;
        }
        false
    }

    /// Carry out one chosen row.
    fn bar_menu_apply(&mut self, action: BarMenuAction, cx: &mut Context<Self>) {
        let entry = self.bar_menu.as_ref().and_then(|menu| menu.entry);
        self.bar_menu = None;
        match action {
            BarMenuAction::Earlier | BarMenuAction::Later => {
                let Some(entry) = entry else { return };
                let dir = if action == BarMenuAction::Earlier {
                    -1
                } else {
                    1
                };
                let outcome = self.bar_keys_move(entry, dir, cx);
                println!(
                    "GNOS_UX_BAR_MENU action=move module={entry:?} dir={dir} outcome={outcome}"
                );
            }
            BarMenuAction::Hide => {
                let Some(entry) = entry else { return };
                let Some(order) = self.bar_rest_order.clone() else {
                    println!("GNOS_UX_BAR_MENU action=hide module={entry:?} outcome=NO_ORDER");
                    return;
                };
                let next = crate::bar_strip::moved(&order, entry, None);
                let outcome = self.write_module_order(&next, cx);
                if outcome == "SENT" {
                    self.bar_order_pending = Some((next, Instant::now()));
                }
                println!("GNOS_UX_BAR_MENU action=hide module={entry:?} outcome={outcome}");
            }
            BarMenuAction::ToggleEdit => {
                if self.bar_edit_mode {
                    self.bar_edit_mode = false;
                    println!("GNOS_UX_BAR_EDIT state=stop reason=done");
                } else if crate::surface_prefs::current().bar_layout_locked {
                    println!("GNOS_UX_BAR_EDIT state=refused reason=layout_locked");
                } else {
                    self.bar_edit_mode = true;
                    self.close_bar_overlays(cx);
                    println!("GNOS_UX_BAR_EDIT state=start");
                }
            }
            BarMenuAction::ToggleLock => {
                let mut prefs = crate::surface_prefs::current();
                prefs.bar_layout_locked = !prefs.bar_layout_locked;
                let outcome = crate::surface_prefs::save(&prefs).map_err(|e| e.to_string());
                println!(
                    "GNOS_UX_BAR_MENU action=lock locked={} outcome={outcome:?}",
                    prefs.bar_layout_locked
                );
                if prefs.bar_layout_locked && self.bar_edit_mode {
                    self.bar_edit_mode = false;
                    println!("GNOS_UX_BAR_EDIT state=stop reason=layout_locked");
                }
                crate::surface_prefs::SettingsChanged::announce(cx);
            }
            BarMenuAction::Add { module, zone } => {
                let Some(order) = self.bar_rest_order.clone() else {
                    println!("GNOS_UX_BAR_EDIT action=add module={module:?} outcome=NO_ORDER");
                    self.refresh_settings_lines(cx);
                    cx.notify();
                    return;
                };
                if zone > 2 || crate::surface_prefs::current().bar_layout_locked {
                    println!("GNOS_UX_BAR_EDIT action=add module={module:?} outcome=REFUSED");
                    self.refresh_settings_lines(cx);
                    cx.notify();
                    return;
                }
                let mut groups = order.0.clone();
                let entry = super::bar_edit::entry_of(module);
                if groups.iter().any(|group| group.contains(&entry)) {
                    println!("GNOS_UX_BAR_EDIT action=add module={module:?} outcome=ALREADY");
                    self.refresh_settings_lines(cx);
                    cx.notify();
                    return;
                }
                groups[usize::from(zone)].push(entry);
                let next = crate::reference_bar::BarModuleOrder(groups);
                let outcome = self.write_module_order(&next, cx);
                if outcome == "SENT" {
                    self.bar_order_pending = Some((next, Instant::now()));
                }
                println!(
                    "GNOS_UX_BAR_EDIT action=add module={module:?} zone={zone} outcome={outcome}"
                );
            }
            BarMenuAction::OpenSettings => {
                self.request_settings(crate::settings_pages::PageId::Bar, cx);
                println!("GNOS_UX_BAR_MENU action=settings outcome=open");
            }
        }
        self.refresh_settings_lines(cx);
        cx.notify();
    }

    /// The menu's layer for the next frame.
    pub(super) fn bar_menu_layer(&self) -> Option<gpui::Div> {
        self.bar_menu.as_ref().map(BarMenu::layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use IdleBarEntry as E;

    fn order() -> BarModuleOrder {
        BarModuleOrder([
            vec![E::Logo, E::Workspaces],
            vec![E::ActiveWindow],
            vec![E::Tray, E::Clock, E::StatusIcons, E::Power],
        ])
    }

    #[test]
    fn a_module_menu_offers_its_moves_hide_lock_and_settings() {
        let menu = BarMenu::open(
            Some(E::Workspaces),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            false,
            false,
        );
        let actions: Vec<_> = menu.items.iter().map(|i| i.action).collect();
        assert_eq!(
            actions,
            [
                BarMenuAction::Earlier,
                BarMenuAction::Later,
                BarMenuAction::Hide,
                BarMenuAction::ToggleEdit,
                BarMenuAction::ToggleLock,
                BarMenuAction::OpenSettings,
            ]
        );
        assert_eq!(menu.title, "Workspaces");
    }

    #[test]
    fn ends_drop_the_impossible_moves_and_the_locked_bar_keeps_the_lock() {
        let menu = BarMenu::open(
            Some(E::Logo),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            false,
            false,
        );
        assert_eq!(menu.items[0].action, BarMenuAction::Later);
        assert!(
            !menu
                .items
                .iter()
                .any(|i| i.action == BarMenuAction::Earlier)
        );
        let locked = BarMenu::open(
            Some(E::Logo),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            true,
            false,
        );
        let actions: Vec<_> = locked.items.iter().map(|i| i.action).collect();
        assert_eq!(
            actions,
            [BarMenuAction::ToggleLock, BarMenuAction::OpenSettings]
        );
        assert_eq!(locked.items[0].label, "Unlock the layout");
        let bar = BarMenu::open(None, (100.0, 10.0), (1920.0, 1080.0), None, false, false);
        assert_eq!(bar.title, "Bar");
        assert_eq!(bar.items.len(), 3);
        let done = BarMenu::open(
            Some(E::Workspaces),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            false,
            true,
        );
        let actions: Vec<_> = done.items.iter().map(|i| i.action).collect();
        assert_eq!(
            actions,
            [BarMenuAction::ToggleEdit, BarMenuAction::OpenSettings]
        );
        assert_eq!(done.items[0].label, "Done");
        let add = BarMenu::open_add(
            1,
            (100.0, 10.0),
            (1920.0, 1080.0),
            &[BarModule::Notifications, BarModule::Settings],
        )
        .expect("hidden modules");
        assert_eq!(add.title, "Add a module");
        assert_eq!(
            add.items[0].action,
            BarMenuAction::Add {
                module: BarModule::Notifications,
                zone: 1
            }
        );
    }

    #[test]
    fn rows_hit_the_action_and_the_menu_stays_inside_the_viewport() {
        let menu = BarMenu::open(
            Some(E::Clock),
            (1900.0, 1070.0),
            (1920.0, 1080.0),
            Some(&order()),
            false,
            false,
        );
        assert!(menu.rect.x + menu.rect.width <= 1920.0 - 8.0 + 0.01);
        assert!(menu.rect.y + menu.rect.height <= 1080.0 - 8.0 + 0.01);
        let top = menu.rect.y + PAD + HEADER;
        assert_eq!(
            menu.hit(menu.rect.x + 20.0, top + 5.0),
            Some(menu.items[0].action)
        );
        assert_eq!(
            menu.hit(menu.rect.x + 20.0, top + ROW + 5.0),
            Some(menu.items[1].action)
        );
        assert_eq!(menu.hit(menu.rect.x - 1.0, top + 5.0), None);
        assert_eq!(menu.hit(menu.rect.x + 20.0, menu.rect.y + 5.0), None);
    }
    #[test]
    fn an_open_menu_claims_the_whole_viewport_and_edit_mode_its_slots() {
        let menu = BarMenu::open(
            Some(E::Clock),
            (30.0, 700.0),
            (916.0, 1042.0),
            Some(&order()),
            false,
            false,
        );
        let regions = overlay_input_regions((916.0, 1042.0), Some(&menu), &[]);
        assert_eq!(regions.len(), 1);
        assert_eq!(
            (
                regions[0].x,
                regions[0].y,
                regions[0].width,
                regions[0].height
            ),
            (0.0, 0.0, 916.0, 1042.0)
        );
        let slot = super::super::bar_edit::EditSlot {
            zone: 1,
            x: 20.0,
            y: 300.0,
            size: 26.0,
        };
        let regions = overlay_input_regions((916.0, 1042.0), None, std::slice::from_ref(&slot));
        assert_eq!(regions.len(), 1);
        assert_eq!(
            (
                regions[0].x,
                regions[0].y,
                regions[0].width,
                regions[0].height
            ),
            (20.0, 300.0, 26.0, 26.0)
        );
        assert!(overlay_input_regions((916.0, 1042.0), None, &[]).is_empty());
    }
    #[test]
    fn menu_rows_hover_and_keyboard_selection_stay_in_bounds() {
        let mut menu = BarMenu::open(
            Some(E::Clock),
            (30.0, 700.0),
            (916.0, 1042.0),
            Some(&order()),
            false,
            false,
        );
        let top = menu.rect.y + PAD + HEADER;
        assert!(menu.set_hover(menu.rect.x + 10.0, top + ROW + 4.0));
        assert_eq!(menu.highlighted(), Some(1));
        assert!(!menu.set_hover(menu.rect.x + 10.0, top + ROW + 8.0));
        assert_eq!(menu.move_selection(-1), menu.items.len() - 1);
        assert_eq!(menu.highlighted(), Some(menu.items.len() - 1));
        assert_eq!(menu.selected_action(), Some(BarMenuAction::OpenSettings));
        assert_eq!(menu.move_selection(1), 0);
        assert_eq!(menu.highlighted(), Some(0));
    }
}
