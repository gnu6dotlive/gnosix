//! V-008: the macro authority and its Jokers.
//!
//! The table is the native counterpart of the mockup's `controls.js`
//! registry (`kind: 'macro'` entries) and of its Jokers: a macro is a named
//! sequence of shell actions, and its Joker is the card `joker:<macro id>`
//! of the hand and the ★ Jokers rubric of the AppStack. The two defaults
//! are the mockup's own: « Focus mode » (`macro.focus-mode`) and
//! « Morning » (`macro.morning`), in table order. Editing the table itself
//! belongs to Réglages › Contrôles (S-006); this module is the authority
//! those surfaces and the Jokers read.

/// The mockup's Joker card colour (`tokens.js` `app-joker`).
pub const JOKER_COLOUR: u32 = 0xf5b2e0;

/// The six application roles a macro step can launch (ADR-015's roles).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DefaultRoleKind {
    Files,
    Terminal,
    Editor,
    Browser,
    Music,
    Chat,
}

/// One step of a macro, parsed from the table's action id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacroStep {
    /// `wm.ws.<n>`: switch to workspace n.
    Workspace(u32),
    /// `launch.<role>`: start the installed application filling that role.
    Launch(DefaultRoleKind),
    /// `notifications.dnd`: turn Do Not Disturb on.
    DoNotDisturb,
}

impl MacroStep {
    /// The mockup action id this step runs.
    pub const fn action(self) -> &'static str {
        match self {
            Self::Workspace(1) => "wm.ws.1",
            Self::Workspace(2) => "wm.ws.2",
            Self::Workspace(3) => "wm.ws.3",
            Self::Workspace(4) => "wm.ws.4",
            Self::Workspace(5) => "wm.ws.5",
            Self::Workspace(6) => "wm.ws.6",
            Self::Workspace(7) => "wm.ws.7",
            Self::Workspace(8) => "wm.ws.8",
            Self::Workspace(9) => "wm.ws.9",
            Self::Workspace(10) => "wm.ws.10",
            Self::Workspace(_) => "wm.ws.0",
            Self::Launch(DefaultRoleKind::Files) => "launch.files",
            Self::Launch(DefaultRoleKind::Terminal) => "launch.terminal",
            Self::Launch(DefaultRoleKind::Editor) => "launch.editor",
            Self::Launch(DefaultRoleKind::Browser) => "launch.browser",
            Self::Launch(DefaultRoleKind::Music) => "launch.music",
            Self::Launch(DefaultRoleKind::Chat) => "launch.chat",
            Self::DoNotDisturb => "notifications.dnd",
        }
    }
}

/// Parse a table step id into a runnable step.
pub fn parse_step(action: &str) -> Option<MacroStep> {
    if let Some(n) = action.strip_prefix("wm.ws.") {
        return n
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=10).contains(n))
            .map(MacroStep::Workspace);
    }
    match action {
        "launch.files" => Some(MacroStep::Launch(DefaultRoleKind::Files)),
        "launch.terminal" => Some(MacroStep::Launch(DefaultRoleKind::Terminal)),
        "launch.editor" => Some(MacroStep::Launch(DefaultRoleKind::Editor)),
        "launch.browser" => Some(MacroStep::Launch(DefaultRoleKind::Browser)),
        "launch.music" => Some(MacroStep::Launch(DefaultRoleKind::Music)),
        "launch.chat" => Some(MacroStep::Launch(DefaultRoleKind::Chat)),
        "notifications.dnd" => Some(MacroStep::DoNotDisturb),
        _ => None,
    }
}

/// One macro of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroDef {
    /// Table id (`macro.focus-mode`).
    pub id: &'static str,
    /// Source name, translated through `gnos_i18n` at display time.
    pub name: &'static str,
    /// Tabler icon name (`target`, `sun`, `sparkles`, `joker`).
    pub icon: &'static str,
    /// Action ids in run order.
    pub actions: &'static [&'static str],
}

/// The built-in macro table, in the mockup's table order.
pub const DEFAULTS: [MacroDef; 2] = [
    MacroDef {
        id: "macro.focus-mode",
        name: "Focus mode",
        icon: "target",
        actions: &[
            "wm.ws.3",
            "launch.terminal",
            "launch.browser",
            "notifications.dnd",
        ],
    },
    MacroDef {
        id: "macro.morning",
        name: "Morning",
        icon: "sun",
        actions: &["wm.ws.1", "launch.browser", "launch.files"],
    },
];

/// The table's macros, in table order.
pub fn list() -> &'static [MacroDef] {
    &DEFAULTS
}

/// One macro of the table.
pub fn get(id: &str) -> Option<&'static MacroDef> {
    DEFAULTS.iter().find(|m| m.id == id)
}

/// A macro's displayed name (translated).
pub fn display_name(def: &MacroDef) -> &'static str {
    match def.id {
        "macro.focus-mode" => gnos_i18n::t("Focus mode"),
        "macro.morning" => gnos_i18n::t("Morning"),
        _ => gnos_i18n::t(def.name),
    }
}

/// The Joker card key of a macro (`joker:<macro id>`).
pub fn joker_key(id: &str) -> String {
    format!("joker:{id}")
}

/// The macro id behind a Joker card key, when the table holds it.
pub fn joker_macro(key: &str) -> Option<&'static str> {
    let id = key.strip_prefix("joker:")?;
    get(id).map(|m| m.id)
}

/// V-008 (K3): a Joker is searched by its displayed name only. An empty
/// query matches every Joker (table order); otherwise the shell's fuzzy
/// score orders them.
pub fn search_score(def: &MacroDef, query: &str) -> Option<u32> {
    if query.is_empty() {
        return Some(0);
    }
    crate::product_application_search::fuzzy_score(display_name(def), query)
}

/// Parse every step of a macro; an unknown action yields `None` for that
/// step so the caller can report it as skipped (like the mockup's
/// « Pas dans le labo » list).
pub fn steps(def: &MacroDef) -> Vec<Option<MacroStep>> {
    def.actions.iter().map(|a| parse_step(a)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_the_mockup_macros_in_table_order() {
        let all = list();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].id, "macro.focus-mode");
        assert_eq!(all[0].icon, "target");
        assert_eq!(
            all[0].actions,
            [
                "wm.ws.3",
                "launch.terminal",
                "launch.browser",
                "notifications.dnd"
            ]
        );
        assert_eq!(all[1].id, "macro.morning");
        assert_eq!(all[1].icon, "sun");
        assert_eq!(
            all[1].actions,
            ["wm.ws.1", "launch.browser", "launch.files"]
        );
        assert_eq!(get("macro.morning"), Some(&all[1]));
        assert_eq!(get("macro.none"), None);
    }

    #[test]
    fn steps_parse_to_workspace_launch_and_dnd() {
        assert_eq!(parse_step("wm.ws.3"), Some(MacroStep::Workspace(3)));
        assert_eq!(
            parse_step("launch.terminal"),
            Some(MacroStep::Launch(DefaultRoleKind::Terminal))
        );
        assert_eq!(
            parse_step("notifications.dnd"),
            Some(MacroStep::DoNotDisturb)
        );
        assert_eq!(parse_step("macro.other"), None);
        assert_eq!(parse_step("wm.ws.0"), None);
        for def in list() {
            assert!(steps(def).into_iter().all(|s| s.is_some()), "{def:?}");
        }
        assert_eq!(MacroStep::Workspace(3).action(), "wm.ws.3");
        assert_eq!(MacroStep::DoNotDisturb.action(), "notifications.dnd");
    }

    #[test]
    fn joker_keys_round_trip_and_only_resolve_table_macros() {
        assert_eq!(joker_key("macro.focus-mode"), "joker:macro.focus-mode");
        assert_eq!(
            joker_macro("joker:macro.focus-mode"),
            Some("macro.focus-mode")
        );
        assert_eq!(joker_macro("joker:macro.unknown"), None);
        assert_eq!(joker_macro("macro.focus-mode"), None);
        assert_eq!(display_name(&DEFAULTS[0]), "Focus mode");
    }

    #[test]
    fn jokers_search_by_displayed_name() {
        assert!(search_score(&DEFAULTS[0], "foc").is_some());
        assert!(search_score(&DEFAULTS[0], "focus").is_some());
        assert!(search_score(&DEFAULTS[0], "morning").is_none());
        assert_eq!(search_score(&DEFAULTS[1], "morning"), Some(10_000));
        assert_eq!(search_score(&DEFAULTS[1], ""), Some(0));
    }
}
