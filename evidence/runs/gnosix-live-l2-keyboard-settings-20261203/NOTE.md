# Live run L2 (2026-12-03 04:14–04:50 EST) — stopped at P3

**Setup:**

- The scene was a release build of main `d86bf70`, with the
  `component-lab`, `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features, run with `--review-native-rail`.
- The authority was built from the same commit and run by the real
  `in-gnu-os-profiles.service` through a runtime drop-in pointing at empty
  stores.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the keyboard layout was back to its values before the run;
  - the real stores were byte-identical.

## Observed (OBSERVED, author's live session)

- **First boot provisioned the compiled-in seed.** The test store holds
  `"edge": "left"` (`firstboot-edge.txt`). This is the fix for the defect
  found by L1-bis, now observed live.
- **The keyboard reconcile at start** logged
  `IN_GNU_OS_KEYBOARD outcome=no_preference trigger=start`, and the layout
  was unchanged.

## What stopped it

- The author could not reach Settings. They saw an empty strip at the left
  edge, with no modules and nothing that responded.
- **The cause, found afterwards in source:**
  - The seed asks for a hover-revealed Bar
    (`persistent: false`, `show_on_hover: true`).
  - The native rail touches its edge, so the grammar gives it no sensing
    region.
  - The hidden body is not input either, so nothing could reveal the rail.
- The fix is PR #18 (`72dcc6a`). Run L2-bis
  (`gnosix-live-l2b-rail-reveal-keyboard-20261203/`) observed it.
