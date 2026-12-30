# ADR-012 — Deck cache: the drawer lists the stashed windows in order

- **Status:** accepted (V-006 follow-up, 2026-12-29: the handle now opens a
  drawer listing every stashed window in put-away order; a row restores
  that window).
- **Keeps:** SUR-012 — no Settings page or control changes (21 pages /
  121 controls).
- **Presentation superseded (2026-12-30):** ADR-020 replaces the list rows
  with titled cards at the Deck's form and face in a wrapping grid; the
  order, click-to-restore and receipt contract stay.

## Context

ADR-011 gave the Deck a stash handle that restored the last stashed window
directly. The mockup's handle opens a drawer listing the windows put away in
order (`gnu6/desk`, `render/view.js` Q-42: `renderDrawer`, `stashList`), each
row restoring its window. V-006 listed that ordered drawer as remaining.

## Decision

1. **`product_stash::StashDrawer` keeps the order**: `sync` keys each
   observed stash window by its `SurfaceId` bytes, drops keys no longer in
   `special:stash`, appends newly observed windows, and returns
   `StashEntry { key, class, title, colour }` in that order (the handle's
   last five slices use the same entries through `handle_from_entries`).
2. **The handle toggles the drawer** (`stash_drawer_open` in the scene):
   `GNOS_UX_STASH state=drawer open=true|false`; an outside primary press
   closes it (`reason=outside`) and consumes the press, like the mockup's
   light dismiss.
3. **The drawer is a panel attached to the handle**: width 220 px, one
   30 px row per entry above the Deck when it grows up (below otherwise),
   right edge aligned with the handle (`drawer_rect` / `drawer_row_rect`),
   a colour dot and the window's title (class when untitled); an empty
   stash says « The stash is empty ». Its rectangle joins the scene's input
   region.
4. **A row restores that window**: `restore_window_lua(class, title)` finds
   the matching window in `special:stash` and moves it to the active
   workspace with `follow = true`; receipt `GNOS_UX_STASH state=restore
   entry=<i> class=… title=… outcome=…`. The drawer then closes.
5. **Receipt**: `GNOS_UX_STASH_DRAWER state=open|closed count=… rect=…
   rows=[{i class=… title=… rect=…}]` when the drawer's geometry or content
   changes.

## Consequences

- Tests: `product_stash` (`the_drawer_keeps_stash_order_and_restores_one_entry`:
  order preserved across observations, append/prune, handle slices, drawer
  and row rects, Lua escaping) and the existing handle/sheet tests.
- Nested Hyprland (`tools/nested-interact.sh` step 6): a `weston-terminal`
  window is stashed from its card sheet, the handle is pressed, the drawer
  logs `GNOS_UX_STASH_DRAWER state=open count=1 rows=[{0 …}]`, a press on row
  0 restores the window to workspace `1` (`entry=0`, `restored:…`), ending
  `STASH_OK stashed=special:stash restored=1 handle=1 drawer=1`; capture
  `14b-stash-drawer.png` shows the drawer above the Deck.
- ADR-013 supersedes the reorder part of the remaining list (drawer rows
  reorder by drag). Remaining under V-006: dragging a Deck card onto the
  handle / a row out to restore, and default Deck cards without pins.
