# Live run L12 (2026-12-04): the Deck v2's first slices (BAR-04B, DECK-FORM-01A)

L12 ran `campaign/deck-v2-20261204` at `d00b8641` (merged as #36) live, scene and profile authority together, on an empty
test store (the seed). The real store did not change (`real-store-diff.txt`: empty). Afterwards the deployed main binaries
(`0b557242…`, `19949f43…`) were restored.

- **S0, the default form.** The author: one material. The Deck rests on the frame, with no outline of its own and no gap
  under it, and its hump rises out of the same material.
- **S1, Settings › Deck › "Deck form".** One step gave "A separate shape": the Deck stood 16 px off the frame with its own
  outline. Two more steps gave "Default", and it rested on the frame again. The test store kept no `deck_form`
  (`store-form-s1.txt`: empty).
- **S2, "Hide until the pointer reaches its edge".**
  - Set to On, the Deck slid out through its edge.
  - It came back when the pointer reached the edge, stayed while the pointer was on it or the AppStack was open, and left
    again afterwards.
  - Receipts: `GNOS_UX_DECK_REVEAL` hidden ×6, visible ×4 (`receipts-s1-s2.log`). Hidden counts once per scene, plus the
    hides after the AppStack closed.
  - Set back to Default, the Deck stayed visible, and the store kept nothing (`store-final.txt`: empty).
- The keyboard did not change.

**What the author also noticed.** The Deck has neither an AppStack button nor a Settings button. Asked to look at the
restored main scene, the author saw neither there either. So BAR-04B and DECK-FORM-01A did not remove them. They have been
missing since main replaced the archive scene on 2026-12-03, and the Deck's modules (DECK-MOD-01) bring them back.

**Notes:**
- The contract's grep expected `GNOS_UX_SETTINGS_LIVE` lines for the profile changes. Those changes appear as
  `GNOS_UX_UXE05_PROFILE` revisions 2→12 instead.
- Iceman's report called #36 a draft that was not merged. It had been merged at 18:03 UTC that day.
