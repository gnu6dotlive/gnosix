# ADR-010 — Fenêtres: the projected rule names survive a restart

- **Status:** accepted (S-006 follow-up, 2026-12-29: closes the named-rule
  limitation recorded in ADR-008's consequences).
- **Keeps:** SUR-012 — no Settings surface or control changes (21 pages /
  121 controls).

## Context

ADR-008 projects application rules as named `hl.window_rule` declarations
whose name is a hash of the rule's fields. Changing a rule gives it a new
name; the old name is neutralised by redeclaring it with a match that no
window answers. That set of last-projected names lived only in process
memory, so a rule removed from `wm.json` while Gnosix was not running could
leave its old declaration active in a still-running Hyprland until the next
config reload.

## Decision

1. **The last projected names persist in a state file**, outside the user's
   preferences: `$XDG_STATE_HOME/gnosix/wm-projected.json` (falling back to
   `$HOME/.local/state/gnosix/wm-projected.json`), a JSON array of the named
   rules last sent successfully.
2. **`project` reads that file before each projection**, computes the rules
   that disappeared since then (`projection_after`), appends their
   neutralisation `hl.window_rule({ name = …, match = { class = "^$" } })`
   to the Lua code, and writes the new name set only after `hyprctl eval`
   succeeds. A failed projection keeps the previous set, so the next attempt
   neutralises the same stale names.
3. The state file is runtime projection state, not a preference: it carries
   no authority, is never read by the Settings page, and can be deleted (the
   next projection then starts without neutralisations).

## Consequences

- ADR-008's limitation is closed for rules edited while Gnosix was not
  running: the first projection after restarting neutralises what the state
  file remembers. (A pre-ADR-010 stale declaration with no state file yet is
  outside what can be named; the next Hyprland reload clears it.)
- Tests: `wm_options`
  (`projection_history_neutralizes_removed_rules_and_persists_across_restarts`:
  first projection, unchanged projection, external removal neutralised,
  state file round-trip); `tools/nested-interact.sh` checks the state file
  holds a `gnosix.wm.` name after a rule change and is `[]` after removal.
