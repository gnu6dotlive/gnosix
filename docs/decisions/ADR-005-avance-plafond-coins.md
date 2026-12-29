# ADR-005 — Advanced page ratchet re-baselined to 105; Coins du trou

- **Status:** accepted (operator decision, 2026-12-28: continue the Advanced
  page after !29; ADR-001's point 3 lets a later ADR re-baseline the ratchet
  once the web-only controls stay web-only).
- **Keeps:** SUR-012 — the ceiling is stated once, with the derivation.

## Context

ADR-001 brought Settings › Advanced back with 14 mockup controls and a
ceiling of 89 + 14 = 103. Three of those controls — « Style d'extrusion »,
« Le contenu » and « Rendu de la matière » — describe the web shell's
rendering path and are carried with the extrusion, not exposed natively
until it is ported; ADR-001's point 3 anticipated a later ADR re-baselining
the ceiling.

Meanwhile three other ADRs added controls outside Advanced: ADR-002 (Region,
+1), ADR-003 (Reduced motion, +1 in profile-client builds), ADR-004 (AppStack
behaviour, +3 in shell-surface builds). The live ratchet at !29 is therefore
89 + 1 + 1 + 3 + 9 = 103 with 9 of the 11 native Advanced controls landed.

The next native control is **Coins du trou** (Advanced › Cadre): the hole's
corners are a circle (exponent 2) or a continuous Lamé curve (exponent 4),
as the mockup's `topology/field.js` (`CORNERS = { circle: 2, continuous: 4 }`)
and `topology/material.js` define them.

## Decision

1. **The native Advanced ceiling is 105 controls** (the eleven native
   controls of ADR-001: Matière 4, Extrusion 4 [spring group; the two
   extruded-render controls are not native], Cadre 3 — plus the +5 controls
   of ADR-002/003/004 on top of the 89 baseline: 89 + 5 + 11 = 105). The
   three extrusion-render controls stay web-only; porting the extrusion will
   revise this ADR.
2. **Coins du trou is a preference of the shell's shape**
   (`ShapePrefs.hole_corner`, `Circular` by default, `Continuous` a Lamé
   curve with p = 4). `gnos-ux-surface`'s `FieldBox` gains
   `distance_with_corner` and `ShellField` carries the corner; the p-norm
   formula is the mockup's `join` (`||max(q, 0)||_p + min(q, 0) - r`).
   `ShellBorder` carries the corner and draws its fillets, shadow inset and
   hole distance with the Lamé parametrisation
   (`x = cx + r·sign(cos t)·|cos t|^(2/p)`), which is the circle at p = 2.
3. **The live ratchet constant is 104**; Arrondi is the eleventh native
   control and brings it to the 105 ceiling. *2026-12-28 — Arrondi
   (operator decision):* `ShapePrefs.round_px` 6..12, default 10
   (`panel_rail::RADIUS`, the native corner radius of rail entries and
   module tiles). `panel_rail::radius()` feeds the rail entries, the Deck's
   module tiles (`scale × radius`), the Deck sheet rows, the overflow and
   workspace rows and the Bar keyboard ring; ratchet 104 → **105**, the
   ceiling is reached and all 11 native Advanced controls are live.

## Consequences

- Ratchet 103 → 104 in `settings_pages.rs`; ceiling 105 recorded in
  `AGENTS.md`, ADR-001's addendum and the portage matrix.
- `fr.json` gains `Coins du trou`, `Circulaire`/`Continu` values and the
  mockup's explanation (495 entries, 0 unused).
- Tests: `gnos-ux-surface` (`continuous_corners_follow_the_lame_curve`),
  `gnos-ux-gpui` (`ShellBorder` continuous hole/fillets, `ShapePrefs`
  steps, the Advanced page's Hole corners line).
- Remaining: Matière › Arrondi (the last native control) and the three
  web-only extrusion-render controls.
