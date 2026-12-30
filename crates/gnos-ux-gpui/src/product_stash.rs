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

/// Where the Deck's stash handle stands: a narrow pill just right of the
/// Deck's base, vertically centred on it.
pub fn handle_rect(base: blobin_ui_core::layout::Rect) -> blobin_ui_core::layout::Rect {
    const WIDTH: f32 = 18.0;
    const HEIGHT: f32 = 48.0;
    const GAP: f32 = 8.0;
    blobin_ui_core::layout::Rect::new(
        base.x + base.width + GAP,
        base.y + (base.height - HEIGHT) / 2.0,
        WIDTH,
        HEIGHT,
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
    let start = stashed.len().saturating_sub(STASH_SLICES);
    let slices = stashed[start..]
        .iter()
        .map(|window| slice_colour(&window.class))
        .collect();
    StashHandle {
        count: stashed.len(),
        slices,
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
}
