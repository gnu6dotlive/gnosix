# Live run L14 (2026-12-04): Settings in the Deck's panel (DECK-PANEL-01, SETTINGS-DECK-01)

L14 ran `campaign/deck-panel-20261204` at `af90cd80` (PR #39) live, scene and profile authority together, on an empty
test profile store. Afterwards the deployed main binaries (`0b557242…`, `19949f43…`) were restored. Nothing else was
lasting:
- the real profile store did not change (`real-store-diff.txt`: empty);
- the pins store `deck.json` did not change during the run, and its backup was put back byte for byte;
- the keyboard did not change.

- **S0.** The gear opened Settings inside the Deck's envelope, not on a surface of its own at the edge. The Deck's row
  stayed visible, and the panel resized with Settings' pages.
- **S1.**
  - The magnifier switched the panel to the AppStack without closing it. Nothing jumped, and Settings did not
    reappear at the edge.
  - The gear switched back to Settings, and a second click on it closed the panel.
- **S2.**
  - Escape closed the panel.
  - Ctrl+, opened Settings in the panel.
  - A click outside the panel closed it.
  - The author noticed nothing wrong: no flicker, no overflow, no dead click.

**Receipts.**
- `GNOS_UX_DECK_PANEL content=settings op=show` ×8 and `content=none op=close` ×3.
- `GNOS_UX_DECK_MODULE module=gnosix.appstack op=activate` ×4.
- A switch to the AppStack does not record a close: the panel stays out.

**Files.** `receipts-s0-s2-filtered.log` is the run's receipt log with the 311 repeated
`GNOS_UX_UXE05_SETTINGS state=synced` lines removed (497 KB → 45 KB). The full log has sha256
`cf7c39d93db4a5ad895972f23c29ac8f25452967bb412d03c79432dd2212b8f7` and is kept outside the repository, in the session's
evidence copy.

**Note.** Settings emits `state=synced` in bursts while hosted, once per frame the panel resizes. This is harmless here,
but it is noisy.
