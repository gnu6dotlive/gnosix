//! BAR-01K: the Bar's context menu (wave 3, module edit).
//!
//! A secondary click on a Bar module opens its menu; a secondary click on
//! the bare Bar opens the Bar's own. The menu is a pure list of actions
//! (earlier, later, hide, lock the layout, Bar settings), anchored to the
//! press and kept inside the viewport. It changes only what the palette
//! already owns: the module order through the profile authority (as a drag
//! does), the layout lock through `SurfacePrefs`, and the Settings page.

use super::*;
use crate::rail_topology::RailSide;
use crate::reference_bar::{BarModuleOrder, IdleBarEntry};
use in_gnu_os_settings_read_model::BarModule;

pub(super) const WIDTH: f32 = 166.0;
const ROW: f32 = 32.0;
const HEADER: f32 = 18.0;
const ROW_GAP: f32 = 2.0;
const HEADER_GAP: f32 = 6.0;
/// The mockup's envelope padding around the content (`ENVELOPE_PAD` in
/// `gnu6/desk` `src/render/bar.js`): the shell field hull extends this far
/// beyond the content on every side.
const ENVELOPE_PAD: f32 = 12.0;
const MARGIN: f32 = 8.0;

/// The content height for `rows` rows (header, its 6 px gap, the rows and
/// their 2 px gaps).
pub(super) fn menu_height(rows: usize) -> f32 {
    let rows = rows as f32;
    HEADER + HEADER_GAP + rows * ROW + (rows - 1.0).max(0.0) * ROW_GAP
}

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
    Hide,
    ToggleEdit,
    ToggleLock,
    OpenSettings,
    /// Switch the open module menu to the Bar's own menu.
    BarMenu,
    /// Move the module to the Deck (unsupported modules keep only the Bar
    /// removal semantics; the receipt names the outcome).
    ToDeck,
    /// Add this hidden module to the zone (0 start, 1 centre, 2 end).
    Add {
        module: BarModule,
        zone: u8,
    },
    /// End the edit mode from its slot menu (the maquette's « Terminer »).
    DoneEdit,
}

/// One clickable row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BarMenuItem {
    pub action: BarMenuAction,
    pub label: String,
    /// Tabler outline icon name shown before the label (V-004/V-007).
    pub icon: &'static str,
}

fn action_icon(action: BarMenuAction, locked: bool, editing: bool) -> &'static str {
    match action {
        BarMenuAction::Hide => "x",
        BarMenuAction::ToggleEdit => {
            if editing {
                "check"
            } else {
                "pencil"
            }
        }
        BarMenuAction::ToggleLock => {
            if locked {
                "lock"
            } else {
                "lock-open"
            }
        }
        BarMenuAction::OpenSettings => "settings",
        BarMenuAction::BarMenu => "layout-sidebar",
        BarMenuAction::ToDeck => "cards",
        BarMenuAction::Add { .. } => "plus",
        BarMenuAction::DoneEdit => "check",
    }
}

/// The extrusion of the open Bar menu, attached to the shell's material
/// spring (Advanced › Matière › Extrusion). The canonical state is the
/// endpoint; reduced motion snaps there; once settled it asks no frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MenuReveal {
    pub value: f32,
    pub velocity: f32,
    pub target: bool,
    pub last: Option<Instant>,
}

impl Default for MenuReveal {
    fn default() -> Self {
        Self::endpoint(false)
    }
}

impl MenuReveal {
    pub(super) fn endpoint(open: bool) -> Self {
        Self {
            value: if open { 1.0 } else { 0.0 },
            velocity: 0.0,
            target: open,
            last: None,
        }
    }

    /// Re-target the open state. A re-open mid-flight keeps its position and
    /// velocity (interruption is continuous, SUR-007); reduced motion lands
    /// on the composed endpoint at once (SUR-004); a close removes the
    /// surface and returns to the canonical closed endpoint (SUR-009).
    pub(super) fn retarget(&mut self, open: bool, reduced: bool) {
        self.target = open;
        self.last = None;
        if !open {
            *self = Self::endpoint(false);
        } else if reduced {
            *self = Self::endpoint(true);
        }
    }

    /// Advance one motion tick towards the open endpoint; returns whether a
    /// further frame is needed. At most 100 ms of wall-clock is charged after
    /// an idle gap, and nothing is asked once settled.
    pub(super) fn tick(
        &mut self,
        now: Instant,
        reduced: bool,
        spring: &in_gnu6_core::SpringConfig,
    ) -> bool {
        if !self.target {
            return false;
        }
        if reduced {
            *self = Self::endpoint(true);
            return false;
        }
        let dt = self
            .last
            .map_or(1.0 / 120.0, |last| {
                now.saturating_duration_since(last).as_secs_f32()
            })
            .min(0.1);
        self.last = Some(now);
        let state = in_gnu6_core::SpringState {
            position: f64::from(self.value),
            velocity: f64::from(self.velocity),
        };
        let next = in_gnu6_core::spring_step(spring, &state, 1.0, f64::from(dt));
        let mut value = next.position as f32;
        let mut velocity = next.velocity as f32;
        if !value.is_finite() || !velocity.is_finite() {
            *self = Self::endpoint(true);
            return false;
        }
        if value < 0.0 {
            value = 0.0;
            velocity = 0.0;
        }
        if value >= 1.0 || ((value - 1.0).abs() < 0.0005 && velocity.abs() < 0.01) {
            *self = Self::endpoint(true);
            return false;
        }
        self.value = value;
        self.velocity = velocity;
        true
    }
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
    /// The Bar point (clamped to the viewport) the envelope extrudes from.
    pub anchor: (f32, f32),
    /// Row held down by a primary press, until the release chooses or cancels.
    pub pressed: Option<usize>,
    /// The rail edge the panel extrudes from.
    pub side: RailSide,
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

/// The travel of the extrusion reveal: from inside the rail (0) to the
/// settled panel (1).
const EXTRUDE_TRAVEL: f32 = 18.0;

/// The attached panel for a press at `at` on the rail `side`: flush against
/// the rail's inner edge, aligned along the rail near the press, clamped
/// inside the viewport margins.
fn anchor_on(at: (f32, f32), viewport: (f32, f32), rows: usize, side: RailSide) -> MenuRect {
    let height = menu_height(rows);
    let rail = crate::rail_topology::rail_width();
    let max_x = (viewport.0 - WIDTH - MARGIN).max(MARGIN);
    let max_y = (viewport.1 - height - MARGIN).max(MARGIN);
    let (x, y) = match side {
        RailSide::Left => (
            rail + ENVELOPE_PAD,
            (at.1 - height / 2.0).clamp(MARGIN, max_y),
        ),
        RailSide::Right => (
            (viewport.0 - rail - ENVELOPE_PAD - WIDTH).clamp(MARGIN, max_x),
            (at.1 - height / 2.0).clamp(MARGIN, max_y),
        ),
        RailSide::Top => (
            (at.0 - WIDTH / 2.0).clamp(MARGIN, max_x),
            rail + ENVELOPE_PAD,
        ),
        RailSide::Bottom => (
            (at.0 - WIDTH / 2.0).clamp(MARGIN, max_x),
            (viewport.1 - rail - ENVELOPE_PAD - height).clamp(MARGIN, max_y),
        ),
    };
    MenuRect {
        x,
        y,
        width: WIDTH,
        height,
    }
}

/// The opaque bridge that hides the panel's join-side border and fuses it
/// into the rail over the middle of its edge.
fn join_bridge(rect: MenuRect, side: RailSide) -> MenuRect {
    let inset = 12.0;
    let hull = MenuRect {
        x: rect.x - ENVELOPE_PAD,
        y: rect.y - ENVELOPE_PAD,
        width: rect.width + 2.0 * ENVELOPE_PAD,
        height: rect.height + 2.0 * ENVELOPE_PAD,
    };
    match side {
        RailSide::Left => MenuRect {
            x: hull.x - 2.0,
            y: hull.y + inset,
            width: 9.0,
            height: (hull.height - 2.0 * inset).max(0.0),
        },
        RailSide::Right => MenuRect {
            x: hull.x + hull.width - 7.0,
            y: hull.y + inset,
            width: 9.0,
            height: (hull.height - 2.0 * inset).max(0.0),
        },
        RailSide::Top => MenuRect {
            x: hull.x + inset,
            y: hull.y - 2.0,
            width: (hull.width - 2.0 * inset).max(0.0),
            height: 9.0,
        },
        RailSide::Bottom => MenuRect {
            x: hull.x + inset,
            y: hull.y + hull.height - 7.0,
            width: (hull.width - 2.0 * inset).max(0.0),
            height: 9.0,
        },
    }
}

impl BarMenu {
    /// Build the menu for a press at `at` in a viewport, for a Bar module
    /// (`Some(entry)`) or the bare Bar (`None`).
    #[cfg(test)]
    pub(super) fn open(
        entry: Option<IdleBarEntry>,
        at: (f32, f32),
        viewport: (f32, f32),
        order: Option<&BarModuleOrder>,
        locked: bool,
        editing: bool,
    ) -> Self {
        Self::open_on(entry, at, viewport, order, locked, editing, RailSide::Left)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_on(
        entry: Option<IdleBarEntry>,
        at: (f32, f32),
        viewport: (f32, f32),
        _order: Option<&BarModuleOrder>,
        locked: bool,
        editing: bool,
        side: RailSide,
    ) -> Self {
        let mut items = Vec::new();
        if editing {
            items.push(BarMenuItem {
                action: BarMenuAction::ToggleEdit,
                label: gnos_i18n::t("Done").to_owned(),
                icon: action_icon(BarMenuAction::ToggleEdit, locked, editing),
            });
            items.push(BarMenuItem {
                action: BarMenuAction::OpenSettings,
                label: gnos_i18n::t("Bar settings").to_owned(),
                icon: action_icon(BarMenuAction::OpenSettings, locked, editing),
            });
        } else if let Some(entry) = entry {
            // The Agnosix module menu (gnu6/desk bar.js): settings of the
            // module's page, the Bar's own menu, moving to the Deck and
            // removing the module.
            items.push(BarMenuItem {
                action: BarMenuAction::OpenSettings,
                label: gnos_i18n::t("Modules settings").to_owned(),
                icon: action_icon(BarMenuAction::OpenSettings, locked, editing),
            });
            items.push(BarMenuItem {
                action: BarMenuAction::BarMenu,
                label: gnos_i18n::t("Bar menu").to_owned(),
                icon: action_icon(BarMenuAction::BarMenu, locked, editing),
            });
            if !locked && entry_module(entry).is_some() {
                items.push(BarMenuItem {
                    action: BarMenuAction::ToDeck,
                    label: gnos_i18n::t("Move to the Deck").to_owned(),
                    icon: action_icon(BarMenuAction::ToDeck, locked, editing),
                });
                items.push(BarMenuItem {
                    action: BarMenuAction::Hide,
                    label: gnos_i18n::t("Remove").to_owned(),
                    icon: action_icon(BarMenuAction::Hide, locked, editing),
                });
            }
        } else {
            // The Bar's own menu: edit, lock and settings.
            if !locked {
                items.push(BarMenuItem {
                    action: BarMenuAction::ToggleEdit,
                    label: gnos_i18n::t("Edit layout").to_owned(),
                    icon: action_icon(BarMenuAction::ToggleEdit, locked, editing),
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
                icon: action_icon(BarMenuAction::ToggleLock, locked, editing),
            });
            items.push(BarMenuItem {
                action: BarMenuAction::OpenSettings,
                label: gnos_i18n::t("Bar settings").to_owned(),
                icon: action_icon(BarMenuAction::OpenSettings, locked, editing),
            });
        }
        let title = match entry.and_then(entry_module) {
            Some(module) => crate::settings_pages::module_label(module).to_owned(),
            None => gnos_i18n::t("Bar").to_owned(),
        };
        let rect = anchor_on(at, viewport, items.len(), side);
        Self {
            entry,
            locked,
            title,
            items,
            rect,
            hovered: None,
            selected: 0,
            keyboard: false,
            anchor: (at.0.clamp(0.0, viewport.0), at.1.clamp(0.0, viewport.1)),
            pressed: None,
            side,
        }
    }

    /// The menu listing the native modules that are not on the Bar, to add
    /// one to `zone`, then the maquette's « Terminer » row.
    #[cfg(test)]
    pub(super) fn open_add(
        zone: u8,
        at: (f32, f32),
        viewport: (f32, f32),
        hidden: &[BarModule],
    ) -> Option<Self> {
        Some(Self::open_add_on(
            zone,
            at,
            viewport,
            hidden,
            RailSide::Left,
        ))
    }

    pub(super) fn open_add_on(
        zone: u8,
        at: (f32, f32),
        viewport: (f32, f32),
        hidden: &[BarModule],
        side: RailSide,
    ) -> Self {
        let mut items: Vec<BarMenuItem> = hidden
            .iter()
            .map(|module| BarMenuItem {
                action: BarMenuAction::Add {
                    module: *module,
                    zone,
                },
                label: crate::settings_pages::module_label(*module).to_owned(),
                icon: action_icon(
                    BarMenuAction::Add {
                        module: *module,
                        zone,
                    },
                    false,
                    false,
                ),
            })
            .collect();
        items.push(BarMenuItem {
            action: BarMenuAction::DoneEdit,
            label: gnos_i18n::t("Done").to_owned(),
            icon: action_icon(BarMenuAction::DoneEdit, false, false),
        });
        let rect = anchor_on(at, viewport, items.len(), side);
        Self {
            entry: None,
            locked: false,
            title: gnos_i18n::t("Add a module").to_owned(),
            items,
            rect,
            hovered: None,
            selected: 0,
            keyboard: false,
            anchor: (at.0.clamp(0.0, viewport.0), at.1.clamp(0.0, viewport.1)),
            pressed: None,
            side,
        }
    }

    /// The row index under a scene point, if any.
    pub(super) fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        if !self.rect.contains(x, y) {
            return None;
        }
        let top = self.rect.y + HEADER + HEADER_GAP;
        if y < top {
            return None;
        }
        let stride = ROW + ROW_GAP;
        let offset = y - top;
        let row = (offset / stride).floor();
        if offset - row * stride > ROW {
            return None;
        }
        let index = usize::try_from(row as i64).ok()?;
        (index < self.items.len()).then_some(index)
    }

    /// The action under a scene point, if any.
    #[cfg(test)]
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
        self.pressed = None;
        self.selected
    }

    /// The row a primary press holds down: it paints pressed until release.
    /// Returns the pressed index when the press is on a row.
    pub(super) fn press(&mut self, x: f32, y: f32) -> Option<usize> {
        let index = self.row_at(x, y)?;
        self.pressed = Some(index);
        self.hovered = Some(index);
        self.keyboard = false;
        Some(index)
    }

    /// The release chooses the pressed row if it lands on it, cancels it
    /// otherwise. Returns the action to carry out, or `None`.
    pub(super) fn release(&mut self, x: f32, y: f32) -> Option<BarMenuAction> {
        let pressed = self.pressed.take()?;
        if self.row_at(x, y) == Some(pressed) {
            self.items.get(pressed).map(|item| item.action)
        } else {
            None
        }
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

    /// Where the panel's top-left moves during the extrusion: from inside
    /// the rail (`progress = 0`, shifted by `EXTRUDE_TRAVEL`) out to its
    /// settled attached position (`progress = 1`, offset 0).
    pub(super) fn reveal_offset(&self, progress: f32) -> (f32, f32) {
        let p = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let travel = EXTRUDE_TRAVEL * (1.0 - p);
        match self.side {
            RailSide::Left => (-travel, 0.0),
            RailSide::Right => (travel, 0.0),
            RailSide::Top => (0.0, -travel),
            RailSide::Bottom => (0.0, travel),
        }
    }

    /// The menu's footprint as a member of the shell field: the panel shape
    /// (rounded control radius) with its rail-facing side reaching into the
    /// frame so the signed-distance field joins it with a fillet. Progress
    /// follows the extrusion reveal so the field grows out of the rail.
    pub(super) fn field_member(
        &self,
        progress: f32,
    ) -> gnos_ux_surface::grammar::shell_field::FieldBox {
        let (dx, dy) = self.reveal_offset(progress);
        let x = self.rect.x + dx - ENVELOPE_PAD;
        let y = self.rect.y + dy - ENVELOPE_PAD;
        let radius = crate::panel_rail::radius();
        let (l, t, r, b) = (
            x,
            y,
            x + self.rect.width + 2.0 * ENVELOPE_PAD,
            y + self.rect.height + 2.0 * ENVELOPE_PAD,
        );
        let (l, t, r, b) = match self.side {
            RailSide::Left => (l - radius, t, r, b),
            RailSide::Right => (l, t, r + radius, b),
            RailSide::Top => (l, t - radius, r, b),
            RailSide::Bottom => (l, t, r, b + radius),
        };
        gnos_ux_surface::grammar::shell_field::FieldBox::new(l, t, r, b, radius)
    }

    /// The panel painted over the scene, `reveal` in `[0, 1]` being the
    /// extrusion's spring progress (`1` is the settled canonical panel).
    /// Styling, radius, text and accessibility come from the product
    /// primitives (M-005): the rows publish their selected state through
    /// `control_accessibility` and share `ProductPalette` with the rest of
    /// the shell.
    pub(super) fn layer_with_reveal(&self, reveal: f32, field_painted: bool) -> gpui::Div {
        use crate::product_design::{
            ProductControlFocus, ProductControlState, ProductDesignContext, ProductPalette,
            ProductRadius, ProductTextStyle, control_accessibility, text,
        };
        let progress = if reveal.is_finite() {
            reveal.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (dx, dy) = self.reveal_offset(progress);
        let highlighted = self.highlighted();
        let context = ProductDesignContext::default();
        let bridge = join_bridge(self.rect, self.side);
        let fill = ProductPalette::panel_solid();
        let mut panel = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .rounded(px(ProductRadius::control()));
        if !field_painted {
            panel = panel
                .bg(fill)
                .border_1()
                .border_color(ProductPalette::border());
        }
        let panel = panel
            .child(
                div()
                    .h(px(HEADER))
                    .mx(px(4.0))
                    .mb(px(4.0))
                    .flex()
                    .items_center()
                    .child(
                        text(self.title.clone(), ProductTextStyle::Label, context)
                            .relative()
                            .top(px(1.0)),
                    ),
            )
            .children(self.items.iter().enumerate().map(|(index, item)| {
                let hot = highlighted == Some(index);
                let pressed = self.pressed == Some(index);
                let state = if hot {
                    ProductControlState::Selected
                } else {
                    ProductControlState::Default
                };
                let icon_color = if hot {
                    crate::reference_bar::COLOR_PRIMARY
                } else {
                    crate::reference_bar::COLOR_ON_SURFACE
                };
                let row = div()
                    .id(("gnosix-bar-menu-row", index))
                    .h(px(ROW))
                    .rounded(px(ProductRadius::control()))
                    .when(pressed, |d| d.bg(ProductPalette::control_pressed()))
                    .when(hot && !pressed, |d| d.bg(ProductPalette::control_hover()))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(10.0))
                    .child(crate::icons::icon(item.icon, 18.0, icon_color))
                    .child(
                        text(item.label.clone(), ProductTextStyle::Label, context)
                            .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                            .font_weight(gpui::FontWeight::NORMAL)
                            .relative()
                            .top(px(1.0)),
                    );
                control_accessibility(
                    row,
                    item.label.clone().into(),
                    state,
                    &ProductControlFocus::inert(),
                )
            }));
        let root = div()
            .absolute()
            .left(px(self.rect.x + dx))
            .top(px(self.rect.y + dy))
            .w(px(self.rect.width))
            .h(px(self.rect.height))
            .opacity(progress)
            .child(panel);
        if field_painted {
            root
        } else {
            root.child(
                div()
                    .absolute()
                    .left(px(bridge.x - self.rect.x))
                    .top(px(bridge.y - self.rect.y))
                    .w(px(bridge.width))
                    .h(px(bridge.height))
                    .bg(fill),
            )
        }
    }
}

impl SceneHost {
    /// A secondary press on the Bar: open the module menu, or the Bar menu
    /// on the bare Bar; a second press closes it. Returns whether it was the
    /// menu's.
    pub(super) fn bar_menu_secondary(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        if self.bar_menu.is_some() {
            self.bar_menu = None;
            self.bar_overlay_reveal.retarget(false, false);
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
        // The envelope attaches to the module (its centre along the Bar),
        // as the mockup's `menu:<module>` does; only the bare Bar takes the
        // press point.
        let anchor = module.as_ref().map_or((x, y), |m| {
            (
                m.rect.x + m.rect.width / 2.0,
                m.rect.y + m.rect.height / 2.0,
            )
        });
        let mut menu = BarMenu::open_on(
            module.map(|m| m.entry),
            anchor,
            self.bar_viewport,
            order.as_ref(),
            prefs.bar_layout_locked,
            self.bar_edit_mode,
            self.rail_side(),
        );
        if let Some(negotiated) = self.negotiate_bar_menu(&mut menu) {
            println!(
                "GNOS_UX_SHELL_SPACE surface=bar_menu strategy={:?} dx={:.1} dy={:.1} overlap_before={:.0} overlap_after={:.0}",
                negotiated.strategy,
                negotiated.dx,
                negotiated.dy,
                negotiated.overlap_before,
                negotiated.overlap_after
            );
        }
        println!(
            "GNOS_UX_BAR_MENU state=open target={:?} items={}",
            menu.entry,
            menu.items.len()
        );
        self.bar_menu = Some(menu);
        self.bar_hover_entry = None;
        self.bar_overlay_reveal
            .retarget(true, self.effective_reduced_motion());
        self.start_motion_driver(cx);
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
        let Some(menu) = self.bar_menu.as_mut() else {
            return false;
        };
        if menu.press(x, y).is_some() {
            // A row now paints pressed; the release chooses it or cancels.
            cx.notify();
        } else {
            self.bar_menu = None;
            self.bar_overlay_reveal.retarget(false, false);
            println!("GNOS_UX_BAR_MENU state=closed reason=press_outside");
            cx.notify();
        }
        // The release of this press acts on nothing beneath the menu either.
        self.swallow_click = true;
        true
    }

    /// The primary release on an open menu: a pressed row runs its action
    /// when the pointer is still on it, and is cancelled otherwise. Returns
    /// whether this release belonged to the menu (it is swallowed).
    pub(super) fn bar_menu_release(&mut self, x: f32, y: f32, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.bar_menu.as_mut() else {
            return false;
        };
        if menu.pressed.is_none() {
            return false;
        }
        let action = menu.release(x, y);
        self.swallow_click = false;
        cx.notify();
        if let Some(action) = action {
            self.bar_menu_apply(action, cx);
        }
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
            self.bar_overlay_reveal.retarget(false, false);
            println!("GNOS_UX_BAR_MENU state=closed reason=escape");
            cx.notify();
            return true;
        }
        false
    }

    /// Carry out one chosen row.
    fn bar_menu_apply(&mut self, action: BarMenuAction, cx: &mut Context<Self>) {
        if action == BarMenuAction::BarMenu {
            let Some(menu) = self.bar_menu.as_ref() else {
                return;
            };
            let (anchor, side) = (menu.anchor, menu.side);
            let order = self.bar_rest_order.clone();
            let locked = crate::surface_prefs::current().bar_layout_locked;
            let editing = self.bar_edit_mode;
            let next = BarMenu::open_on(
                None,
                anchor,
                self.bar_viewport,
                order.as_ref(),
                locked,
                editing,
                side,
            );
            println!(
                "GNOS_UX_BAR_MENU state=open target=None items={}",
                next.items.len()
            );
            self.bar_menu = Some(next);
            self.bar_hover_entry = None;
            self.bar_menu_swallow_up = true;
            self.bar_overlay_reveal
                .retarget(true, self.effective_reduced_motion());
            self.start_motion_driver(cx);
            cx.notify();
            return;
        }
        let entry = self.bar_menu.as_ref().and_then(|menu| menu.entry);
        self.bar_menu = None;
        self.bar_overlay_reveal.retarget(false, false);
        match action {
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
                    self.bar_edit_stop();
                    println!("GNOS_UX_BAR_EDIT state=stop reason=done");
                } else if crate::surface_prefs::current().bar_layout_locked {
                    println!("GNOS_UX_BAR_EDIT state=refused reason=layout_locked");
                } else {
                    self.bar_edit_mode = true;
                    self.bar_hover_entry = None;
                    self.bar_edit_reveal
                        .retarget(true, self.effective_reduced_motion());
                    self.start_motion_driver(cx);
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
                    self.bar_edit_stop();
                    println!("GNOS_UX_BAR_EDIT state=stop reason=layout_locked");
                }
                crate::surface_prefs::SettingsChanged::announce(cx);
            }
            BarMenuAction::DoneEdit => {
                self.bar_edit_stop();
                println!("GNOS_UX_BAR_EDIT state=stop reason=done");
                cx.notify();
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
            BarMenuAction::ToDeck => {
                let Some(entry) = entry else { return };
                let Some(order) = self.bar_rest_order.clone() else {
                    println!("GNOS_UX_BAR_MENU action=todeck module={entry:?} outcome=NO_ORDER");
                    return;
                };
                let next = crate::bar_strip::moved(&order, entry, None);
                let outcome = self.write_module_order(&next, cx);
                if outcome == "SENT" {
                    self.bar_order_pending = Some((next, Instant::now()));
                }
                println!(
                    "GNOS_UX_BAR_MENU action=todeck module={entry:?} outcome={outcome} detail=removed_from_bar"
                );
            }
            BarMenuAction::BarMenu => {}
            BarMenuAction::OpenSettings => {
                self.request_settings(crate::settings_pages::PageId::Bar, cx);
                println!("GNOS_UX_BAR_MENU action=settings outcome=open");
            }
        }
        self.refresh_settings_lines(cx);
        cx.notify();
    }

    /// The menu's layer for the next frame, extruded by the spring reveal.
    pub(super) fn bar_menu_layer(&self, field_painted: bool) -> Option<gpui::Div> {
        self.bar_menu
            .as_ref()
            .map(|menu| menu.layer_with_reveal(self.bar_overlay_reveal.value, field_painted))
    }

    /// Advance the menu's extrusion on the shared motion clock (ADR-001
    /// material spring); returns whether a further frame is needed. At rest
    /// it returns false, so the motion driver stops and nothing redraws.
    pub(super) fn tick_bar_overlay_reveal(&mut self, motion_now: Instant) -> bool {
        #[cfg(feature = "component-lab")]
        if self.review_native_rail {
            let reduced = self.effective_reduced_motion();
            let spring = self.material_spring_config();
            let menu_moving = self.bar_menu.is_some()
                && self.bar_overlay_reveal.tick(motion_now, reduced, &spring);
            let edit_moving =
                self.bar_edit_mode && self.bar_edit_reveal.tick(motion_now, reduced, &spring);
            return menu_moving || edit_moving;
        }
        #[cfg(not(feature = "component-lab"))]
        let _ = motion_now;
        false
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
    fn a_module_menu_offers_gnosix_settings_bar_menu_todeck_and_remove() {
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
                BarMenuAction::OpenSettings,
                BarMenuAction::BarMenu,
                BarMenuAction::ToDeck,
                BarMenuAction::Hide,
            ]
        );
        assert_eq!(menu.title, "Workspaces");
        assert_eq!(menu.items[0].label, "Modules settings");
        assert_eq!(menu.items[1].label, "Bar menu");
        assert_eq!(menu.items[2].label, "Move to the Deck");
        assert_eq!(menu.items[3].label, "Remove");
    }

    #[test]
    fn a_locked_bar_keeps_the_module_and_bar_menu_offers_edit_lock_and_settings() {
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
            [BarMenuAction::OpenSettings, BarMenuAction::BarMenu]
        );
        let bar = BarMenu::open(None, (100.0, 10.0), (1920.0, 1080.0), None, false, false);
        assert_eq!(bar.title, "Bar");
        assert_eq!(bar.items.len(), 3);
        assert_eq!(bar.items[0].action, BarMenuAction::ToggleEdit);
        assert_eq!(bar.items[1].action, BarMenuAction::ToggleLock);
        assert_eq!(bar.items[2].action, BarMenuAction::OpenSettings);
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
        let done = add.items.last().expect("Done row");
        assert_eq!(done.action, BarMenuAction::DoneEdit);
        assert_eq!(done.label, "Done");
        assert_eq!(done.icon, "check");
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
        let top = menu.rect.y + HEADER + HEADER_GAP;
        assert_eq!(
            menu.hit(menu.rect.x + 20.0, top + 5.0),
            Some(menu.items[0].action)
        );
        assert_eq!(
            menu.hit(menu.rect.x + 20.0, top + ROW + ROW_GAP + 5.0),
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
        let top = menu.rect.y + HEADER + HEADER_GAP;
        assert!(menu.set_hover(menu.rect.x + 10.0, top + ROW + ROW_GAP + 4.0));
        assert_eq!(menu.highlighted(), Some(1));
        assert!(!menu.set_hover(menu.rect.x + 10.0, top + ROW + ROW_GAP + 8.0));
        assert_eq!(menu.move_selection(-1), menu.items.len() - 1);
        assert_eq!(menu.highlighted(), Some(menu.items.len() - 1));
        assert_eq!(menu.selected_action(), Some(BarMenuAction::Hide));
        assert_eq!(menu.move_selection(1), 0);
        assert_eq!(menu.highlighted(), Some(0));
    }
    #[test]
    fn the_menu_extrudes_from_the_rail_and_joins_it_on_every_side() {
        let viewport = (916.0, 1042.0);
        let rail = crate::rail_topology::rail_width();
        for side in [
            RailSide::Left,
            RailSide::Right,
            RailSide::Top,
            RailSide::Bottom,
        ] {
            let menu = BarMenu::open_on(
                Some(E::Clock),
                (30.0, 500.0),
                viewport,
                Some(&order()),
                false,
                false,
                side,
            );
            assert_eq!(menu.side, side);
            // The content sits ENVELOPE_PAD inside the rail and stays in view.
            match side {
                RailSide::Left => {
                    assert_eq!(menu.rect.x, rail + ENVELOPE_PAD);
                    assert!(menu.rect.x + menu.rect.width <= viewport.0 - 8.0);
                }
                RailSide::Right => {
                    assert_eq!(
                        menu.rect.x + menu.rect.width,
                        viewport.0 - rail - ENVELOPE_PAD
                    );
                }
                RailSide::Top => {
                    assert_eq!(menu.rect.y, rail + ENVELOPE_PAD);
                    assert!(
                        menu.rect.x >= 8.0 && menu.rect.x + menu.rect.width <= viewport.0 - 8.0
                    );
                }
                RailSide::Bottom => {
                    assert_eq!(
                        menu.rect.y + menu.rect.height,
                        viewport.1 - rail - ENVELOPE_PAD
                    );
                }
            }
            // The reveal travels from inside the rail out to the settled rect.
            assert_eq!(menu.reveal_offset(1.0), (0.0, 0.0));
            let (dx, dy) = menu.reveal_offset(0.0);
            match side {
                RailSide::Left => assert_eq!((dx, dy), (-EXTRUDE_TRAVEL, 0.0)),
                RailSide::Right => assert_eq!((dx, dy), (EXTRUDE_TRAVEL, 0.0)),
                RailSide::Top => assert_eq!((dx, dy), (0.0, -EXTRUDE_TRAVEL)),
                RailSide::Bottom => assert_eq!((dx, dy), (0.0, EXTRUDE_TRAVEL)),
            }
            assert_eq!(menu.reveal_offset(1.25), (0.0, 0.0));
            assert_eq!(menu.reveal_offset(f32::NAN), (0.0, 0.0));
            // The join bridge covers the join-side border and reaches the rail.
            let bridge = join_bridge(menu.rect, side);
            assert!(bridge.width > 0.0 && bridge.height > 0.0);
            let hull_left = menu.rect.x - ENVELOPE_PAD;
            let hull_right = menu.rect.x + menu.rect.width + ENVELOPE_PAD;
            let hull_top = menu.rect.y - ENVELOPE_PAD;
            let hull_bottom = menu.rect.y + menu.rect.height + ENVELOPE_PAD;
            match side {
                RailSide::Left => assert!(bridge.x < rail && bridge.x + bridge.width > hull_left),
                RailSide::Right => {
                    assert_eq!(hull_right, viewport.0 - rail);
                    assert!(bridge.x + bridge.width > hull_right)
                }
                RailSide::Top => assert!(bridge.y < rail && bridge.y + bridge.height > hull_top),
                RailSide::Bottom => {
                    assert_eq!(hull_bottom, viewport.1 - rail);
                    assert!(bridge.y + bridge.height > hull_bottom)
                }
            }
        }
    }

    #[test]
    fn every_bar_menu_joins_the_shell_field_as_one_piece() {
        use gnos_ux_surface::grammar::shell_field::{FieldBox, FieldTopology, ShellField};
        let viewport = (916.0, 1042.0);
        for side in [
            RailSide::Left,
            RailSide::Right,
            RailSide::Top,
            RailSide::Bottom,
        ] {
            let anchor = match side {
                RailSide::Left => (30.0, 500.0),
                RailSide::Right => (viewport.0 - 30.0, 500.0),
                RailSide::Top => (450.0, 30.0),
                RailSide::Bottom => (450.0, viewport.1 - 30.0),
            };
            let menu = BarMenu::open_on(
                Some(E::Clock),
                anchor,
                viewport,
                Some(&order()),
                false,
                false,
                side,
            );
            let border = crate::reference_bar::reference_shell_border_shown(side, true);
            let hole = border.hole(viewport);
            for progress in [0.0, 0.5, 1.0] {
                let field = ShellField {
                    output: viewport,
                    hollow: FieldBox::new(hole.x0, hole.y0, hole.x1, hole.y1, border.radius),
                    members: vec![menu.field_member(progress)],
                    blend: 30.0,
                    corner: border.corner,
                };
                assert_eq!(
                    field.topology(4.0),
                    FieldTopology {
                        components: 1,
                        holes: 1,
                    },
                    "side={side:?} progress={progress}"
                );
                assert_eq!(
                    field.contour(4.0).len(),
                    1,
                    "side={side:?} progress={progress}"
                );
            }
        }
    }

    #[test]
    fn the_menu_reveal_follows_the_spring_snaps_on_reduced_motion_and_rests() {
        let spring = in_gnu6_core::SpringConfig {
            stiffness: 520.0,
            damping: 38.0,
            mass: 1.0,
        };
        // SUR-004: reduced motion lands on the composed endpoint at once and
        // asks no frame; the settled endpoint equals a canonical fresh open.
        let mut reveal = MenuReveal::default();
        reveal.retarget(true, true);
        assert_eq!(reveal, MenuReveal::endpoint(true));
        assert!(!reveal.tick(Instant::now(), true, &spring));
        assert!(
            !reveal.tick(Instant::now(), false, &spring),
            "no redraw at rest"
        );

        // Spring: continuous motion towards 1, strictly monotonic, finite.
        let mut reveal = MenuReveal::default();
        reveal.retarget(true, false);
        let start = Instant::now();
        let mut now = start;
        let mut previous = 0.0;
        let mut frames = 0;
        loop {
            let moving = reveal.tick(now, false, &spring);
            frames += 1;
            assert!(reveal.value.is_finite() && reveal.velocity.is_finite());
            assert!(reveal.value >= previous - 1e-4);
            previous = reveal.value;
            if !moving {
                break;
            }
            assert!(frames < 1000, "the spring must settle");
            now += std::time::Duration::from_millis(4);
        }
        assert_eq!(reveal, MenuReveal::endpoint(true));
        assert!(frames > 2, "the menu actually travels before settling");

        // SUR-007: a settled axis carries no residue; re-targeting mid-flight
        // preserves position (continuity) instead of jumping back.
        let mut reveal = MenuReveal::default();
        reveal.retarget(true, false);
        reveal.tick(start, false, &spring);
        reveal.tick(start + std::time::Duration::from_millis(16), false, &spring);
        let mid = reveal.value;
        assert!(mid > 0.0 && mid < 1.0);
        reveal.retarget(true, false);
        assert_eq!(reveal.value, mid);
        // SUR-009: closing suppresses the surface and clears the axis.
        reveal.retarget(false, false);
        assert_eq!(reveal, MenuReveal::endpoint(false));
        assert!(!reveal.tick(now, false, &spring));
    }

    #[test]
    fn the_menu_and_edit_surfaces_share_the_single_curvature_authority() {
        // SUR-003: menu, rows, slots, rings and the Done pill all round on
        // `panel_rail::radius()`; no local radius constant remains in the
        // painted overlays.
        let src = include_str!("bar_menu.rs");
        let edit_src = include_str!("bar_edit.rs");
        assert!(src.matches("ProductRadius::control()").count() >= 2);
        assert!(edit_src.matches("ProductRadius::control()").count() >= 2);
    }
    #[test]
    fn menu_rows_use_the_product_primitives_and_state_semantics() {
        let src = include_str!("bar_menu.rs");
        assert!(src.contains("ProductPalette::panel_solid()"));
        assert!(src.contains("ProductPalette::control_hover()"));
        assert!(src.contains("ProductTextStyle::Label"));
        assert!(src.contains("ProductControlState::Selected"));
        assert!(src.contains("control_accessibility("));
        assert!(src.contains("ProductRadius::control()"));
    }
    #[test]
    fn a_pressed_row_runs_only_when_released_on_it() {
        let mut menu = BarMenu::open(
            Some(E::Clock),
            (30.0, 700.0),
            (916.0, 1042.0),
            Some(&order()),
            false,
            false,
        );
        let top = menu.rect.y + HEADER + HEADER_GAP;
        let row = |index: usize| {
            (
                menu.rect.x + 10.0,
                top + (ROW + ROW_GAP) * index as f32 + 4.0,
            )
        };
        let (x1, y1) = row(1);
        assert_eq!(menu.press(x1, y1), Some(1));
        assert_eq!(menu.pressed, Some(1));
        // Releasing elsewhere cancels without closing.
        assert_eq!(menu.release(menu.rect.x - 5.0, y1), None);
        assert_eq!(menu.pressed, None);
        assert!(menu.items.len() > 1);
        // Releasing on the same row returns its action.
        assert_eq!(menu.press(x1, y1), Some(1));
        assert_eq!(menu.release(x1, y1), Some(menu.items[1].action));
        assert_eq!(menu.pressed, None);
        // The keyboard path does not leave a pressed row behind.
        menu.press(x1, y1);
        menu.move_selection(1);
        assert_eq!(menu.release(x1, y1), None);
    }
    #[test]
    fn every_menu_action_carries_an_existing_tabler_icon() {
        use gnos_icons::{Style, icon as tabler_icon};
        let module = BarMenu::open(
            Some(E::Workspaces),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            false,
            false,
        );
        assert_eq!(module.items[0].icon, "settings");
        assert_eq!(module.items[1].icon, "layout-sidebar");
        assert_eq!(module.items[2].icon, "cards");
        assert_eq!(module.items[3].icon, "x");
        let locked = BarMenu::open(
            Some(E::Clock),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            true,
            false,
        );
        assert_eq!(locked.items[0].icon, "settings");
        assert_eq!(locked.items[1].icon, "layout-sidebar");
        let editing = BarMenu::open(
            Some(E::Clock),
            (100.0, 10.0),
            (1920.0, 1080.0),
            Some(&order()),
            false,
            true,
        );
        assert_eq!(editing.items[0].icon, "check");
        let add = BarMenu::open_add(
            0,
            (10.0, 10.0),
            (1920.0, 1080.0),
            &[BarModule::Notifications, BarModule::Settings],
        )
        .unwrap();
        assert_eq!(add.items[0].icon, "plus");
        for item in module
            .items
            .iter()
            .chain(locked.items.iter())
            .chain(editing.items.iter())
            .chain(add.items.iter())
        {
            assert!(
                tabler_icon(Style::Outline, item.icon).is_some(),
                "{}: icon {} exists",
                item.label,
                item.icon
            );
        }
    }
    #[test]
    fn the_menu_member_reaches_into_the_rail_and_follows_the_extrusion() {
        let viewport = (916.0, 1042.0);
        for side in [
            RailSide::Left,
            RailSide::Right,
            RailSide::Top,
            RailSide::Bottom,
        ] {
            let menu = BarMenu::open_on(
                Some(E::Clock),
                (30.0, 500.0),
                viewport,
                Some(&order()),
                false,
                false,
                side,
            );
            let radius = crate::panel_rail::radius();
            let member = menu.field_member(1.0);
            let left = menu.rect.x - ENVELOPE_PAD;
            let top = menu.rect.y - ENVELOPE_PAD;
            let right = menu.rect.x + menu.rect.width + ENVELOPE_PAD;
            let bottom = menu.rect.y + menu.rect.height + ENVELOPE_PAD;
            assert_eq!(
                member.left,
                left - if side == RailSide::Left { radius } else { 0.0 }
            );
            assert_eq!(
                member.right,
                right + if side == RailSide::Right { radius } else { 0.0 }
            );
            assert_eq!(
                member.top,
                top - if side == RailSide::Top { radius } else { 0.0 }
            );
            assert_eq!(
                member.bottom,
                bottom
                    + if side == RailSide::Bottom {
                        radius
                    } else {
                        0.0
                    }
            );
            assert_eq!(member.radius, radius);
            // At reveal 0 the member sits inside the rail (shifted by the
            // extrusion travel) so the field contour grows outwards.
            let start = menu.field_member(0.0);
            match side {
                RailSide::Left => assert!(start.right < member.right),
                RailSide::Right => assert!(start.left > member.left),
                RailSide::Top => assert!(start.bottom < member.bottom),
                RailSide::Bottom => assert!(start.top > member.top),
            }
        }
    }
}
