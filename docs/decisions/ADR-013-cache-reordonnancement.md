# ADR-013 — Deck cache: reorder by dragging a drawer row

- **Status:** accepted (V-006 follow-up, 2026-12-29: the cache drawer's rows
  can be dragged vertically to change their order; a plain press still
  restores the entry).
- **Keeps:** SUR-012 — no Settings page or control changes (21 pages /
  121 controls).

## Context

ADR-012 gave the cache drawer an ordered list of stashed windows with
per-entry restore. The mockup's Windows management exposes a stash order
(`reorderStash(wm, id, to)` in `gnu6/desk`, `wm/wm.js`), and V-006 listed
reordering as remaining.

## Decision

1. **The order model moves entries**: `StashDrawer::move_entry(from, to)`
   removes the key at `from` and inserts it at `to` (clamped); the next
   `sync` keeps that order across observations. A pure test covers order
   preservation, append/prune, moves and out-of-range calls.
2. **A drawer row is pressed, dragged and released**: `deck_pointer_down`
   records `StashRowDrag { from, start, pointer, target, moved }` on a row;
   `deck_pointer` tracks the pointer, marks the drag after the Deck's
   `DRAG_SLOP` (6 px), and computes the target row from the pointer's
   vertical position among the drawer rows; `deck_pointer_up` commits
   `move_entry(from, target)` when moved, or calls `restore_window` when
   not moved (the click-to-restore behaviour of ADR-012 is preserved).
   Escape cancels a drag.
3. **Feedback while dragging**: the source row dims (40 % opacity) and the
   target row takes a 2 px primary border; the drawer's geometry does not
   move. Receipt on commit: `GNOS_UX_STASH state=reorder from=… to=… order=[…]`
   (or `changed=false`), and the following `GNOS_UX_STASH_DRAWER` line
   carries the new row order.

## Consequences

- Nested Hyprland (`tools/nested-interact.sh` step 6): two
  `weston-terminal` windows (one in `/tmp`, so its title differs) are in the
  drawer (`count=2`); dragging row 0 onto row 1 logs
  `GNOS_UX_STASH state=reorder from=0 to=1 order=[/tmp - fish;…]`; clicking
  row 0 then restores the `/tmp` window to workspace `1` while the other
  stays in `special:stash`; ending receipt
  `STASH_OK stashed=special:stash restored=1 title2_restored=1 drawer=1
  reorder=1 remaining=special:stash;1`, capture `14c-stash-reordered.png`.
- Remaining under V-006: dragging a Deck card onto the handle to stash it
  (and a stash row out to restore), and default Deck cards without pins.
