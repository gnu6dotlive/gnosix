# ADR-014 — Deck cache: drag a card to the handle, drag a row out to restore

- **Status:** accepted (V-006 follow-up, 2026-12-29: a running Deck card can
  be dragged onto the stash handle; a drawer row dragged outside the drawer
  is restored to the active workspace).
- **Keeps:** SUR-012 — no Settings page or control changes (21 pages /
  121 controls).

## Context

ADR-011/012/013 gave the stash a handle, an ordered drawer and drag
reordering of rows. V-006 still listed dragging a Deck card into the cache
and a drawer row out of it. The Deck's drag only started on cards with a
catalog entry, and its drop targets were the pin list, the unpin target and
launch; running cards backed by no desktop entry (`class:<class>`) could not
be dragged at all.

## Decision

1. **A running card can be carried**: `deck_press_moved` starts a drag when
   the card has a catalog entry **or** running windows; an entry-less
   running card (`class:<class>`) has only one valid target, the stash —
   everywhere else `drop_target` returns `Cancel` (it cannot be pinned or
   launched).
2. **`DropTarget::Stash`**: a card with at least one running window carried
   over the stash handle targets the stash. Because the carried card's slot
   leaves the row, the handle re-centres ~27 px left while dragging; the
   hot zone therefore reaches from 12 px left to 40 px right of the handle
   (`handle.x - 12 … handle.x + width + 40`) so a pointer heading for the
   handle keeps it. The handle's border turns primary while hot.
3. **Drop**: `drop_on_stash` picks the card's focused window, else its
   first, calls `stash_window(class, title)` and logs
   `GNOS_UX_DECK_DRAG state=drop key=… target=stash class=… outcome=Ok("stashed")`;
   the runtime refreshes and the card leaves the deck row for the handle.
4. **Drag a row out to restore**: when a drawer row drag (`StashRowDrag`)
   is released outside the drawer rectangle, that entry is restored with
   `restore_window` and the drawer closes; a release inside the drawer
   still reorders (ADR-013). Receipt:
   `GNOS_UX_STASH state=restore entry=… via=drag … outcome=Ok("restored:…")`.
5. **Tests**: `deck::drag::tests::a_running_card_dropped_on_the_stash_handle_targets_the_stash`
   covers the handle target, the hot zone, an entry-less running card
   cancelling away from it, a tile not stashing, and a pinned card with a
   running window targeting the stash.

## Consequences

- Nested Hyprland (`tools/nested-interact.sh` step 6c): after the reorder
  scenario leaves one window on the workspace and one in the cache, the
  restored `/tmp` card is dragged onto the handle:
  `GNOS_UX_DECK_DRAG state=target … target=stash`,
  `state=drop … target=stash … outcome=Ok("stashed")`, `count=2`; opening
  the drawer and dragging row 0 to the empty desktop logs
  `GNOS_UX_STASH state=restore entry=0 via=drag … outcome=Ok("restored:…")`
  and returns `count=1`; ending receipt
  `STASH_DRAG_OK card_to_stash=1 row_to_desktop=1 remaining=special:stash`,
  `INTERACT_OK`.
- Remaining under V-006: default Deck cards without pins (the mockup's
  pinned application cards when no profile pins exist).
