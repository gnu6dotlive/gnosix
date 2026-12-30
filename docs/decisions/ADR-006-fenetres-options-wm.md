# ADR-006 — Réglages › Fenêtres, and the Settings inventory rises to 21 pages

- **Status:** accepted (S-006, 2026-12-29; the port of the mockup's
  `Réglages › Fenêtres` page starts with its typed window-options store and
  its Hyprland projection).
- **Keeps:** SUR-012 — the ceiling is stated once, with the derivation.

## Context

The audit's S-006 names three unported Settings pages: **Fenêtres**,
**Mouvements** and **Contrôles**. Fenêtres was blocked by two absences: the
profile and `in-gnu-os-settings-core` held no field for gaps or layout, and
`gnosix-hyprland` exposed only one global mutation
(`QualificationBorderSize`). The mockup (`gnu6/desk`,
`docs/MAQUETTE.md`, `wm/hyprconf.js`) already models the page as one table of
eleven window options (`WM_OPTIONS`) with the Hyprland configuration paths
and defaults (`WM_DEFAULTS`).

The Settings inventory was at its SUR-012 ceiling: **20 pages**, 105 controls
at most in the largest build (90 on the default facts). A new page needs an
ADR that raises the ceiling and says why.

## Decision

1. **One typed store for the eleven window options.**
   `crates/gnos-ux-gpui/src/wm_options.rs` holds `WmOptions` — `layout`,
   `gaps_in`, `gaps_out`, `preserve_split`, `smart_split`, `force_split`,
   `mfact`, `orientation`, `follow_mouse`, `dim_inactive`, `dim_strength` —
   with the mockup's `WM_DEFAULTS` and bounds (`gaps_in` 0–20, `gaps_out`
   0–40, `mfact` 0.2–0.8, `dim_strength` 0–0.8). It lives in
   `~/.config/gnosix/wm.json`; an unknown key, a wrong type or an
   out-of-range value loses only its own field (`parse_wm`).
2. **One Gnosix writer, Hyprland stays the engine.** A change saves the store
   and projects the whole table with `hyprctl eval` as one `hl.config({…})`
   Lua table (the same API the operator's `hyprland.lua` uses). A receipt
   `GNOS_UX_WM_SETTING option=… value=… changed=… outcome=…` records it. The
   page's observation snippet reads back through `hl.get_config("path")`
   (colon form, the one Hyprland's Lua API answers).
3. **Fenêtres is a Shell page in the builds that carry the shell's
   surfaces** (`component-lab`), like Surfaces, Behaviour and Dictation,
   placed after Advanced as in the mockup's navigation. In builds without
   those surfaces it says it has no window settings yet. Each row is one
   `LiveControl::Wm(option, direction)`: a stepper for the four numbers, a
   choice for the seven switches and enums, under the mockup's groups
   (Layout, Dwindle, Master, Input, Decoration).
4. **The ratchet rises to 21 pages and 116 controls in the largest build**
   (105 before this ADR, plus the eleven window options; the default build
   keeps 90 controls and shows the page powerless).
5. **Scope of this increment.** The mockup's page also shows per-application
   rules and the focus-frame colours; those remain S-006 follow-ups and are
   not opened here. Mouvements still needs the flight-contract engine and
   Contrôles the signed shortcut table.

## Consequences

- `AGENTS.md` and the ratchet comment in `settings_pages.rs` carry the new
  numbers; `settings_controls_hold_their_ratchet` counts the eleven rows under
  `component-lab`.
- The French catalogue gains the page's texts (`fr.json`, 556 entries, 0
  unused).
- Tests: `wm_options` (defaults, field-by-field parsing, bounded steps,
  exact Lua projection and read paths), `settings_pages` (the Windows page's
  eleven controls and groups), and the nested Hyprland interaction harness
  (`tools/nested-interact.sh`, step 5): it reaches Fenêtres from the nav
  column, steps « Gap between windows » from 5 to 6, reads 6 back from
  Hyprland and finds `"gapsIn": 6` in `wm.json`; screenshot
  `10-settings-windows.png`.
