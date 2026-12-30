# ADR-011 — The Deck's cache (stash): special workspace, handle and action

- **Status:** accepted (V-006 first slice, 2026-12-29: the stash is real —
  observed in Hyprland, reachable from a card's sheet, drawn and restored
  from the Deck's handle).
- **Keeps:** SUR-012 — no Settings page or control changes (21 pages /
  121 controls).

## Context

The mockup keeps put-away windows in Hyprland's hidden special workspace
`special:stash` (`gnu6/desk`, `wm/wm.js` `STASH`, `render/view.js` Q-42): a
window's card sheet offers « Ranger dans la cache », the Deck draws a handle
beside its row (a slice per stashed window) and a press on the handle gives
the window back. The native side had neither a special-workspace observation
nor a handle.

Hyprland 0.57 emits special workspaces **without `id`** (`{"address":
"special:stash", "type": "special", "name": "special:stash"}`) and clients
carrying one without a numeric workspace id; the semantic observation
rejected those, so stashing a window broke the product's topology.

## Decision

1. **`gnosix-hyprland::semantic` admits special workspaces**: a workspace
   object with `type = "special"` and a non-empty `name` is keyed by name
   (`WorkspaceKey::Special`), gets a session-scoped `WorkspaceId`, hidden and
   unfocused visibility, and no numeric binding; clients whose workspace has
   no `id` resolve through their workspace's `type`/`name`. Numeric
   workspaces and execution bindings are unchanged.
2. **`product_scene` separates the cache from live cards**: windows whose
   workspace is `special:*` go to `ProductContent.stashed_applications`
   (exposed by `ProductRuntime::stashed_applications`) instead of
   `applications`; the workspace manager targets omit `special:*`
   workspaces, so the Workspaces panel and Deck never list the cache as a
   live workspace.
3. **`product_stash`** is the pure model and the Hyprland action:
   - `handle_model(&[ProductApplicationContent]) -> StashHandle` (count and
     the last five slices' colours, one stable palette colour per class);
   - `stash_lua(class, title)` moves the matching running window (by class
     and title, skipping already-stashed windows) to `special:stash` with
     `hl.dispatch(hl.dsp.window.move({ …, follow = false }))`;
   - `restore_lua()` finds the last window in `special:stash` and moves it
     back to the active workspace (`follow = true`);
   - `stash_window` / `restore_latest` run the Lua through `hyprctl repl`,
     keeping Hyprland the window manager; a receipt reports the outcome.
4. **The card sheet gains « Put in the stash »** (`SheetItem::Stash`):
   one row for the running card, targeting its focused window else its
   first; choosing it calls `stash_window` and prints
   `GNOS_UX_DECK_SHEET_ACTION … action=stash`.
5. **The Deck paints the handle** just right of its base (`handle_rect`):
   a 18 × 48 pill, faint grip dots when empty, up to five coloured slices
   when windows are stashed; the same rect joins the layer's input region
   and a primary press on it calls `restore_latest`. A receipt
   `GNOS_UX_STASH state=observed count=… slices=… rect=…` reports the
   handle, and `GNOS_UX_STASH state=restore outcome=…` the press.

## Consequences

- **Verified in nested Hyprland** (`tools/nested-interact.sh` step 6): a
  `weston-terminal` window appears as a running Deck card, its sheet lists
  `window:0;stash:0`, choosing it moves the client to `special:stash` while
  the product stays `READY`/`HEALTHY` and logs `GNOS_UX_STASH state=observed
  count=1`, the handle's press restores the window to workspace `1`
  (`GNOS_UX_STASH state=restore outcome=Ok("restored:…")`, then count 0);
  capture `14-stash-handle.png` shows the handle slice.
- Tests: `gnosix-hyprland` semantic test for a no-`id` special workspace and
  its client; `product_stash` (handle model/slices, Lua escaping/scripts);
  `deck::sheet` (stash row and heights); existing suites unchanged.
- **Remaining under V-006**: the drawer listing every stashed window in
  order (the handle currently restores the last one), reordering, dragging
  a window into/out of the stash, and default Deck cards without pins.
