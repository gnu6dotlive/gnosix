//! ADR-011 / V-006: the Deck's stash.
//!
//! Windows put away in Hyprland's `special:stash` special workspace are
//! observed through the semantic pipeline (`ProductRuntime::
//! stashed_applications`); the Deck paints a handle for them and a press on
//! the handle draws the latest one back onto the active workspace. Putting a
//! running window away is a command of its card's action sheet. The Lua
//! dispatch keeps Gnosix the caller and Hyprland the window manager.

use crate::product_scene::ProductApplicationContent;

/// The special workspace the Deck's stash lives in (the mockup's `STASH`).
pub const STASH_WORKSPACE: &str = "special:stash";

/// How many slices the handle paints before counting the rest.
pub const STASH_SLICES: usize = 5;

/// The palette a slice can take, in the product's tokens (`0xRRGGBB`).
pub const STASH_COLOURS: [u32; 5] = [0xff6a00, 0x8da982, 0x87a0f4, 0xf5a524, 0xf26367];

/// The room the mockup reserves right of the row for the stash handle
/// (32 px + the 18 px group gap), so the visible Deck is centred whole.
pub const HANDLE_RESERVE: f32 = 42.0;

/// Where the Deck's stash handle stands: a narrow pill just right of the
/// Deck's base, vertically centred on it.
pub fn handle_rect(base: blobin_ui_core::layout::Rect) -> blobin_ui_core::layout::Rect {
    // Agnosix M6: a card-sized handle (32 × the card's height) right of the row.
    const WIDTH: f32 = 32.0;
    const GAP: f32 = 16.0;
    let look = crate::deck::current_look();
    // ADR-018: a groove widens the gap between the modules and the cache
    // too; an ordinary group keeps the mockup's space.
    let gap = if look.deck_groups == crate::surface_prefs::DeckGroups::Groove {
        GAP.max(look.group_groove_gap)
    } else {
        GAP
    };
    let height = look.card_h;
    blobin_ui_core::layout::Rect::new(
        base.x + base.width + gap,
        base.y + (base.height - height) / 2.0,
        WIDTH,
        height,
    )
}

pub const DRAWER_WIDTH: f32 = 220.0;
pub const DRAWER_PAD: f32 = 8.0;
pub const DRAWER_ROW: f32 = 30.0;
pub const DRAWER_GAP: f32 = 4.0;

/// One window in the stash drawer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StashEntry {
    pub key: String,
    pub class: String,
    pub title: String,
    pub colour: u32,
}

impl StashEntry {
    /// What the row shows: the window title, or its class when untitled.
    pub fn label(&self) -> &str {
        if self.title.trim().is_empty() {
            &self.class
        } else {
            &self.title
        }
    }
}

/// The drawer's order: the windows as they were put away. New observations
/// append; a window that left the stash is dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StashDrawer {
    order: Vec<String>,
}

impl StashDrawer {
    pub fn sync(&mut self, stashed: &[ProductApplicationContent]) -> Vec<StashEntry> {
        let mut observed: Vec<StashEntry> = stashed
            .iter()
            .map(|window| {
                let key = window
                    .reference
                    .surface_id()
                    .as_bytes()
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                StashEntry {
                    key,
                    class: window.class.clone(),
                    title: window.title.clone(),
                    colour: slice_colour(&window.class),
                }
            })
            .collect();
        let keys: Vec<&str> = observed.iter().map(|entry| entry.key.as_str()).collect();
        self.order.retain(|key| keys.contains(&key.as_str()));
        for entry in &observed {
            if !self.order.contains(&entry.key) {
                self.order.push(entry.key.clone());
            }
        }
        let mut ordered = Vec::with_capacity(observed.len());
        for key in &self.order {
            if let Some(index) = observed.iter().position(|entry| &entry.key == key) {
                ordered.push(observed.remove(index));
            }
        }
        ordered
    }

    pub fn order(&self) -> &[String] {
        &self.order
    }

    /// Move the entry at `from` to `to` (clamped); returns whether the order
    /// changed.
    pub fn move_entry(&mut self, from: usize, to: usize) -> bool {
        if from >= self.order.len() || self.order.is_empty() {
            return false;
        }
        let to = to.min(self.order.len() - 1);
        if from == to {
            return false;
        }
        let key = self.order.remove(from);
        self.order.insert(to, key);
        true
    }
}

/// The drawer's rectangle: above the Deck when it grows up, below it
/// otherwise, its right edge aligned with the handle's.
pub fn drawer_rect(
    base: blobin_ui_core::layout::Rect,
    grows_up: bool,
    count: usize,
) -> blobin_ui_core::layout::Rect {
    let rows = count.max(1) as f32;
    let height = rows * DRAWER_ROW + (rows - 1.0) * DRAWER_GAP + 2.0 * DRAWER_PAD;
    let handle = handle_rect(base);
    let x = (handle.x + handle.width - DRAWER_WIDTH).max(0.0);
    let y = if grows_up {
        (base.y - height - 8.0).max(0.0)
    } else {
        base.y + base.height + 8.0
    };
    blobin_ui_core::layout::Rect::new(x, y, DRAWER_WIDTH, height)
}

pub fn drawer_row_rect(
    drawer: blobin_ui_core::layout::Rect,
    index: usize,
) -> blobin_ui_core::layout::Rect {
    blobin_ui_core::layout::Rect::new(
        drawer.x + DRAWER_PAD,
        drawer.y + DRAWER_PAD + index as f32 * (DRAWER_ROW + DRAWER_GAP),
        (drawer.width - 2.0 * DRAWER_PAD).max(0.0),
        DRAWER_ROW,
    )
}

/// What the handle shows: how many windows are put away and the last five
/// slices' colours.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StashHandle {
    pub count: usize,
    pub slices: Vec<u32>,
}

/// Pure model of the handle out of the observed stash windows.
pub fn handle_model(stashed: &[ProductApplicationContent]) -> StashHandle {
    let entries: Vec<StashEntry> = stashed
        .iter()
        .map(|window| StashEntry {
            key: String::new(),
            class: window.class.clone(),
            title: window.title.clone(),
            colour: slice_colour(&window.class),
        })
        .collect();
    handle_from_entries(&entries)
}

/// The handle out of the drawer's ordered entries (last five slices).
pub fn handle_from_entries(entries: &[StashEntry]) -> StashHandle {
    let start = entries.len().saturating_sub(STASH_SLICES);
    StashHandle {
        count: entries.len(),
        slices: entries[start..].iter().map(|entry| entry.colour).collect(),
    }
}

/// A stable colour per application class (the mockup gives a slice each
/// window's app colour).
pub fn slice_colour(class: &str) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in class.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    STASH_COLOURS[hash as usize % STASH_COLOURS.len()]
}

/// A Lua string literal for arbitrary text.
fn lua_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The Lua that moves the matching running window to `special:stash`,
/// without following it.
pub fn stash_lua(class: &str, title: &str) -> String {
    let class = lua_string(class);
    let title = lua_string(title);
    format!(
        concat!(
            "local cls={class}; local title={title}; local target=nil; ",
            "for _,w in ipairs(hl.get_windows()) do ",
            "local ws=w.workspace; ",
            "local stashed=ws and ws.name==\"{stash}\"; ",
            "if not stashed and w.class==cls and w.title==title then target=w; break end ",
            "end; ",
            "if not target then return \"missing\" end; ",
            "hl.dispatch(hl.dsp.window.move({{ workspace = \"{stash}\", window = target, follow = false }})); ",
            "return \"stashed\""
        ),
        class = class,
        title = title,
        stash = STASH_WORKSPACE,
    )
}

/// The Lua that draws the last stashed window back to the active workspace
/// and gives it the keyboard.
pub fn restore_lua() -> String {
    format!(
        concat!(
            "local ws=hl.get_active_workspace(); local target=nil; ",
            "for _,w in ipairs(hl.get_windows()) do ",
            "local cw=w.workspace; ",
            "if cw and cw.name==\"{stash}\" then target=w end ",
            "end; ",
            "if not target then return \"empty\" end; ",
            "local title=target.title or \"\"; ",
            "hl.dispatch(hl.dsp.window.move({{ workspace = tostring(ws and ws.id or 1), window = target, follow = true }})); ",
            "return \"restored:\"..title"
        ),
        stash = STASH_WORKSPACE,
    )
}

/// The Lua that draws the stashed window matching `class` + `title` back to
/// the active workspace and gives it the keyboard.
pub fn restore_window_lua(class: &str, title: &str) -> String {
    let class = lua_string(class);
    let title = lua_string(title);
    format!(
        concat!(
            "local cls={class}; local title={title}; local target=nil; ",
            "for _,w in ipairs(hl.get_windows()) do ",
            "local cw=w.workspace; ",
            "if cw and cw.name==\"{stash}\" and w.class==cls and (w.title or \"\")==title then target=w; break end ",
            "end; ",
            "if not target then return \"missing\" end; ",
            "local ws=hl.get_active_workspace(); ",
            "local t=target.title or \"\"; ",
            "hl.dispatch(hl.dsp.window.move({{ workspace = tostring(ws and ws.id or 1), window = target, follow = true }})); ",
            "return \"restored:\"..t"
        ),
        class = class,
        title = title,
        stash = STASH_WORKSPACE,
    )
}

fn run_lua(code: &str) -> Result<String, String> {
    let out = std::process::Command::new("hyprctl")
        .args(["repl", code])
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    if !out.status.success() || stdout.starts_with("error:") {
        let said = if stdout.is_empty() { stderr } else { stdout };
        return Err(if said.is_empty() {
            "refused".to_owned()
        } else {
            said
        });
    }
    Ok(stdout)
}

/// Put the running window matching `class` + `title` in the stash.
pub fn stash_window(class: &str, title: &str) -> Result<String, String> {
    run_lua(&stash_lua(class, title))
}

/// Draw the last stashed window back to the active workspace.
pub fn restore_latest() -> Result<String, String> {
    run_lua(&restore_lua())
}

/// Draw the stashed window matching `class` + `title` back.
pub fn restore_window(class: &str, title: &str) -> Result<String, String> {
    run_lua(&restore_window_lua(class, title))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_handle_counts_and_slices_the_stashed_windows() {
        assert_eq!(handle_model(&[]), StashHandle::default());
        let window = |class: &str| ProductApplicationContent {
            reference: gnos_ux_product_intent::ObservedSurfaceReference::new(
                gnosix_desktop_model::SurfaceId::from_bytes([1; 16]),
                gnosix_desktop_model::DesktopContextGeneration(1),
            ),
            workspace: None,
            title: class.to_owned(),
            class: class.to_owned(),
            initial_class: class.to_owned(),
            tags: Vec::new(),
            process_id: 1,
            xwayland: false,
            visibility: gnosix_desktop_model::SurfaceVisibility::Visible,
            focus: gnosix_desktop_model::SurfaceFocus::Unfocused,
            bounds: None,
        };
        let six: Vec<_> = ["a", "b", "c", "d", "e", "f"]
            .iter()
            .map(|class| window(class))
            .collect();
        let handle = handle_model(&six);
        assert_eq!(handle.count, 6);
        assert_eq!(handle.slices.len(), STASH_SLICES, "last five slices only");
        assert_eq!(handle.slices[0], slice_colour("b"));
        assert_eq!(handle.slices[4], slice_colour("f"));
        assert!(STASH_COLOURS.contains(&slice_colour("org.example.App")));
        assert_eq!(slice_colour("same"), slice_colour("same"));
    }

    #[test]
    fn the_lua_scripts_name_the_stash_workspace_and_escape_quotes() {
        let lua = stash_lua("org.example.App", "a \"quoted\" title");
        assert!(lua.contains(r#"local cls="org.example.App";"#));
        assert!(lua.contains(r#"local title="a \"quoted\" title";"#));
        assert!(lua.contains(r#"ws.name=="special:stash""#));
        assert!(lua.contains(r#"workspace = "special:stash", window = target, follow = false"#));
        let restore = restore_lua();
        assert!(restore.contains(r#"cw.name=="special:stash""#));
        assert!(restore.contains("hl.get_active_workspace()"));
        assert!(restore.contains("window = target, follow = true"));
        // Backslashes survive into the Lua literal.
        assert!(stash_lua("a\\b", "t").contains(r#"local cls="a\\b";"#));
    }
    #[test]
    fn the_drawer_keeps_stash_order_and_restores_one_entry() {
        let window = |byte: u8, class: &str, title: &str| ProductApplicationContent {
            reference: gnos_ux_product_intent::ObservedSurfaceReference::new(
                gnosix_desktop_model::SurfaceId::from_bytes([byte; 16]),
                gnosix_desktop_model::DesktopContextGeneration(1),
            ),
            workspace: None,
            title: title.to_owned(),
            class: class.to_owned(),
            initial_class: class.to_owned(),
            tags: Vec::new(),
            process_id: 1,
            xwayland: false,
            visibility: gnosix_desktop_model::SurfaceVisibility::Visible,
            focus: gnosix_desktop_model::SurfaceFocus::Unfocused,
            bounds: None,
        };
        let a = window(1, "a", "Alpha");
        let b = window(2, "b", "");
        let c = window(3, "c", "Gamma");
        let mut drawer = StashDrawer::default();
        let first = drawer.sync(&[a.clone(), b.clone()]);
        assert_eq!(
            first.iter().map(StashEntry::label).collect::<Vec<_>>(),
            ["Alpha", "b"]
        );
        // Observed in another order: the drawer keeps the order they entered.
        let second = drawer.sync(&[b.clone(), a.clone()]);
        assert_eq!(
            second.iter().map(StashEntry::label).collect::<Vec<_>>(),
            ["Alpha", "b"]
        );
        // A new window appends; one that left is dropped.
        let third = drawer.sync(&[c.clone(), a.clone()]);
        assert_eq!(
            third.iter().map(StashEntry::label).collect::<Vec<_>>(),
            ["Alpha", "Gamma"]
        );
        assert_eq!(drawer.order().len(), 2);
        assert_eq!(third[0].colour, slice_colour("a"));
        // Reordering moves the entry and keeps it across the next sync.
        assert!(drawer.move_entry(0, 1));
        assert!(!drawer.move_entry(1, 1));
        assert!(!drawer.move_entry(9, 0));
        let reordered = drawer.sync(&[a.clone(), c.clone()]);
        assert_eq!(
            reordered.iter().map(StashEntry::label).collect::<Vec<_>>(),
            ["Gamma", "Alpha"]
        );

        let base = blobin_ui_core::layout::Rect::new(393.0, 964.0, 180.0, 68.0);
        let drawer_rect = drawer_rect(base, true, 2);
        assert_eq!(drawer_rect.width, DRAWER_WIDTH);
        assert!(drawer_rect.y + drawer_rect.height <= base.y);
        assert_eq!(
            drawer_rect.x + drawer_rect.width,
            handle_rect(base).x + handle_rect(base).width
        );
        let row0 = drawer_row_rect(drawer_rect, 0);
        let row1 = drawer_row_rect(drawer_rect, 1);
        assert_eq!(row1.y - (row0.y + row0.height), DRAWER_GAP);
        assert!(drawer_rect.contains(row0.x, row0.y));

        let lua = restore_window_lua("term", "a \"quoted\" \\ window");
        assert!(lua.contains(r#"local cls="term";"#));
        assert!(lua.contains(r#"local title="a \"quoted\" \\ window";"#));
        assert!(lua.contains(r#"cw.name=="special:stash" and w.class==cls"#));
        assert!(lua.contains("window = target, follow = true"));
    }
}
