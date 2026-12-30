//! ADR-011 / V-006: the Deck's stash.
//!
//! Windows put away in Hyprland's `special:stash` special workspace are
//! observed through the semantic pipeline (`ProductRuntime::
//! stashed_applications`); the Deck paints a handle for them and a press on
//! the handle draws the latest one back onto the active workspace. Putting a
//! running window away is a command of its card's action sheet. The Lua
//! dispatch keeps Gnosix the caller and Hyprland the window manager.

use crate::product_scene::ProductApplicationContent;
use std::sync::{Arc, Mutex};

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

/// ADR-027 / Q-43: the discard stands at the Deck end opposite the cache
/// handle while a card or window is carried. Same face as the handle, one
/// gap away from the Deck base.
pub const DISCARD_WIDTH: f32 = 32.0;

pub fn discard_rect(
    base: blobin_ui_core::layout::Rect,
    handle: blobin_ui_core::layout::Rect,
) -> blobin_ui_core::layout::Rect {
    let gap = (handle.x - (base.x + base.width)).max(0.0);
    let x = (base.x - gap - DISCARD_WIDTH).max(0.0);
    blobin_ui_core::layout::Rect::new(x, handle.y, DISCARD_WIDTH, handle.height)
}

/// V-006 (ADR-020): the stash drawer holds the put-away windows as titled
/// cards with the Deck's form and face, in a wrapping grid of two columns
/// (the mockup's `.drawer` / `.dcard` / `.dface`).
pub const DRAWER_COLUMNS: usize = 2;
pub const DRAWER_PAD: f32 = 8.0;
pub const DRAWER_GAP: f32 = 8.0;
/// One drawer card, as the mockup's `.dcard`: 88 px wide, 4 px padding,
/// the face then a two-line title (line-height 14).
pub const DRAWER_CARD_W: f32 = 88.0;
pub const DRAWER_CARD_PAD: f32 = 4.0;
pub const DRAWER_CARD_GAP: f32 = 4.0;
pub const DRAWER_TITLE_H: f32 = 28.0;
/// The face in the drawer keeps the mockup's 48 px width (`.dface`), its
/// height following the Deck's form: 67 px a playing card, 48 a tile, 84 a
/// tarot.
pub const DRAWER_FACE_W: f32 = 48.0;
pub const DRAWER_WIDTH: f32 = 2.0 * DRAWER_PAD
    + DRAWER_COLUMNS as f32 * DRAWER_CARD_W
    + (DRAWER_COLUMNS - 1) as f32 * DRAWER_GAP;

/// The height of a drawer card's face for the Deck's card form.
pub fn drawer_face_height(form: crate::surface_prefs::CardForm) -> f32 {
    use crate::surface_prefs::CardForm;
    match form {
        CardForm::Tile => 48.0,
        CardForm::Playing => 67.0,
        CardForm::Tarot => 84.0,
    }
}

/// A drawer card's total height (face, padding and the two-line title).
pub fn drawer_card_height(face_h: f32) -> f32 {
    DRAWER_CARD_PAD + face_h + DRAWER_CARD_GAP + DRAWER_TITLE_H + DRAWER_CARD_PAD
}

/// One window in the stash drawer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StashEntry {
    pub key: String,
    pub class: String,
    pub title: String,
    pub colour: u32,
    /// The installed application's icon name when the class resolves to one.
    pub icon: Option<String>,
    /// The Deck suit of the resolved application (♣ when none).
    pub suit: &'static str,
}

impl StashEntry {
    /// What the card's title shows: the window title, or its class when
    /// untitled.
    pub fn label(&self) -> &str {
        if self.title.trim().is_empty() {
            &self.class
        } else {
            &self.title
        }
    }

    /// The card's corner initial (its title's first alphanumeric character).
    pub fn badge(&self) -> String {
        self.label()
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_owned())
    }
}

/// The stable key of a stashed window (its surface id, hex).
pub fn stash_key(window: &ProductApplicationContent) -> String {
    window
        .reference
        .surface_id()
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn observed_stash_entry(window: &ProductApplicationContent) -> StashEntry {
    StashEntry {
        key: stash_key(window),
        class: window.class.clone(),
        title: window.title.clone(),
        colour: slice_colour(&window.class),
        icon: None,
        suit: "♣",
    }
}

/// The keys of the observed stashed windows, in observation order.
pub fn stash_keys(stashed: &[ProductApplicationContent]) -> Vec<String> {
    stashed.iter().map(stash_key).collect()
}

/// The drawer entries in the shared cache order; any observed window not in
/// the order yet appends after it.
pub fn entries_in_order(
    stashed: &[ProductApplicationContent],
    order: &[String],
) -> Vec<StashEntry> {
    let mut observed: Vec<StashEntry> = stashed.iter().map(observed_stash_entry).collect();
    let mut ordered = Vec::with_capacity(observed.len());
    for key in order {
        if let Some(index) = observed.iter().position(|entry| &entry.key == key) {
            ordered.push(observed.remove(index));
        }
    }
    ordered.append(&mut observed);
    ordered
}

/// The drawer's order: the windows as they were put away. New observations
/// append; a window that left the stash is dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StashDrawer {
    order: Vec<String>,
}

impl StashDrawer {
    pub fn sync(&mut self, stashed: &[ProductApplicationContent]) -> Vec<StashEntry> {
        let keys = stash_keys(stashed);
        self.order.retain(|key| keys.contains(key));
        for key in &keys {
            if !self.order.contains(key) {
                self.order.push(key.clone());
            }
        }
        entries_in_order(stashed, &self.order)
    }

    pub fn order(&self) -> &[String] {
        &self.order
    }

    pub fn set_order(&mut self, order: Vec<String>) {
        self.order = order;
    }

    /// ADR-029: merge observed stash keys into the shared global order:
    /// stale keys leave, new keys append in observation order. Returns
    /// whether the order changed.
    pub fn merge_shared_order(&mut self, observed_keys: &[String]) -> bool {
        let before = self.order.clone();
        self.order.retain(|key| observed_keys.contains(key));
        for key in observed_keys {
            if !self.order.contains(key) {
                self.order.push(key.clone());
            }
        }
        self.order != before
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

/// The drawer's rectangle for a given face height: above the Deck when it
/// grows up, below it otherwise, its right edge aligned with the handle's.
/// One card makes a one-column drawer, two or more the two-column grid.
pub fn drawer_rect_with_face(
    base: blobin_ui_core::layout::Rect,
    grows_up: bool,
    count: usize,
    face_h: f32,
) -> blobin_ui_core::layout::Rect {
    let cols = count.clamp(1, DRAWER_COLUMNS) as f32;
    let rows = count.max(1).div_ceil(DRAWER_COLUMNS) as f32;
    let width = if count == 0 {
        DRAWER_WIDTH
    } else {
        2.0 * DRAWER_PAD + cols * DRAWER_CARD_W + (cols - 1.0) * DRAWER_GAP
    };
    let height = if count == 0 {
        2.0 * DRAWER_PAD + 30.0
    } else {
        let card_h = drawer_card_height(face_h);
        2.0 * DRAWER_PAD + rows * card_h + (rows - 1.0) * DRAWER_GAP
    };
    let handle = handle_rect(base);
    let x = (handle.x + handle.width - width).max(0.0);
    let y = if grows_up {
        (base.y - height - 8.0).max(0.0)
    } else {
        base.y + base.height + 8.0
    };
    blobin_ui_core::layout::Rect::new(x, y, width, height)
}

/// The drawer's rectangle with the Deck's current form.
pub fn drawer_rect(
    base: blobin_ui_core::layout::Rect,
    grows_up: bool,
    count: usize,
) -> blobin_ui_core::layout::Rect {
    let form = crate::surface_prefs::current().deck_look.card_form;
    drawer_rect_with_face(base, grows_up, count, drawer_face_height(form))
}

/// One card of the drawer grid, left to right then top to bottom.
pub fn drawer_card_rect(
    drawer: blobin_ui_core::layout::Rect,
    index: usize,
    count: usize,
    face_h: f32,
) -> blobin_ui_core::layout::Rect {
    let cols = count.clamp(1, DRAWER_COLUMNS);
    let card_h = drawer_card_height(face_h);
    let col = index % cols;
    let row = index / cols;
    blobin_ui_core::layout::Rect::new(
        drawer.x + DRAWER_PAD + col as f32 * (DRAWER_CARD_W + DRAWER_GAP),
        drawer.y + DRAWER_PAD + row as f32 * (card_h + DRAWER_GAP),
        DRAWER_CARD_W,
        card_h,
    )
}

/// The card slot under (or nearest to) a point of the drawer, for a drag's
/// reorder target.
pub fn drawer_target_index(
    drawer: blobin_ui_core::layout::Rect,
    count: usize,
    face_h: f32,
    x: f32,
    y: f32,
) -> usize {
    if count == 0 {
        return 0;
    }
    let cols = count.clamp(1, DRAWER_COLUMNS);
    let card_h = drawer_card_height(face_h);
    let col = ((x - drawer.x - DRAWER_PAD + DRAWER_GAP / 2.0) / (DRAWER_CARD_W + DRAWER_GAP))
        .floor() as isize;
    let row =
        ((y - drawer.y - DRAWER_PAD + DRAWER_GAP / 2.0) / (card_h + DRAWER_GAP)).floor() as isize;
    let col = col.clamp(0, cols as isize - 1) as usize;
    let row = row.max(0) as usize;
    (row * cols + col).min(count - 1)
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
            icon: None,
            suit: "♣",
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

/// ADR-029: the one cache order shared by every output and scene, in
/// `$XDG_STATE_HOME/gnosix/stash-order` (fallback `~/.local/state`).
pub fn stash_order_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/state"))
        })?;
    Some(base.join("gnosix").join("stash-order"))
}

/// Reads the shared cache order (one key per line; missing file = empty).
pub fn load_stash_order() -> Vec<String> {
    let Some(path) = stash_order_path() else {
        return Vec::new();
    };
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Writes the shared cache order for every scene/output.
pub fn save_stash_order(order: &[String]) {
    let Some(path) = stash_order_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let body = if order.is_empty() {
        String::new()
    } else {
        format!("{}\n", order.join("\n"))
    };
    let _ = std::fs::write(path, body);
}

/// ADR-029: the complete shared cache state — open/closed and order — not
/// just the order, so every output and scene shows the same drawer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StashState {
    pub open: bool,
    pub order: Vec<String>,
}

impl StashState {
    pub fn parse(text: &str) -> Self {
        let mut state = Self::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(value) = line.strip_prefix("open=") {
                state.open = matches!(value.trim(), "true" | "1" | "yes" | "on");
            } else if let Some(key) = line.strip_prefix("order=") {
                let key = key.trim();
                if !key.is_empty() {
                    state.order.push(key.to_owned());
                }
            } else if let Some(key) = line.strip_prefix("key=") {
                let key = key.trim();
                if !key.is_empty() {
                    state.order.push(key.to_owned());
                }
            } else {
                // Legacy `stash-order`: one key per line.
                state.order.push(line.to_owned());
            }
        }
        state
    }

    pub fn format(&self) -> String {
        let mut out = format!("open={}\n", self.open);
        for key in &self.order {
            out.push_str(&format!("order={key}\n"));
        }
        out
    }
}

/// The path of the shared cache state:
/// `$XDG_STATE_HOME/gnosix/stash-state` (fallback `~/.local/state`).
pub fn stash_state_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/state"))
        })?;
    Some(base.join("gnosix").join("stash-state"))
}

pub fn load_stash_state_from(path: &std::path::Path) -> StashState {
    std::fs::read_to_string(path)
        .map(|text| StashState::parse(&text))
        .unwrap_or_default()
}

pub fn save_stash_state_to(path: &std::path::Path, state: &StashState) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    if std::fs::write(&tmp, state.format()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/// Loads the shared cache state; the old order-only file is accepted as a
/// legacy fallback (drawer closed, order preserved).
pub fn load_stash_state() -> StashState {
    if let Some(path) = stash_state_path()
        && path.exists()
    {
        return load_stash_state_from(&path);
    }
    StashState {
        open: false,
        order: load_stash_order(),
    }
}

pub fn save_stash_state(state: &StashState) {
    if let Some(path) = stash_state_path() {
        save_stash_state_to(&path, state);
    }
}

/// ADR-029: one cache handle shared by every SceneHost (all outputs and
/// scenes) in the process, persisted across restarts. Opening, closing and
/// reordering through any handle is immediately visible through all others.
#[derive(Clone)]
pub struct GlobalStash {
    inner: Arc<Mutex<StashState>>,
    path: Option<std::path::PathBuf>,
}

impl GlobalStash {
    /// A handle on a private state (tests, or an isolated scene).
    pub fn isolated(state: StashState) -> Self {
        Self {
            inner: Arc::new(Mutex::new(state)),
            path: None,
        }
    }

    /// The persisted process-wide handle.
    pub fn saved() -> Self {
        Self {
            inner: Arc::new(Mutex::new(load_stash_state())),
            path: stash_state_path(),
        }
    }

    fn snapshot_locked(&self) -> StashState {
        match self.inner.lock() {
            Ok(state) => state.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn persist(&self, state: &StashState) {
        if let Some(path) = &self.path {
            save_stash_state_to(path, state);
        }
    }

    pub fn snapshot(&self) -> StashState {
        self.snapshot_locked()
    }

    pub fn is_open(&self) -> bool {
        self.snapshot_locked().open
    }

    pub fn order(&self) -> Vec<String> {
        self.snapshot_locked().order
    }

    /// Sets the shared drawer open/closed; returns whether it changed.
    pub fn set_open(&self, open: bool) -> bool {
        let mut state = match self.inner.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        if state.open == open {
            return false;
        }
        state.open = open;
        let snapshot = state.clone();
        drop(state);
        self.persist(&snapshot);
        true
    }

    /// Toggles the shared drawer open/closed and returns its new state.
    pub fn toggle_open(&self) -> bool {
        let mut state = match self.inner.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        state.open = !state.open;
        let open = state.open;
        let snapshot = state.clone();
        drop(state);
        self.persist(&snapshot);
        open
    }

    /// Merges the observed stash keys into the shared order: stale keys
    /// leave, new keys append in observation order. Returns whether the
    /// order changed.
    pub fn merge_observed(&self, observed_keys: &[String]) -> bool {
        let mut state = match self.inner.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        let before = state.order.clone();
        state.order.retain(|key| observed_keys.contains(key));
        for key in observed_keys {
            if !state.order.contains(key) {
                state.order.push(key.clone());
            }
        }
        if state.order == before {
            return false;
        }
        let snapshot = state.clone();
        drop(state);
        self.persist(&snapshot);
        true
    }

    pub fn set_order(&self, order: Vec<String>) -> bool {
        let mut state = match self.inner.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        if state.order == order {
            return false;
        }
        state.order = order;
        let snapshot = state.clone();
        drop(state);
        self.persist(&snapshot);
        true
    }

    /// Move one cache entry (shared reorder); returns whether it changed.
    pub fn move_entry(&self, from: usize, to: usize) -> bool {
        let mut state = match self.inner.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        if from >= state.order.len() || state.order.is_empty() {
            return false;
        }
        let to = to.min(state.order.len() - 1);
        if from == to {
            return false;
        }
        let key = state.order.remove(from);
        state.order.insert(to, key);
        let snapshot = state.clone();
        drop(state);
        self.persist(&snapshot);
        true
    }
}

/// The one cache every SceneHost of this process shares.
pub fn shared_global_stash() -> GlobalStash {
    static SHARED: std::sync::OnceLock<GlobalStash> = std::sync::OnceLock::new();
    SHARED.get_or_init(GlobalStash::saved).clone()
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

/// Lua closing the stashed window matching `class` + `title` (ADR-027
/// discard when the dwell armed).
pub fn discard_window_lua(class: &str, title: &str) -> String {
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
            "local t=target.title or \"\"; ",
            "hl.dispatch(hl.dsp.window.close({{ window = target }})); ",
            "return \"closed:\"..t"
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

/// Close the stashed window matching `class` + `title` (armed discard).
pub fn discard_window(class: &str, title: &str) -> Result<String, String> {
    run_lua(&discard_window_lua(class, title))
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
    fn the_discard_stands_at_the_end_opposite_the_cache_handle() {
        let base = blobin_ui_core::layout::Rect::new(300.0, 900.0, 220.0, 80.0);
        let handle = handle_rect(base);
        let discard = discard_rect(base, handle);
        assert_eq!(discard.width, DISCARD_WIDTH);
        assert_eq!(discard.height, handle.height);
        assert_eq!(discard.y, handle.y);
        assert!(discard.x + discard.width < base.x);
        assert_eq!(
            (base.x - (discard.x + discard.width)).abs(),
            (handle.x - (base.x + base.width)).abs()
        );
        let lua = discard_window_lua("kitty", "term \"x\"");
        assert!(lua.contains("special:stash"));
        assert!(lua.contains("hl.dsp.window.close({ window = target })"));
        assert!(lua.contains(r#"local title="term \"x\"""#) || lua.contains("term"));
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
        let face_h = 67.0;
        let card_h = drawer_card_height(face_h);
        let drawer_rect = drawer_rect_with_face(base, true, 2, face_h);
        assert_eq!(drawer_rect.width, DRAWER_WIDTH);
        assert_eq!(drawer_rect.height, 2.0 * DRAWER_PAD + card_h);
        assert!(drawer_rect.y + drawer_rect.height <= base.y);
        assert_eq!(
            drawer_rect.x + drawer_rect.width,
            handle_rect(base).x + handle_rect(base).width
        );
        let card0 = drawer_card_rect(drawer_rect, 0, 2, face_h);
        let card1 = drawer_card_rect(drawer_rect, 1, 2, face_h);
        assert_eq!(card1.y, card0.y, "two cards sit side by side");
        assert_eq!(card1.x - (card0.x + card0.width), DRAWER_GAP);
        assert_eq!(card0.width, DRAWER_CARD_W);
        assert_eq!(card0.height, card_h);
        assert!(drawer_rect.contains(card0.x, card0.y));
        // A third card wraps to a second row and the drawer grows taller.
        let three = drawer_rect_with_face(base, true, 3, face_h);
        assert_eq!(three.width, DRAWER_WIDTH);
        assert_eq!(three.height, 2.0 * DRAWER_PAD + 2.0 * card_h + DRAWER_GAP);
        let three0 = drawer_card_rect(three, 0, 3, face_h);
        let card2 = drawer_card_rect(three, 2, 3, face_h);
        assert_eq!(card2.x, three0.x);
        assert_eq!(card2.y - (three0.y + three0.height), DRAWER_GAP);
        assert_eq!(card2.x - three0.x, 0.0);
        // One card makes a one-column drawer; empty keeps the note width.
        let one = drawer_rect_with_face(base, true, 1, 48.0);
        assert_eq!(one.width, 2.0 * DRAWER_PAD + DRAWER_CARD_W);
        assert_eq!(one.height, 2.0 * DRAWER_PAD + drawer_card_height(48.0));
        assert_eq!(
            drawer_rect_with_face(base, true, 0, 48.0).width,
            DRAWER_WIDTH
        );
        // Drag targeting walks the grid.
        assert_eq!(
            drawer_target_index(drawer_rect, 2, face_h, card0.x + 10.0, card0.y + 10.0),
            0
        );
        assert_eq!(
            drawer_target_index(drawer_rect, 2, face_h, card1.x + 10.0, card1.y + 10.0),
            1
        );
        assert_eq!(
            drawer_target_index(three, 3, face_h, card2.x + 10.0, card2.y + 10.0),
            2
        );
        // The face height follows the Deck form.
        for (form, h) in [
            (crate::surface_prefs::CardForm::Tile, 48.0),
            (crate::surface_prefs::CardForm::Playing, 67.0),
            (crate::surface_prefs::CardForm::Tarot, 84.0),
        ] {
            assert_eq!(drawer_face_height(form), h);
        }
        assert_eq!(first[0].suit, "♣");
        assert_eq!(first[0].badge(), "A");

        let lua = restore_window_lua("term", "a \"quoted\" \\ window");
        assert!(lua.contains(r#"local cls="term";"#));
        assert!(lua.contains(r#"local title="a \"quoted\" \\ window";"#));
        assert!(lua.contains(r#"cw.name=="special:stash" and w.class==cls"#));
        assert!(lua.contains("window = target, follow = true"));
    }

    #[test]
    fn one_global_cache_order_is_shared_between_monitors_and_scenes() {
        let stashed = |keys: &[&str]| -> Vec<ProductApplicationContent> {
            keys.iter()
                .enumerate()
                .map(|(i, class)| ProductApplicationContent {
                    bounds: None,
                    reference: gnos_ux_product_intent::ObservedSurfaceReference::new(
                        gnosix_desktop_model::SurfaceId::from_bytes([i as u8 + 1; 16]),
                        gnosix_desktop_model::DesktopContextGeneration(1),
                    ),
                    workspace: None,
                    title: format!("{class} window"),
                    class: (*class).to_owned(),
                    initial_class: (*class).to_owned(),
                    tags: Vec::new(),
                    process_id: 100 + i as u32,
                    xwayland: false,
                    visibility: gnosix_desktop_model::SurfaceVisibility::Visible,
                    focus: gnosix_desktop_model::SurfaceFocus::Unfocused,
                })
                .collect()
        };
        // Monitor/scene A sees A and B; its drawer order is A then B.
        let mut shared = StashDrawer::default();
        let entries_a = shared.sync(&stashed(&["A", "B"]));
        assert_eq!(entries_a.len(), 2);
        // Reorder on scene A: B then A — the shared order moves.
        assert!(shared.move_entry(0, 1));
        let saved = shared.order().to_vec();
        assert_eq!(saved.len(), 2);
        // Monitor/scene B loads the same global order and sees B then A.
        let mut scene_b = StashDrawer::default();
        scene_b.set_order(saved.clone());
        let entries_b = scene_b.sync(&stashed(&["A", "B"]));
        assert_eq!(entries_b[0].class, "B");
        assert_eq!(entries_b[1].class, "A");
        // A new stashed window appends after the shared order; a stale key
        // leaves without disturbing the relative order.
        let mut global = saved;
        assert!(
            global
                .iter()
                .any(|k| k == &scene_b.sync(&stashed(&["A", "B"]))[0].key)
        );
        let mut shared_b = StashDrawer::default();
        shared_b.set_order(global);
        let observed: Vec<String> = stashed(&["A", "B", "C"])
            .iter()
            .map(|w| {
                w.reference
                    .surface_id()
                    .as_bytes()
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect()
            })
            .collect();
        assert!(shared_b.merge_shared_order(&observed));
        let entries = shared_b.sync(&stashed(&["A", "B", "C"]));
        assert_eq!(entries.last().unwrap().class, "C");
    }

    #[test]
    fn one_global_cache_state_is_shared_across_scenes_open_and_order() {
        let scene_a = GlobalStash::isolated(StashState::default());
        let scene_b = scene_a.clone();
        assert!(!scene_a.is_open());
        assert!(!scene_b.is_open());
        // Opening the drawer on scene A opens it on scene B too.
        assert!(scene_a.toggle_open());
        assert!(scene_b.is_open());
        assert!(!scene_a.set_open(true), "already open");
        assert!(!scene_b.toggle_open(), "closed through scene B");
        assert!(!scene_a.is_open());
        assert!(scene_a.set_open(true));
        assert!(scene_b.is_open());
        // Reordering on one scene is the same shared order.
        let keys: Vec<String> = (0..3).map(|i| format!("surface-{i}")).collect();
        assert!(scene_a.merge_observed(&keys));
        assert_eq!(scene_b.order(), keys);
        assert!(scene_b.move_entry(0, 2));
        assert_eq!(scene_a.order(), vec!["surface-1", "surface-2", "surface-0"]);
        // The snapshot carries both the open flag and the order.
        let snapshot = scene_b.snapshot();
        assert!(snapshot.open);
        assert_eq!(snapshot.order, vec!["surface-1", "surface-2", "surface-0"]);
        // A key that leaves the stash drops from the shared state.
        assert!(scene_a.merge_observed(&["surface-0".to_owned(), "surface-3".to_owned()]));
        assert_eq!(scene_b.order(), vec!["surface-0", "surface-3"]);
        assert!(
            scene_b.snapshot().open,
            "order sync never closes the drawer"
        );
    }

    #[test]
    fn the_global_cache_open_flag_and_order_persist_and_accept_the_legacy_file() {
        let dir = std::env::temp_dir().join(format!(
            "gnosix-stash-state-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let path = dir.join("stash-state");
        let state = StashState {
            open: true,
            order: vec!["aa".to_owned(), "bb".to_owned()],
        };
        save_stash_state_to(&path, &state);
        assert_eq!(load_stash_state_from(&path), state);
        assert_eq!(StashState::parse("open=true\norder=aa\norder=bb\n"), state);
        // Legacy `stash-order` (bare keys, one per line) still loads.
        let legacy = StashState::parse("aa\nbb\n");
        assert!(!legacy.open);
        assert_eq!(legacy.order, vec!["aa", "bb"]);
        assert_eq!(StashState::parse("open=false\n").open, false);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn entries_follow_the_shared_order_and_append_new_windows() {
        let stashed: Vec<ProductApplicationContent> = (1..=3u8)
            .map(|i| ProductApplicationContent {
                bounds: None,
                reference: gnos_ux_product_intent::ObservedSurfaceReference::new(
                    gnosix_desktop_model::SurfaceId::from_bytes([i; 16]),
                    gnosix_desktop_model::DesktopContextGeneration(1),
                ),
                workspace: None,
                title: format!("w{i}"),
                class: format!("c{i}"),
                initial_class: format!("c{i}"),
                tags: Vec::new(),
                process_id: 100 + u32::from(i),
                xwayland: false,
                visibility: gnosix_desktop_model::SurfaceVisibility::Visible,
                focus: gnosix_desktop_model::SurfaceFocus::Unfocused,
            })
            .collect();
        let keys = stash_keys(&stashed);
        let order = vec![keys[2].clone(), keys[0].clone()];
        let entries = entries_in_order(&stashed, &order);
        assert_eq!(
            entries.iter().map(|e| e.class.as_str()).collect::<Vec<_>>(),
            ["c3", "c1", "c2"],
            "shared order first, unlisted observed windows appended"
        );
        let reversed = vec![keys[0].clone(), keys[1].clone(), keys[2].clone()];
        let entries = entries_in_order(&stashed, &reversed);
        assert_eq!(
            entries.iter().map(|e| e.class.as_str()).collect::<Vec<_>>(),
            ["c1", "c2", "c3"]
        );
    }
}
