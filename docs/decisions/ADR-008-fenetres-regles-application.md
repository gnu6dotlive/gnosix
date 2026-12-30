# ADR-008 — Réglages › Fenêtres: application rules

- **Status:** accepted (S-006 follow-up, 2026-12-29: the mockup's
  `Règles d'application` section joins the Fenêtres page; Mouvements and
  Contrôles remain their own pages).
- **Keeps:** SUR-012 — the control ceiling stays stated with its derivation.

## Context

ADR-006 and ADR-007 brought the eleven window options, the edge switch and
the focus frame to `Réglages › Fenêtres`. The mockup's page
(`gnu6/desk`, `render/settings.js` `windowsPage`, `wm/hyprconf.js`
`ruleLines`) also carries **per-application rules**: one rule per application
with floating mode, floating size, pin, workspace (none, 1–10 or special)
and a silent workspace switch. The native side had neither the store nor a
projection.

Hyprland 0.57's Lua named window rules behave by **merge-on-redeclaration**
(`m_luaWindowRules`): redeclaring the same `name` updates the match and the
fields it names, but omits keep their previous effect. A changed rule
therefore cannot reuse its old name, and a removed rule cannot be deleted
from the table; it can only be neutralised by redeclaring its name with a
match no window answers (`class = "^$"`). These semantics were observed in a
nested Hyprland with `weston-terminal`: `float`/`size` apply, a different
name adds a second rule, a same-name redeclaration with new values replaces
the old effect, and omitting a field keeps its old effect.

## Decision

1. **`rules` in `wm.json`** (`WmPrefs.rules`, bounded to 128):
   `WmRule { app, class, float, width, height, pin, ws, silent }`.
   `app` is the installed desktop entry id; `class` is its `StartupWMClass`
   when the entry names one, else the entry id's last segment. Defaults:
   not floating, 800 × 560, not pinned, no workspace, not silent. Bounds:
   width/height 200–1600 by 20, pin only with floating, workspace `null` |
   1–10 | `"special"`, silent only with a workspace. `parse_prefs` drops an
   invalid or duplicate rule alone; an older file without `rules` reads none.
2. **The page's Application rules section** (`wm_lines`, `component-lab`):
   one group per rule, headed `Rule for {app}` (the installed name when the
   catalogue knows it, else the entry id), with:
   - Floating (choice), then Width/Height (steppers while floating, plain
     values while tiled), Pinned (choice while floating);
   - Workspace (choice cycling none, 1…10, special);
   - Launch without switching (choice when a workspace is named);
   - Remove this rule;
   then **New rule for** the first installed application without a rule, or
   a caption when none is free / no application is installed.
   The rows follow the installed catalogue and the operator's rules, like
   the notification and AppStack per-application rows; **the ratchet stays 21
   pages / 121 controls** (the default facts carry no rules and no catalogue
   entries).
3. **Projection with named rules**: each active rule becomes
   `hl.window_rule({ name = "gnosix.wm.<fnv1a64 of its canonical fields>",
   match = { class = "^(<escaped class>)$" }, float = …, size = "W H" when
   floating, pin = …, workspace = "N[ silent]" } )`, appended after the
   `hl.config` table. A previous rule name no longer present is neutralised
   by `hl.window_rule({ name = …, match = { class = "^$" } })`. The process
   remembers the last projected names so a removal neutralises the old
   declaration; this also means the declaration set is rebuilt cleanly on
   the next Hyprland config reload.
4. **Live controls and receipts**: `LiveControl::WmRule(index, field, dir)`,
   `WmRuleAdd(index)`, `WmRuleRemove(index)`; each change saves `wm.json`,
   projects and logs `GNOS_UX_WM_RULE op=step|add|remove … outcome=…`.

## Consequences

- The French catalogue gains the rules texts (`fr.json`, 584 entries, 0
  unused).
- Tests: `wm_options` (add/remove/step, bounds, parsing/validation, named
  Lua declarations, escaping and neutralisation), `settings_pages`
  (`windows_page_shows_application_rules_and_offers_the_free_app`), plus the
  nested interaction harness step 5 extended in `tools/nested-interact.sh`:
  it adds the rule for the first free application (`0ad.desktop`, class
  `pyrogenesis`), turns it floating, widens it to 820 px and removes it,
  checking `wm.json` at each step and taking captures
  `12-settings-windows-rule.png` / `13-settings-windows-rules-removed.png`.
- ADR-010 supersedes the restart limitation recorded here: the last
  projected rule names are persisted in the state file so a rule removed
  while Gnosix was not running is neutralised on the next projection.
  Arbitrary hex focus colours landed in ADR-009; the Mouvements / Contrôles
  pages remain open under S-006.
