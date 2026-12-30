# ADR-007 — Réglages › Fenêtres: the focus frame and the edge

- **Status:** accepted (S-006 follow-up, 2026-12-29: the mockup's
  `Cadre de focus` and `Redimensionner au bord` rows join the Fenêtres page;
  the application rules remain the next increment).
- **Keeps:** SUR-012 — the ceiling is stated once, with the derivation.

## Context

ADR-006 opened Fenêtres with the eleven typed Hyprland window options
(`wm_options.rs`, `wm.json`, projected by `hl.config`). The mockup's page
(`gnu6/desk`, `render/settings.js` `windowsPage`, `wm/hyprconf.js`
`borderLines`) also carries:

- **Bord** : « Redimensionner au bord » (`general:resize_on_border`);
- **Cadre de focus** : the active border's two colours and gradient angle
  (`col.active_border`), the inactive border's colour (`col.inactive_border`).

The native Settings inventory was at 116 controls with the shell's surfaces.
Those rows are five more controls.

## Decision

1. **`FramePrefs` in the same `wm.json`, under `frame`**:
   `resize_on_border` (default true, the mockup's fixture value),
   `active_a` and `active_b` (default `Primary`), `angle` (default 45,
   bounded 0–360, step 5) and `inactive` (default `Outline`). An ADR-006
   file without `frame` reads the frame defaults; an unknown or invalid field
   inside `frame` loses only itself (`parse_prefs`).
2. **The colours are the product's tokens**, the native form of the mockup's
   colour picker: `Primary #ff6a00`, `Ink #f7f3ed`, `Tertiary #8da982`,
   `Error #f26367`, `Secondary ink #a1a6ad`, `Outline #30373e`. A colour
   control cycles the six tokens; arbitrary hex values are not written yet
   and are recorded as a follow-up with the application rules.
3. **One projection with the options**: every change saves `wm.json` and
   sends the whole `hl.config` table again, now including
   `general.resize_on_border`, `general.col.active_border = { colors = {
   "rgba(<a>ee)", "rgba(<b>ee)" }, angle = <angle> }` and
   `general.col.inactive_border = "rgba(<inactive>ee)"` (the `rgba()` form
   Hyprland's Lua configuration takes, as its own default config shows).
   Receipt: `GNOS_UX_WM_FRAME field=… value=… changed=… outcome=…`.
4. **The page carries two more groups**: **Edge** (the resize switch and the
   keyboard hint « Super+Ctrl+arrows ») then **Focus frame** (Active first
   colour, Active second colour, Gradient angle, Inactive), as the mockup
   orders them after the option groups.
5. **The ratchet rises to 121 controls in the largest build** (116 + 5;
   the page count stays 21). The default facts and the default build keep
   their counts.

## Consequences

- `AGENTS.md`, the ratchet comment and the `settings_pages` tests carry the
  new numbers; `windows_page_shows_the_typed_wm_options_and_focus_frame`
  asserts the sixteen rows and the Edge / Focus frame groups.
- The French catalogue gains the frame texts (`fr.json`, 570 entries, 0
  unused).
- Evidence in Hyprland nested (`tools/nested-interact.sh` step 5): after the
  gap change (5 → 6), the page scrolls to the frame, clicks « Active, first
  colour » (Primary → Ink), records `GNOS_UX_WM_FRAME field=active_a
  value=Ink · #f7f3ed changed=true outcome=Ok(())`, writes `wm.json` with
  `"active_a": "ink"` and reads the border back from Hyprland as
  `eef7f3ed|45.000…` (colour `#f7f3ed`, angle 45); screenshot
  `.ci-cache/nested/interact-20261229-201504-3502797/11-settings-windows-frame.png`.
- Remaining on Fenêtres: per-application rules (float, size, pin, workspace,
  silent) and arbitrary frame colours; Mouvements and Contrôles stay their
  own pages.
