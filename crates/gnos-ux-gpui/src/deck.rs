//! DECK-01A: the Deck at rest.
//!
//! The Deck is the designed Dock (DECK-01, D01): the pinned hand (appcards,
//! Jokers), a thin separator, then the AppStack control. ADR-029: open
//! applications no longer create cards on the Deck — their previews live in
//! the workspace manager and their windows only join a pinned card when the
//! class resolves to it. Its width follows its content, so the shared Dock
//! envelope that paints it is as wide as what it holds.
//!
//! Three rules decide what an appcard is.
//! - **Pins are catalog entries**, kept in pin order. A pin whose entry is no
//!   longer installed is not shown (it stays in the store, so reinstalling the
//!   application brings it back).
//! - **Running applications come from the compositor's windows.** A window's
//!   class resolves to a catalog entry with the rail's own lookup tiers
//!   (`reference_bar::resolve_window_entry`). Windows that resolve to a pinned
//!   entry join that pin; the others are grouped per entry (or per class when
//!   nothing resolves) in the order their first window was observed.
//! - **Identity is the key**, never the name: the entry id, or `class:<class>`
//!   for an unresolved window.

use crate::macros::DefaultRoleKind;
use crate::product_runtime::ProductInstalledApplicationContent;
use crate::product_scene::ProductApplicationContent;
use blobin_ui_core::layout::Rect;
use gnosix_application_catalog::{CatalogGeneration, DesktopEntryId};
use std::path::{Path, PathBuf};

pub mod drag;
pub use crate::deck_modules as modules;
pub mod sheet;
pub mod stack;
pub mod stack_content;
pub mod stack_modes;
pub mod stack_view;
pub mod wave;

/// One appcard slot's width (the mockup's playing card).
pub const CARD: f32 = 48.0;
/// One appcard slot's height (the mockup's 48×67 playing card).
pub const CARD_HEIGHT: f32 = 67.0;
/// A Deck module's token (a 32 px round token at the row's bottom).
pub const TOKEN: f32 = 32.0;
/// The icon inside a slot.
pub const ICON: f32 = 36.0;
/// Between slots.
pub const GAP: f32 = 10.0;
/// Inside the Deck, around the row.
pub const PAD: f32 = 10.0;
/// The separator's painted width; it takes a gap on each side.
pub const SEPARATOR: f32 = 1.0;
// DECK-MOD-01: the AppStack control, Settings and the microphone are
// modules, each a card of the appcards' own size (`CARD`). The AppStack's
// card is the slot DECK-01C turns into the search field.
/// The Deck's height.
pub const HEIGHT: f32 = CARD_HEIGHT + 2.0 * PAD;

/// ADR-001 (Advanced > Matiere): the gap around the cards in force
/// (`GAP` unless the shell's surfaces made it a preference).
/// V-006: the mockup's `modSpread` approach time constant, in ms, before
/// the motion tempo scales it.
pub const SPREAD_TAU_MS: f32 = 70.0;

/// V-006: the mockup's `approach(cur, target, dt, 70 / tempo, reduced)`:
/// frame-rate independent exponential approach; reduced motion snaps.
pub fn spread_approach(current: f32, target: f32, dt: f32, tempo: f32, reduced: bool) -> f32 {
    if reduced || !dt.is_finite() || dt <= 0.0 {
        return target;
    }
    let tempo = if tempo.is_finite() && tempo > 0.0 {
        tempo
    } else {
        1.0
    };
    let tau = (SPREAD_TAU_MS / 1000.0 / tempo).max(1.0e-4);
    target + (current - target) * (-dt / tau).exp()
}

/// V-006: pointer-proximity spread amount for the stacked module tokens.
/// Full 1 inside the modules row and within the 24 px trigger band, then a
/// smooth falloff over the next 96 px (smoothstep); 0 beyond. The scene feeds
/// this target into `spread_approach`, so the tokens open progressively as
/// the pointer comes near instead of switching at a threshold.
pub fn pointer_spread_amount(
    pointer: (f32, f32),
    modules: &[(
        crate::deck::modules::DeckModuleId,
        blobin_ui_core::layout::Rect,
    )],
) -> f32 {
    if modules.is_empty() {
        return 0.0;
    }
    let (px, py) = pointer;
    let mut nearest = f32::INFINITY;
    for (_, r) in modules {
        let dx = (r.x - px).max(0.0).max(px - (r.x + r.width));
        let dy = (r.y - py).max(0.0).max(py - (r.y + r.height));
        let distance = (dx * dx + dy * dy).sqrt();
        if distance < nearest {
            nearest = distance;
        }
    }
    const TRIGGER: f32 = 24.0;
    const FALLOFF: f32 = 96.0;
    if nearest <= TRIGGER {
        return 1.0;
    }
    if nearest >= TRIGGER + FALLOFF {
        return 0.0;
    }
    let t = 1.0 - (nearest - TRIGGER) / FALLOFF;
    // Smoothstep for an uninterrupted approach/leave.
    t * t * (3.0 - 2.0 * t)
}

pub fn gap() -> f32 {
    #[cfg(feature = "component-lab")]
    {
        gap_for(&crate::surface_prefs::current())
    }
    #[cfg(not(feature = "component-lab"))]
    {
        GAP
    }
}

/// The gap around the cards for an explicit preference set.
#[cfg(feature = "component-lab")]
pub fn gap_for(prefs: &crate::surface_prefs::SurfacePrefs) -> f32 {
    prefs.shape.deck_gap_px as f32
}

/// ADR-001 (Advanced > Matiere): the cards' inset from the edge (`PAD`).
pub fn pad() -> f32 {
    #[cfg(feature = "component-lab")]
    {
        pad_for(&crate::surface_prefs::current())
    }
    #[cfg(not(feature = "component-lab"))]
    {
        PAD
    }
}

/// The cards' inset from the edge for an explicit preference set.
#[cfg(feature = "component-lab")]
pub fn pad_for(prefs: &crate::surface_prefs::SurfacePrefs) -> f32 {
    prefs.shape.deck_pad_px as f32
}

/// The Deck's row height with the pad in force.
pub fn height() -> f32 {
    current_look().card_h + 2.0 * pad()
}

/// The Deck's look at rest (Agnosix M6): card form and size, the modules'
/// form and the fan. Geometry reads this instead of the default constants;
/// the default look equals the 48 × 67 playing card, 32 px tokens, row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeckLook {
    pub card_w: f32,
    pub card_h: f32,
    pub module_w: f32,
    pub module_h: f32,
    pub module_cards: bool,
    pub fan: bool,
    pub fan_arc: f32,
    pub fan_rot: f32,
    pub fan_lift: f32,
    pub card_tab: bool,
    pub tab_h: f32,
    /// ADR-018: the modules are one « Modules » token opening their sheet.
    pub module_menu: bool,
    /// ADR-018: tokens overlap at rest (`tok_stack`).
    pub tok_stack: bool,
    /// ADR-018: `DeckGroups` gap between the groups.
    pub deck_groups: crate::surface_prefs::DeckGroups,
    /// The wide gaps of the groups (a space, or a groove in the matter).
    pub group_space_gap: f32,
    pub group_groove_gap: f32,
    /// ADR-018 / V-006: how far the stacked tokens are spread (0 at rest,
    /// 1 spread). Exponential approach toward the target in the mockup's
    /// `approach(v.modSpread, target, dt, 70 / tempo, reduced)`.
    pub module_spread: f32,
}

impl DeckLook {
    pub const DEFAULT: Self = Self {
        card_w: CARD,
        card_h: CARD_HEIGHT,
        module_w: TOKEN,
        module_h: TOKEN,
        module_cards: false,
        fan: false,
        fan_arc: 0.6,
        fan_rot: 9.0,
        fan_lift: 12.0,
        card_tab: true,
        tab_h: 26.0,
        module_menu: false,
        tok_stack: true,
        deck_groups: crate::surface_prefs::DeckGroups::Space,
        group_space_gap: GAP + 8.0,
        group_groove_gap: 1.3 * 30.0 + 2.0 * 6.0,
        module_spread: 0.0,
    };
}

impl Default for DeckLook {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The look in force for a `SurfacePrefs` set (pure, used by tests and Q9).
#[cfg(feature = "component-lab")]
pub fn look_for(prefs: &crate::surface_prefs::SurfacePrefs) -> DeckLook {
    use crate::surface_prefs::{CardForm, DeckComposition, ModuleForm};
    let d = &prefs.deck_look;
    let size = d.card_size_px as f32;
    let card_h = match d.card_form {
        CardForm::Tile => size,
        CardForm::Playing => (size * 1.4).round(),
        CardForm::Tarot => (size * 1.75).round(),
    };
    let token = (size.min(card_h) * d.module_scale_bp as f32 / 100.0)
        .round()
        .max(TOKEN);
    let (module_w, module_h, module_cards, module_menu) = match d.module_form {
        ModuleForm::Tokens | ModuleForm::Context => (token, token, false, false),
        ModuleForm::Cards => (size, card_h, true, false),
        ModuleForm::Menu => (token, token, false, true),
    };
    let fillet = prefs.shape.joint_fillet_px as f32;
    DeckLook {
        card_w: size,
        card_h,
        module_w,
        module_h,
        module_cards,
        fan: d.composition == DeckComposition::Fan,
        fan_arc: d.fan_arc_bp as f32 / 100.0,
        fan_rot: d.fan_rotation_deg as f32,
        fan_lift: d.fan_lift_px as f32,
        card_tab: d.card_tab,
        tab_h: d.tab_height_px as f32,
        module_menu,
        tok_stack: d.tok_stack,
        deck_groups: d.deck_groups,
        group_space_gap: gap_for(prefs) + 8.0,
        group_groove_gap: 1.3 * fillet + 2.0 * 6.0,
        module_spread: 0.0,
    }
}

/// The look for a known crowd (hand cards + stash) and Deck band length:
/// `ModuleForm::Context` becomes the menu once the hand and the cache take
/// more than `ctx_share_bp` of the band.
#[cfg(feature = "component-lab")]
pub fn look_for_context(
    prefs: &crate::surface_prefs::SurfacePrefs,
    crowd: usize,
    band: f32,
) -> DeckLook {
    use crate::surface_prefs::ModuleForm;
    let mut look = look_for(prefs);
    if prefs.deck_look.module_form == ModuleForm::Context {
        let pitch = prefs.deck_look.card_size_px as f32 + gap_for(prefs);
        let menu = crowd as f32 * pitch > band * (prefs.deck_look.ctx_share_bp as f32 / 100.0);
        look.module_menu = menu;
        if menu {
            look.module_cards = false;
        }
    }
    look
}

/// ADR-018/V-006: the held card's face (`HeldCard` in the mockup's CSS): its
/// form and face are the Deck's, its name is hidden, its corners stay for the
/// card forms and vanish on a tile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldCard {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub pip: f32,
    pub pip_lift: f32,
    pub tile: bool,
    pub dark: bool,
    pub corners: bool,
}

pub fn held_card(
    form: crate::surface_prefs::CardForm,
    face: crate::surface_prefs::CardFace,
    width: f32,
    height: f32,
) -> HeldCard {
    use crate::surface_prefs::{CardFace, CardForm};
    let tile = form == CardForm::Tile;
    let dark = tile || face == CardFace::Dark;
    let share = if tile { 0.64 } else { 0.52 };
    HeldCard {
        width,
        height,
        radius: if tile { 12.0 } else { 5.0 },
        pip: ((width - 2.0).max(0.0)) * share,
        pip_lift: if form == CardForm::Tarot { 8.0 } else { 0.0 },
        tile,
        dark,
        corners: !tile,
    }
}

/// The look in force (the operator's `surfaces.json` when the lab is built,
/// otherwise the default constants).
pub fn current_look() -> DeckLook {
    #[cfg(feature = "component-lab")]
    {
        look_for(&crate::surface_prefs::current())
    }
    #[cfg(not(feature = "component-lab"))]
    {
        DeckLook::DEFAULT
    }
}

/// Running indicator: at most this many dots per appcard.
pub const MAX_DOTS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct DeckCard {
    /// Entry id, or `class:<class>` for a window no entry claims.
    pub key: String,
    /// The launch identity, for a card backed by a catalog entry.
    pub entry: Option<(DesktopEntryId, CatalogGeneration)>,
    pub name: String,
    /// Icon name, resolved against the icon theme by the scene.
    pub icon: Option<String>,
    pub pinned: bool,
    /// Open windows, in observed order.
    pub windows: Vec<ProductApplicationContent>,
    /// One of its windows has focus.
    pub focused: bool,
    /// Agnosix M6: the card's suit (the app's category), for the corner
    /// index of the playing and tarot forms.
    pub suit: &'static str,
}

/// The suit of an application's corner index, from its categories: the
/// four suits of the mockup's cards (♦ Internet, ♠ Development/Games,
/// ♥ Media/Graphics, ♣ System/Office/Utilities/Other).
pub fn suit_for_categories(categories: &[String]) -> &'static str {
    use crate::deck::stack_content::AppCategory;
    match AppCategory::of(categories) {
        AppCategory::Internet => "♦",
        AppCategory::Development => "♠",
        AppCategory::Media => "♥",
        AppCategory::System => "♣",
    }
}

impl DeckCard {
    pub fn running(&self) -> bool {
        !self.windows.is_empty()
    }

    /// The letter a badge shows when no icon resolves.
    pub fn badge(&self) -> String {
        self.name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect())
    }
}

/// Window tags the Deck ignores, as the rail's workspace marks do.
fn ignored(window: &ProductApplicationContent) -> bool {
    window
        .tags
        .iter()
        .any(|tag| crate::reference_bar::WORKSPACE_IGNORED_TAGS.contains(&tag.as_str()))
}

/// ADR-015 (V-006): the default hand when no pin preference exists.
///
/// The mockup's product hand is six application cards (Files, Terminal,
/// Editor, Browser, Music, Chat) plus one macro Joker. The native shell has
/// no site pages and no macro authority yet (V-008): it fills each of the
/// six application roles from the installed catalogue in the mockup's order,
/// without repeating an application. A role matches its freedesktop
/// categories first (including the FileTools helper category for a file
/// manager), and falls back to the usual application ids/names of that role
/// when a desktop entry omits or mistypes its categories. A fresh profile
/// therefore starts with a useful Deck instead of only its modules; any
/// explicit pin list (including the empty one) replaces it.
#[derive(Clone, Copy)]
struct DefaultRole {
    categories: &'static [&'static str],
    hints: &'static [&'static str],
}

const DEFAULT_ROLES: [(DefaultRoleKind, DefaultRole); 6] = [
    (
        DefaultRoleKind::Files,
        DefaultRole {
            categories: &["FileManager", "FileTools", "Filesystem"],
            hints: &[
                "nautilus",
                "dolphin",
                "thunar",
                "nemo",
                "pcmanfm",
                "caja",
                "spacefm",
                "skwir",
                "spacedrive",
                "files",
                "filemanager",
                "gnosix-filemanager",
            ],
        },
    ),
    (
        DefaultRoleKind::Terminal,
        DefaultRole {
            categories: &["TerminalEmulator"],
            hints: &[
                "terminal",
                "foot",
                "kitty",
                "alacritty",
                "konsole",
                "ghostty",
                "wezterm",
                "xterm",
                "gnome-terminal",
            ],
        },
    ),
    (
        DefaultRoleKind::Editor,
        DefaultRole {
            categories: &["TextEditor", "IDE"],
            hints: &[
                "code",
                "vscodium",
                "codium",
                "antigravity-ide",
                "geany",
                "kate",
                "gedit",
                "gnome-text-editor",
                "micro",
                "vim",
                "nvim",
                "neovim",
                "emacs",
                "zed",
                "editor",
            ],
        },
    ),
    (
        DefaultRoleKind::Browser,
        DefaultRole {
            categories: &["WebBrowser"],
            hints: &[
                "firefox",
                "librewolf",
                "chromium",
                "chrome",
                "google-chrome-beta",
                "brave",
                "vivaldi",
                "helium",
                "epiphany",
                "browser",
            ],
        },
    ),
    (
        DefaultRoleKind::Music,
        DefaultRole {
            categories: &["AudioPlayer", "Player"],
            hints: &[
                "spotify",
                "rhythmbox",
                "amberol",
                "lollypop",
                "elisa",
                "audacious",
                "mpv",
                "vlc",
                "clementine",
                "strawberry",
                "music",
            ],
        },
    ),
    (
        DefaultRoleKind::Chat,
        DefaultRole {
            categories: &["Chat", "InstantMessaging"],
            hints: &[
                "discord", "telegram", "slack", "signal", "whatsapp", "element", "fractal",
                "nheko", "chat",
            ],
        },
    ),
];

fn role_spec(kind: DefaultRoleKind) -> &'static DefaultRole {
    &DEFAULT_ROLES
        .iter()
        .find(|(role, _)| *role == kind)
        .expect("every role has a specification")
        .1
}

/// The installed application filling one role, without considering another
/// role's choice (ADR-015; a macro step launches this application).
pub fn role_entry(
    installed: &[ProductInstalledApplicationContent],
    kind: DefaultRoleKind,
) -> Option<usize> {
    pick_role(installed, kind, &[])
}

fn pick_role(
    installed: &[ProductInstalledApplicationContent],
    kind: DefaultRoleKind,
    selected: &[String],
) -> Option<usize> {
    let role = role_spec(kind);
    let available = |entry: &ProductInstalledApplicationContent| {
        !selected
            .iter()
            .any(|pin| pin == entry.reference.entry().as_str())
    };
    installed
        .iter()
        .enumerate()
        .filter(|(_, entry)| available(entry))
        .find(|(_, entry)| role_matches_categories(role, entry))
        .or_else(|| {
            installed
                .iter()
                .enumerate()
                .filter(|(_, entry)| available(entry))
                .find(|(_, entry)| role_matches_hint(role, entry))
        })
        .map(|(index, _)| index)
}

pub fn default_pins(installed: &[ProductInstalledApplicationContent]) -> Vec<String> {
    let mut pins: Vec<String> = Vec::new();
    for (kind, _) in DEFAULT_ROLES {
        let Some(index) = pick_role(installed, kind, &pins) else {
            continue;
        };
        pins.push(installed[index].reference.entry().as_str().to_owned());
    }
    // V-008: the mockup hand closes with the Focus mode Joker; its macro is
    // in the authority's table, so the default hand carries its card.
    if crate::macros::get("macro.focus-mode").is_some() {
        pins.push(crate::macros::joker_key("macro.focus-mode"));
    }
    pins
}

fn role_matches_categories(role: &DefaultRole, entry: &ProductInstalledApplicationContent) -> bool {
    role.categories
        .iter()
        .any(|wanted| has_category(entry, &[wanted]))
}

/// ADR-015 amendment: a role's usual application names cover desktop entries
/// whose Categories are missing or incomplete (the mockup's own hand names:
/// Files, Terminal, Editor, Browser, Music, Chat).
fn role_matches_hint(role: &DefaultRole, entry: &ProductInstalledApplicationContent) -> bool {
    let id = entry.reference.entry().as_str().to_lowercase();
    let stem = id.strip_suffix(".desktop").unwrap_or(&id);
    let stem_parts: Vec<&str> = stem
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect();
    let name = entry.name.to_lowercase();
    let name_words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect();
    role.hints.iter().any(|hint| {
        stem == *hint || stem_parts.contains(hint) || name_words.contains(hint) || name == *hint
    })
}

fn has_category(entry: &ProductInstalledApplicationContent, wanted: &[&str]) -> bool {
    entry.categories.iter().any(|category| {
        wanted
            .iter()
            .any(|want| category.eq_ignore_ascii_case(want))
    })
}

/// ADR-029: the Deck's hand — pinned appcards in pin order (Jokers and
/// modules included); open applications never create cards here, their
/// windows join a pinned card when their class resolves to it and are
/// previewed in the workspace manager otherwise.
pub fn deck_cards(
    pins: &[String],
    installed: &[ProductInstalledApplicationContent],
    windows: &[ProductApplicationContent],
    resolve: impl Fn(&str) -> Option<DesktopEntryId>,
    is_focused: impl Fn(&ProductApplicationContent) -> bool,
) -> Vec<DeckCard> {
    let from_entry = |entry: &ProductInstalledApplicationContent, pinned: bool| DeckCard {
        key: entry.reference.entry().as_str().to_owned(),
        entry: Some((
            entry.reference.entry().clone(),
            entry.reference.generation().clone(),
        )),
        name: entry.name.clone(),
        icon: entry.icon.clone(),
        pinned,
        windows: Vec::new(),
        focused: false,
        suit: suit_for_categories(&entry.categories),
    };
    let mut cards: Vec<DeckCard> = Vec::new();
    for pin in pins {
        if cards.iter().any(|c| &c.key == pin) {
            continue;
        }
        if let Some(macro_id) = crate::macros::joker_macro(pin) {
            if let Some(def) = crate::macros::get(macro_id) {
                cards.push(DeckCard {
                    key: pin.clone(),
                    entry: None,
                    name: crate::macros::display_name(def).to_owned(),
                    icon: None,
                    pinned: true,
                    windows: Vec::new(),
                    focused: false,
                    suit: "★",
                });
            }
            continue;
        }
        if let Some(entry) = installed
            .iter()
            .find(|e| e.reference.entry().as_str() == pin)
        {
            cards.push(from_entry(entry, true));
        }
    }
    // ADR-029: the Deck is the hand (pinned cards, Jokers, modules). Open
    // applications live in the workspace manager, never as cards here; their
    // windows only join a card already pinned (running mark / focus).
    for window in windows.iter().filter(|w| !ignored(w)) {
        let class = if window.class.is_empty() {
            &window.initial_class
        } else {
            &window.class
        };
        let Some(entry) = resolve(class) else {
            continue;
        };
        let key = entry.as_str();
        if let Some(card) = cards.iter_mut().find(|c| c.key == key) {
            card.focused |= is_focused(window);
            card.windows.push(window.clone());
        }
    }
    cards
}

/// Keeps the running cards that are not pinned in the order they were first
/// observed across snapshots: the compositor's list order is not observation
/// order. `seen` is the caller's memory; keys no longer running leave it.
pub fn keep_observed_order(cards: &mut [DeckCard], seen: &mut Vec<String>) {
    // ADR-029: only pinned cards remain on the Deck; their order is the
    // hand's order and is never re-sorted by window observation.
    let pinned = cards.iter().take_while(|c| c.pinned).count();
    let running: Vec<String> = cards[pinned..].iter().map(|c| c.key.clone()).collect();
    seen.retain(|key| running.contains(key));
    for key in running {
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    cards[pinned..].sort_by_key(|card| seen.iter().position(|key| key == &card.key));
}

/// Where everything sits, in scene coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckLayout {
    pub deck: Rect,
    /// One rect per card, in card order.
    pub cards: Vec<Rect>,
    pub separators: Vec<Rect>,
    /// DECK-MOD-01: the pinned modules' cards, in row order.
    pub modules: Vec<(modules::DeckModuleId, Rect)>,
    /// ADR-018: the single « Modules » token when the modules are a menu.
    pub menu: Option<Rect>,
    /// The AppStack module's card (the slot the search field takes).
    pub control: Rect,
}

impl DeckLayout {
    /// A module's card, when it is pinned.
    pub fn module(&self, id: modules::DeckModuleId) -> Option<Rect> {
        self.modules.iter().find(|(m, _)| *m == id).map(|(_, r)| *r)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Card(usize),
    /// An open slot where a dragged appcard would land (DECK-01D).
    Gap,
    Separator,
    /// DECK-MOD-01: a module's card.
    Module(modules::DeckModuleId),
    /// ADR-018: the single « Modules » token when the modules are a menu.
    ModuleMenu,
}

/// How a drag reshapes the row (DECK-01D): a card being carried away keeps
/// part of its slot, and gaps open where it would land. Presence is how
/// much of a slot (and the gap after it) stands, 0..=1; it is animated, so
/// the cards slide apart and together instead of jumping.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckSpacing {
    /// Per card, by index; a missing value is 1.
    pub presence: Vec<f32>,
    /// Open slots: (before this card index, presence).
    pub gaps: Vec<(usize, f32)>,
    /// DECK-MOD-01: the pinned modules in row order; `None` is the default
    /// row (`DeckModules::default`).
    pub modules: Option<Vec<modules::DeckModuleId>>,
}

impl DeckSpacing {
    fn card(&self, index: usize) -> f32 {
        self.presence
            .get(index)
            .copied()
            .unwrap_or(1.0)
            .clamp(0.0, 1.0)
    }
}

/// Slots in row order, each with its presence.
fn slots(cards: &[DeckCard], spacing: &DeckSpacing, look: &DeckLook) -> Vec<(Slot, f32)> {
    let mut out = Vec::new();
    let pinned = cards.iter().filter(|c| c.pinned).count();
    let gaps_at = |i: usize, out: &mut Vec<(Slot, f32)>| {
        for (_, p) in spacing.gaps.iter().filter(|(at, _)| *at == i) {
            out.push((Slot::Gap, p.clamp(0.0, 1.0)));
        }
    };
    let has_pins = pinned > 0 || !spacing.gaps.is_empty();
    for (i, card) in cards.iter().enumerate() {
        if i == pinned {
            gaps_at(i, &mut out);
            if has_pins && !card.pinned {
                out.push((Slot::Separator, 1.0));
            }
        } else {
            gaps_at(i, &mut out);
        }
        out.push((Slot::Card(i), spacing.card(i)));
    }
    if pinned == cards.len() {
        gaps_at(cards.len(), &mut out);
    }
    if !cards.is_empty() || !spacing.gaps.is_empty() {
        out.push((Slot::Separator, 1.0));
    }
    // DECK-MOD-01: the modules follow the appcards, each a card.
    let default_row;
    let row: &[modules::DeckModuleId] = match &spacing.modules {
        Some(row) => row,
        None => {
            default_row = modules::DeckModules::default();
            default_row.order()
        }
    };
    if look.module_menu {
        if !row.is_empty() {
            out.push((Slot::ModuleMenu, 1.0));
        }
    } else {
        out.extend(row.iter().map(|module| (Slot::Module(*module), 1.0)));
    }
    out
}

/// The gap after a slot before the next one (ADR-018): overlapping tokens at
/// rest, and the wider group gap around the separator for a groove.
fn gap_between(a: Slot, b: Slot, look: &DeckLook) -> f32 {
    let base = gap();
    if look.deck_groups == crate::surface_prefs::DeckGroups::Groove
        && (matches!(a, Slot::Separator) || matches!(b, Slot::Separator))
    {
        return ((look.group_groove_gap - SEPARATOR) / 2.0).max(0.0);
    }
    if look.tok_stack
        && !look.module_cards
        && !look.module_menu
        && matches!(a, Slot::Module(_))
        && matches!(b, Slot::Module(_))
    {
        // The mockup's gap: overlapped at rest, 0.75 × gap spread, blended
        // by the approach spring (V-006).
        let spread = look.module_spread.clamp(0.0, 1.0);
        let rest = -look.module_w * 0.42;
        let open = base * 0.75;
        return rest + (open - rest) * spread;
    }
    base
}

fn gap_after(slots: &[Slot], index: usize, look: &DeckLook) -> f32 {
    if let Some(next) = slots.get(index + 1) {
        gap_between(slots[index], *next, look)
    } else {
        0.0
    }
}

fn slot_width_for(slot: Slot, look: &DeckLook) -> f32 {
    match slot {
        Slot::Card(_) | Slot::Gap => look.card_w,
        Slot::Module(_) | Slot::ModuleMenu => look.module_w,
        Slot::Separator => SEPARATOR,
    }
}

/// The Deck's width for these cards.
pub fn deck_width(cards: &[DeckCard]) -> f32 {
    deck_width_spaced(cards, &DeckSpacing::default())
}

/// The Deck's width while a drag reshapes it. Every slot but the last takes
/// a gap after it, scaled by its presence.
pub fn deck_width_spaced(cards: &[DeckCard], spacing: &DeckSpacing) -> f32 {
    deck_width_spaced_with_look(cards, spacing, &current_look())
}

/// The Deck's width for an explicit look.
pub fn deck_width_spaced_with_look(
    cards: &[DeckCard],
    spacing: &DeckSpacing,
    look: &DeckLook,
) -> f32 {
    let entries = slots(cards, spacing, look);
    let width: Vec<Slot> = entries.iter().map(|(s, _)| *s).collect();
    2.0 * pad()
        + entries
            .iter()
            .enumerate()
            .map(|(i, (s, p))| (slot_width_for(*s, look) + gap_after(&width, i, look)) * p)
            .sum::<f32>()
}

/// Lays the cards out in a Deck whose origin is `(x, y)`.
pub fn deck_layout(cards: &[DeckCard], x: f32, y: f32) -> DeckLayout {
    deck_layout_spaced(cards, &DeckSpacing::default(), x, y)
}

pub fn deck_layout_spaced(cards: &[DeckCard], spacing: &DeckSpacing, x: f32, y: f32) -> DeckLayout {
    deck_layout_spaced_with_look(cards, spacing, x, y, &current_look())
}

/// Lays the cards out for an explicit look (pure, for tests and Q9).
pub fn deck_layout_spaced_with_look(
    cards: &[DeckCard],
    spacing: &DeckSpacing,
    x: f32,
    y: f32,
    look: &DeckLook,
) -> DeckLayout {
    let pad = pad();
    let mut layout = DeckLayout {
        deck: Rect::new(
            x,
            y,
            deck_width_spaced_with_look(cards, spacing, look),
            look.card_h + 2.0 * pad,
        ),
        cards: Vec::with_capacity(cards.len()),
        separators: Vec::new(),
        modules: Vec::new(),
        menu: None,
        control: Rect::new(0.0, 0.0, 0.0, 0.0),
    };
    let mut at = x + pad;
    let top = y + pad;
    let entries = slots(cards, spacing, look);
    let slot_kinds: Vec<Slot> = entries.iter().map(|(s, _)| *s).collect();
    for (i, (slot, presence)) in entries.into_iter().enumerate() {
        let width = slot_width_for(slot, look);
        match slot {
            Slot::Card(_) => layout
                .cards
                .push(Rect::new(at, top, look.card_w, look.card_h)),
            Slot::Gap => {}
            Slot::Separator => layout.separators.push(Rect::new(
                at,
                top + look.card_h * 0.2,
                SEPARATOR,
                look.card_h * 0.6,
            )),
            Slot::Module(module) => {
                let card = if look.module_cards {
                    Rect::new(at, top, look.module_w, look.module_h)
                } else {
                    Rect::new(
                        at,
                        top + look.card_h - look.module_h,
                        look.module_w,
                        look.module_h,
                    )
                };
                if module == modules::DeckModuleId::AppStack {
                    layout.control = card;
                }
                layout.modules.push((module, card));
            }
            Slot::ModuleMenu => {
                let card = Rect::new(
                    at,
                    top + look.card_h - look.module_h,
                    look.module_w,
                    look.module_h,
                );
                layout.menu = Some(card);
            }
        }
        at += (width + gap_after(&slot_kinds, i, look)) * presence;
    }
    layout
}

/// The pins store: a user-owned state file (DECK-01, P04).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckPins {
    pub pinned: Vec<String>,
    /// DECK-MOD-01: the pinned modules, in row order. A store written
    /// before modules existed has none recorded: the default row.
    pub modules: modules::DeckModules,
}

const SCHEMA: &str = "gnosix.deck.v1";

impl DeckPins {
    /// `$XDG_STATE_HOME/gnosix/deck.json`, else `~/.local/state/gnosix/deck.json`.
    pub fn default_path() -> Option<PathBuf> {
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"))
            })?;
        Some(state.join("gnosix").join("deck.json"))
    }

    /// A missing file is no pins; a malformed one is refused, never guessed.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(format!("read: {error}")),
        };
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("parse: {e}"))?;
        if value.get("schema").and_then(|s| s.as_str()) != Some(SCHEMA) {
            return Err("schema: expected gnosix.deck.v1".into());
        }
        let pinned = value
            .get("pinned")
            .and_then(|p| p.as_array())
            .ok_or("pinned: expected an array")?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or("pinned: expected strings")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let modules = match value.get("modules") {
            None => modules::DeckModules::default(),
            Some(list) => modules::DeckModules::from_ids(
                list.as_array()
                    .ok_or("modules: expected an array")?
                    .iter()
                    .map(|v| v.as_str().ok_or("modules: expected strings"))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        };
        Ok(Self { pinned, modules })
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("mkdir: {e}"))?;
        }
        let text = serde_json::to_string_pretty(&serde_json::json!({
            "schema": SCHEMA,
            "pinned": self.pinned,
            "modules": self.modules.ids(),
        }))
        .map_err(|e| format!("encode: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text + "\n").map_err(|e| format!("write: {e}"))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("rename: {e}"))
    }
}

#[cfg(test)]
mod tests;
