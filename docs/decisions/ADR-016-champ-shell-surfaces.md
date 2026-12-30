# ADR-016 — Attached Deck surfaces in the shell field: sheet, stash drawer

- **Status:** accepted (V-007 follow-up, 2026-12-29: the Deck's stash drawer
  enters the shell field; the action sheet, popouts and Settings membership
  are locked by field topology tests).
- **Keeps:** SUR-012 — no Settings page or control changes (21 pages /
  121 controls).

## Context

SHELL-FIELD-01 made the frame, Bar, popouts, drawers, Settings and the fused
Deck one signed-distance field with a fillet at every joint. The audit for
V-007 showed that the Bar context menu and Done pill were explicit members,
and that the Deck's action sheet already rides `DeckShape::tab` and
`deck_members`; popouts and Settings are `member` / `member_flush` inputs.
The stash drawer — attached above the Deck handle since ADR-012 — was still
painted as an opaque rounded box with its own background and border, the last
attached surface outside the field.

## Decision

1. **The stash drawer is a field member.** `stash_drawer_member(drawer, base,
   grows_up)` returns the drawer's rounded box (radius `panel_rail::radius()`)
   extended through the gap into the Deck base by its radius, so the field
   joins it to the Deck with the same fillet as the frame. The member is
   added only while the drawer is painted (open, upright Deck, no Settings or
   AppStack) and the Deck is fused (`DeckForm::Fused`, the default).
2. **Painting follows the field.** `deck_dock` takes `field_painted` (true
   when the field carries this Deck); when true the drawer paints only its
   cards and padding, without its own background or border. When the Deck is
   apart or the material has its own opacity, the previous own hull remains.
3. **Observability.** `GNOS_UX_STASH_DRAWER …` now ends with
   `extrusion=field` (or `own`), so the nested harness records which path was
   taken.
4. **Tests (`shell_field_paint::tests`)**:
   - `a_stash_drawer_reaches_back_into_the_deck` (both growth directions);
   - `a_fused_deck_and_its_stash_drawer_are_one_field_piece` (shell field
     topology: one component, one hole, one contour loop);
   - `a_deck_action_sheet_is_one_field_piece_with_the_frame` (event-horizon
     check for the sheet path already in `deck_members`);
   - `a_bar_popout_joins_the_frame_as_one_field_piece` and
     `a_settings_drawer_flush_with_the_frame_joins_it_and_an_inset_one_does_not`
     (popouts and Settings membership, with the non-flush fallback).
5. `tools/nested-interact.sh` records `14a-deck-sheet.png` while the card's
   action sheet stands open, before choosing « Ranger dans la cache ».

## Consequences

- Nested Hyprland (`tools/nested-interact.sh`): the drawer opens with
  `extrusion=field`; the full scenario still ends `STASH_OK …`,
  `STASH_DRAG_OK card_to_stash=1 row_to_desktop=1 remaining=special:stash`,
  `INTERACT_OK`. Captures: `14a-deck-sheet.png` (sheet fused to the Deck
  contour), `14b-stash-drawer.png` (drawer joined to the Deck base).
- The surface-material setting for popouts keeps its documented fallback:
  a surface with its own opacity leaves the field and paints its own hull.
- Remaining under V-007: Bar/envelope visual polish and the Q9 visual gaps
  (clock truncation, Bar module composition, wallpaper/material), tracked by
  **C-001**.
