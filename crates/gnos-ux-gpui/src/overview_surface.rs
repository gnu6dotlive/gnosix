//! Agnosix M4: the overview (Super+A) and the window switcher (Super+W).
//!
//! Pure models over the observed workspaces and windows. Both are modal over
//! the desk: the overview lays every workspace out with its windows and lets
//! the keyboard move through the items; the switcher lists recent windows
//! (history first), cycles with repeated Super+W / arrows and activates the
//! selected window. Nothing here touches Hyprland: activation is carried out
//! by the scene through its typed workspace/window activation paths.

use crate::product_scene::ProductApplicationContent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverviewWindow {
    pub id: String,
    pub title: String,
    pub class: String,
    pub focused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverviewSpace {
    pub label: String,
    pub active: bool,
    pub windows: Vec<OverviewWindow>,
}

/// One keyboard item in reading order: every workspace header followed by
/// its windows (what the mockup's `[data-ovitem]` list holds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewItem {
    Space(usize),
    Window { space: usize, window: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewKey {
    Next,
    Previous,
    First,
    Last,
    Activate,
    Escape,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverviewAction {
    None,
    Stay,
    Close,
    ActivateSpace(usize),
    ActivateWindow(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview {
    pub spaces: Vec<OverviewSpace>,
    pub selected: usize,
}

fn switch_title(title: &str, class: &str) -> String {
    if title.trim().is_empty() {
        class.to_owned()
    } else {
        title.to_owned()
    }
}

impl Overview {
    /// Build with an explicit window attachment map: each window's
    /// workspace index in `targets` (None = not shown).
    pub fn from_parts(
        targets: &[(String, bool)],
        windows: &[(usize, ProductApplicationContent)],
    ) -> Self {
        let mut spaces: Vec<OverviewSpace> = targets
            .iter()
            .map(|(label, active)| OverviewSpace {
                label: label.clone(),
                active: *active,
                windows: Vec::new(),
            })
            .collect();
        for (space, window) in windows {
            let Some(target) = spaces.get_mut(*space) else {
                continue;
            };
            if crate::reference_bar::workspace_window_is_ignored(window) {
                continue;
            }
            target.windows.push(OverviewWindow {
                id: format!("{:02x?}", window.reference.surface_id().as_bytes()),
                title: switch_title(&window.title, &window.class),
                class: window.class.clone(),
                focused: window.focus == gnosix_desktop_model::SurfaceFocus::Focused,
            });
        }
        let mut overview = Self {
            spaces,
            selected: 0,
        };
        overview.selected = overview.initial_selection();
        overview
    }

    /// The flattened keyboard items, in reading order.
    pub fn items(&self) -> Vec<OverviewItem> {
        let mut out = Vec::new();
        for (s, space) in self.spaces.iter().enumerate() {
            out.push(OverviewItem::Space(s));
            for w in 0..space.windows.len() {
                out.push(OverviewItem::Window {
                    space: s,
                    window: w,
                });
            }
        }
        out
    }

    /// The initial focus: the active space's first window, else its header,
    /// else the first item (the mockup's `.ovws.active .ovwin || .ovhead`).
    pub fn initial_selection(&self) -> usize {
        let items = self.items();
        let active_space = self.spaces.iter().position(|s| s.active);
        if let Some(space) = active_space {
            if let Some(index) = items.iter().position(
                |item| matches!(item, OverviewItem::Window { space: s, .. } if *s == space),
            ) {
                return index;
            }
            if let Some(index) = items
                .iter()
                .position(|item| *item == OverviewItem::Space(space))
            {
                return index;
            }
        }
        0
    }

    pub fn selected_item(&self) -> Option<OverviewItem> {
        self.items().get(self.selected).copied()
    }

    pub fn key(&mut self, key: OverviewKey) -> OverviewAction {
        let items = self.items();
        if items.is_empty() {
            return match key {
                OverviewKey::Escape => OverviewAction::Close,
                _ => OverviewAction::None,
            };
        }
        match key {
            OverviewKey::Next => {
                self.selected = (self.selected + 1).min(items.len() - 1);
                OverviewAction::Stay
            }
            OverviewKey::Previous => {
                self.selected = self.selected.saturating_sub(1);
                OverviewAction::Stay
            }
            OverviewKey::First => {
                self.selected = 0;
                OverviewAction::Stay
            }
            OverviewKey::Last => {
                self.selected = items.len() - 1;
                OverviewAction::Stay
            }
            OverviewKey::Activate => match items[self.selected] {
                OverviewItem::Space(space) => {
                    if self.spaces[space].active {
                        OverviewAction::Stay
                    } else {
                        OverviewAction::ActivateSpace(space)
                    }
                }
                OverviewItem::Window { space, window } => {
                    OverviewAction::ActivateWindow(self.spaces[space].windows[window].id.clone())
                }
            },
            OverviewKey::Escape => OverviewAction::Close,
        }
    }

    /// Select an item directly (pointer click / initial focus).
    pub fn select(&mut self, item: OverviewItem) -> bool {
        if let Some(index) = self.items().iter().position(|entry| *entry == item) {
            self.selected = index;
            true
        } else {
            false
        }
    }
}

/// One entry of the window switcher (recent windows, history first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitcherEntry {
    pub id: String,
    pub title: String,
    pub class: String,
    pub workspace: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switcher {
    pub entries: Vec<SwitcherEntry>,
    pub selected: usize,
}

impl Switcher {
    /// Build from windows in history order then remaining open windows
    /// (deduplicated), ignoring the cache (`special:stash`). The initial
    /// selection is the second entry when there are several (mockup
    /// `swSel = swList.length > 1 ? 1 : 0`).
    pub fn build(
        history: &[String],
        windows: &[ProductApplicationContent],
        workspace_label: impl Fn(&ProductApplicationContent) -> Option<String>,
    ) -> Self {
        let mut entries = Vec::new();
        let id_of =
            |w: &ProductApplicationContent| format!("{:02x?}", w.reference.surface_id().as_bytes());
        for window in windows {
            if crate::reference_bar::workspace_window_is_ignored(window) {
                continue;
            }
            if workspace_label(window).as_deref() == Some(crate::product_stash::STASH_WORKSPACE) {
                continue;
            }
            let id = id_of(window);
            if entries.iter().any(|e: &SwitcherEntry| e.id == id) {
                continue;
            }
            entries.push(SwitcherEntry {
                id,
                title: switch_title(&window.title, &window.class),
                class: window.class.clone(),
                workspace: workspace_label(window),
            });
        }
        entries.sort_by_key(|entry| {
            history
                .iter()
                .position(|h| h == &entry.id)
                .unwrap_or(usize::MAX)
        });
        let selected = if entries.len() > 1 { 1 } else { 0 };
        Self { entries, selected }
    }

    pub fn selected_entry(&self) -> Option<&SwitcherEntry> {
        self.entries.get(self.selected)
    }

    pub fn move_selection(&mut self, delta: i32) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        let len = self.entries.len() as i32;
        self.selected = ((self.selected as i32 + delta).rem_euclid(len)) as usize;
        true
    }

    /// Enter/Space or a click: the selected window's id.
    pub fn activate(&mut self) -> Option<String> {
        self.selected_entry().map(|e| e.id.clone())
    }

    /// Select an entry directly (pointer click).
    pub fn select(&mut self, index: usize) -> bool {
        if index < self.entries.len() {
            self.selected = index;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gnos_ux_product_intent::ObservedSurfaceReference;
    use gnosix_desktop_model::{
        DesktopContextGeneration, SurfaceFocus, SurfaceId, SurfaceVisibility,
    };

    fn window(byte: u8, class: &str, title: &str, focused: bool) -> ProductApplicationContent {
        ProductApplicationContent {
            bounds: None,
            reference: ObservedSurfaceReference::new(
                SurfaceId::from_bytes([byte; 16]),
                DesktopContextGeneration(1),
            ),
            workspace: None,
            title: title.to_owned(),
            class: class.to_owned(),
            initial_class: class.to_owned(),
            tags: Vec::new(),
            process_id: 100 + u32::from(byte),
            xwayland: false,
            visibility: SurfaceVisibility::Visible,
            focus: if focused {
                SurfaceFocus::Focused
            } else {
                SurfaceFocus::Unfocused
            },
        }
    }

    #[test]
    fn the_overview_lists_spaces_and_windows_and_focuses_the_active_space() {
        let targets = vec![
            ("1".to_owned(), false),
            ("2".to_owned(), true),
            ("special:scratch".to_owned(), false),
        ];
        let windows = vec![
            (0, window(1, "alpha", "Alpha window", false)),
            (1, window(2, "beta", "", false)),
            (1, window(3, "gamma", "Gamma window", true)),
            (9, window(4, "orphan", "Orphan", false)),
        ];
        let overview = Overview::from_parts(&targets, &windows);
        assert_eq!(overview.spaces.len(), 3);
        assert_eq!(overview.spaces[0].windows.len(), 1);
        assert_eq!(overview.spaces[1].windows.len(), 2);
        assert!(overview.spaces[2].windows.is_empty());
        // The active space is 2; its first window is focused initially.
        let items = overview.items();
        assert_eq!(overview.selected, 3, "items: space0, win, space1, win...");
        assert!(matches!(
            items[overview.selected],
            OverviewItem::Window {
                space: 1,
                window: 0
            }
        ));
        // Empty title falls back to the class.
        assert_eq!(overview.spaces[1].windows[0].title, "beta");
    }

    #[test]
    fn overview_navigation_clamps_activates_and_escapes() {
        let targets = vec![("1".to_owned(), true), ("2".to_owned(), false)];
        let windows = vec![
            (0, window(1, "alpha", "A", true)),
            (1, window(2, "beta", "B", false)),
        ];
        let mut overview = Overview::from_parts(&targets, &windows);
        assert_eq!(overview.selected, 1); // first window of active space
        assert_eq!(overview.key(OverviewKey::Previous), OverviewAction::Stay);
        assert!(matches!(
            overview.selected_item(),
            Some(OverviewItem::Space(0))
        ));
        assert_eq!(overview.key(OverviewKey::Previous), OverviewAction::Stay);
        assert_eq!(overview.selected, 0);
        assert_eq!(
            overview.key(OverviewKey::Activate),
            OverviewAction::Stay,
            "activating the already active space does nothing"
        );
        overview
            .select(OverviewItem::Space(1))
            .then_some(())
            .unwrap();
        assert_eq!(
            overview.key(OverviewKey::Activate),
            OverviewAction::ActivateSpace(1)
        );
        overview
            .select(OverviewItem::Window {
                space: 1,
                window: 0,
            })
            .then_some(())
            .unwrap();
        let action = overview.key(OverviewKey::Activate);
        assert!(
            matches!(action, OverviewAction::ActivateWindow(ref id) if id == &format!("{:02x?}", [2u8; 16]))
        );
        assert_eq!(overview.key(OverviewKey::Last), OverviewAction::Stay);
        assert_eq!(overview.selected, overview.items().len() - 1);
        assert_eq!(overview.key(OverviewKey::First), OverviewAction::Stay);
        assert_eq!(overview.selected, 0);
        assert_eq!(overview.key(OverviewKey::Escape), OverviewAction::Close);
    }

    #[test]
    fn the_switcher_starts_on_the_second_entry_cycles_and_never_lists_the_cache() {
        let windows = vec![
            window(1, "alpha", "A", true),
            window(2, "beta", "B", false),
            window(3, "stash", "Stashed", false),
        ];
        let mut switcher = Switcher::build(&[], &windows, |w| {
            if w.class == "stash" {
                Some(crate::product_stash::STASH_WORKSPACE.to_owned())
            } else {
                Some("1".to_owned())
            }
        });
        assert_eq!(switcher.entries.len(), 2, "stashed window excluded");
        assert_eq!(switcher.selected, 1, "starts on the second entry");
        assert!(switcher.move_selection(1));
        assert_eq!(switcher.selected, 0, "cycles around");
        assert!(switcher.move_selection(-1));
        assert_eq!(switcher.selected, 1);
        let id = switcher.activate().expect("selected window");
        assert_eq!(id, format!("{:02x?}", [2u8; 16]));
        // History reorders entries before the remaining windows.
        let mut ordered = Switcher::build(
            &[format!("{:02x?}", [2u8; 16]), format!("{:02x?}", [1u8; 16])],
            &[window(1, "alpha", "A", true), window(2, "beta", "B", false)],
            |_| Some("1".to_owned()),
        );
        assert_eq!(ordered.entries[0].title, "B");
        assert_eq!(ordered.selected, 1);
        assert!(ordered.entries[1].title == "A");
    }
}
