# ADR-001 — Settings › Advanced comes back to the native shell

- **Status:** accepted (operator decision, 2026-12-28).
- **Supersedes:** the part of the SET-03 decision (commit `6fc8eb14`,
  « settings: remove the Advanced page; its values went where they belong »)
  that kept the native shell without an Advanced page.
- **Keeps:** SUR-012 — a surface is a budgeted resource; every control names
  the user decision it serves; a new control takes another's place or an ADR
  raises the ratchet and says why.

## Context

The native shell had an Advanced page (SET-03, 15 tunables). On 2026-12-12
it was removed after an audit: eight values were design defaults (constants
or tokens), two duplicated existing controls, three were pointer tolerances
that moved to Behaviour, the shell field became the Surfaces material, and
the wallpaper folder cap became a resource guard. A test held the result:
no page is named « advanced », the inventory shows 19 pages and 89 controls.

On 2026-12-20 the operator fixed the design of the next gnosix in Agnosix
(`gnu6/desk` `docs/MAQUETTE.md`, Q4/Q12/Q15). M6 (2026-12-27) gave the
mockup a Settings page « Avancé », with three groups:

- **La matière** — Congé, Arrondi, Marge autour des cartes, Retrait des
  cartes du bord;
- **L'extrusion** — Style d'extrusion, Le contenu, Ressort de la matière,
  Raideur, Amortissement, Masse;
- **Le cadre** — Épaisseur du cadre, Arrondi du cadre, Coins du trou, Rendu
  de la matière.

On 2026-12-28 the operator chose: the mockup is the design of reference,
so the native shell adds Advanced (this ADR) rather than the mockup losing
it.

## Decision

1. **Settings › Advanced exists in the native shell.** `PAGES` goes from 19
   to 20 entries; the 14 controls of the mockup page enter the inventory
   and the control ratchet rises from 89 to **103** (one control each).
   The test `settings_pages_are_named_by_subject_with_no_advanced_catch_all`
   is replaced by an inventory test that names the Advanced page and its
   controls; the ratchet test stays the guard.
2. **Every control drives a real native mechanism, with the current value
   as its default.** No inert control is added. Where a value is today a
   constant of the native paint or geometry, it becomes a preference with
   the constant's value as its default:
   - Congé, Arrondi, Marge autour des cartes, Retrait des cartes du bord:
     the shell field and frame constants (`shell_field_paint.rs`:
     `JOINT_FILLET`, the border rounding in `reference_bar.rs`, the gap
     between the cards and the frame);
   - Épaisseur du cadre, Arrondi du cadre, Coins du trou (Circular /
     Continuous): the frame reservation and its corners (`scene_runtime/
     frame.rs`, the border rounding, the Lamé / circle corner);
   - Ressort de la matière (Net / Souple / Vif / Lourd / Réglé) and its
     Raideur, Amortissement, Masse: the analytic spring (`in-gnu6-core`
     `spring_step`, `SpringConfig`) as the shell's material spring, the
     presets being typed `SpringConfig` values.
3. **The three render-only controls are carried with the shell
   extrusion.** « Style d'extrusion » (Pousse / Tige / Nappe), « Le contenu »
   (Porté / Découvert) and « Rendu de la matière » (WebGL / SVG) describe
   the web shell's rendering path. The native shell has no WebGL / SVG
   switch and does not render the extrusion yet: these three controls are
   not exposed natively until the extrusion of the shell (in.gnu6
   `topology/extrusion`) is ported, which is an explicit carry-over, not an
   omission. If the extrusion is not ported, they stay web-only and the
   ratchet is re-baselined to 100 by a later ADR that says so.

## Consequences

- The native inventory becomes 20 pages (with the Devices category of Q13,
  six categories) and a ceiling of 103 controls; the default facts still
  count 89 until the controls land, and each porting MR adds its group's
  real controls (matière, cadre, ressort) and keeps `cargo xtask ci` green.
- The Advanced page is delivered in small MRs by group (frame and matter
  geometry, material spring, extrusion when ported), each replacing a
  constant by a preference and proving it in the native tests and in the
  matrix `docs/workstreams/PORTAGE-MAQUETTE.md`.

  *2026-12-28 — Extrusion group's material spring (first increment):* the
  page exists (20 pages, 94 → 98 controls in the shell-surfaces build) with
  `Ressort de la matière` (Crisp/Soft/Quick/Heavy/Custom = Net/Souple/Vif/
  Lourd/Réglé) and, for `Custom`, `Raideur`, `Amortissement`, `Masse`
  (`MaterialSpringPrefs` in `surfaces.json`, bounds 50..1500 by 10, 0..120 by
  0.5, 0.2..5 by 0.1). The default is the native value before the choice
  (critically damped ω0 = 20 s⁻¹: stiffness 400, damping 40, mass 1). The
  shell's shared Dock/AppStack envelope now advances through `in-gnu6-core`
  `spring_step` with this `SpringConfig` (`gnos-ux-gpui` depends on
  `in-gnu6-core`; the reveal keeps its 20 → 22 ratio). The matter and frame
  groups and the three web-only controls remain to come.

  *2026-12-28 — Matière (Congé) and first frame controls (second
  increment):* `ShapePrefs` in `surfaces.json` makes three native constants
  preferences, defaulting to their constant value: `joint_fillet_px` 16..32
  (default 30, `shell_field_paint.rs` `JOINT_FILLET` — the shell field's
  smooth-union fillet), `frame_thickness_px` 4..24 (default 10,
  `BORDER_THICKNESS` — border sides, shell border, popout/panel frames, Deck
  edge gap) and `frame_rounding_px` 8..40 (default 25, `BORDER_ROUNDING` —
  hollow corners, members, shell border). `reference_bar::border_thickness()`
  and `border_rounding()` read the preferences in shell-surface builds and
  the constants otherwise; the Bar's own thickness stays `rail_width()`.
  Ratchet 98 → 101. Still to come: Matière › Arrondi, Marge autour des cartes,
  Retrait des cartes du bord; Cadre › Coins du trou; the three web-only
  extrusion-render controls.

  *2026-12-28 — Matière › Marge autour des cartes and Retrait des cartes du
  bord (third increment):* `ShapePrefs` gains `deck_gap_px` 4..10 (default 8,
  `deck::GAP` — the gap between cards) and `deck_pad_px` 4..24 (default 10,
  `deck::PAD` — the cards' inset from the Deck/screen edge). `deck::gap()`,
  `deck::pad()` and `deck::height()` feed the Deck's layout, wave, drag
  targets, shell-field hump and stack frame; the constants stay the
  defaults. Ratchet 101 → 103, reaching ADR-001's ceiling; Arrondi, Coins du
  trou and the extrusion-render controls remain (the next increment needs a
  ratchet decision because the ceiling is reached).

  *2026-12-28 — Cadre › Coins du trou (fourth increment):* `ShapePrefs`
  gains `hole_corner` (`Circular` default, `Continuous` a Lamé p = 4 curve);
  `gnos-ux-surface`'s `FieldBox` and `ShellField` and the shell's
  `ShellBorder` (distance, fillets, shadow inset) follow the corner shape.
  **ADR-005 re-baselines the ceiling to 105** for the eleven native controls
  (the three extrusion-render controls stay web-only); ratchet 103 → 104,
  with Arrondi the last native control.

  *2026-12-28 — Matière › Arrondi (fifth increment, operator decision):*
  `ShapePrefs.round_px` 6..12, default 10 (`panel_rail::RADIUS`, the corner
  radius of rail entries and module tiles); `panel_rail::radius()` feeds the
  AppStack/Settings rail entries, the Deck's module tiles, the Deck sheet
  rows, the overflow/workspace rows and the Bar keyboard ring. Ratchet
  104 → **105**: all 11 native controls of ADR-001 are live; the three
  extrusion-render controls stay web-only until the extrusion is ported.
- The French catalogue gains the page's texts through `tools/i18n.py
  --check`; no text is translated outside `crates/gnos-i18n/locales/fr.json`.
- SUR-012 holds in its spirit: the page is named by subject (the shell's
  material, geometry and motion), not a catch-all of implementation values;
  values that are not user decisions (tokens, defaults) do not enter it.
