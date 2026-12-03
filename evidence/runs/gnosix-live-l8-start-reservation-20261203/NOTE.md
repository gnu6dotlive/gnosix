# Live run L8 (2026-12-03 12:38–12:42 EST)

**Setup:**

- The scene was release build `4f63a868…` of main `f2e8ae0c` (#30,
  BAR-03B). It had the `component-lab`, `r12-production-client`,
  `r13-production-client` and `indicator-production-client` features and ran
  with `--review-native-rail`.
- The test store was the empty seed store, kept in `store-test/`. The Bar is
  on the left and shown on hover. The store holds nothing from the author's
  real profile.
- No keyboard signal was sent.
- One window was followed by its Hyprland address (`0x5571b19f4cc0`, read
  once at the gate), not as "the active window".
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was unchanged throughout.

## Observed (OBSERVED, author's live session)

- **S0, first start: nothing is reserved before the profile's read**
  (`start-s0.log`).
  - 12:39:07.824: both scenes' first frames applied `edge=top zone=0`.
  - 12:39:07.896: the profile settled (`GNOS_UX_BAR_PROFILE_SETTLED`,
    status `Current`).
  - No `zone>0` line was logged. L7 had `zone=60` for two frames
    (`…-l7-hover-overlay-20261203/`).
- **S1, a restart of the scene with the window open** (`restart-s1.log`):
  - the same: `zone=0` at 12:39:50.376, then settled at 12:39:50.438, and no
    `zone>0`;
  - the window stayed at `at=[160,934] size=[1141,1872]` before, 1 s after
    and 8 s after the restart (`win-s0.txt`, `win-s1-1s.txt`,
    `win-s1-8s.txt`).
- **S2, the Bar out at the left edge:**
  - the same window was still at `[160,934]` / `1141×1872`
    (`win-s2-out.txt`);
  - no reservation line was logged (`reservation-s2.txt` is empty);
  - the author: "non pas bougé".

## Not explained

After S2, once the pointer had gone back to the window, the same window read
`at=[19,599] size=[1422,2542]` (`win-s2-after.txt`).

- It is the same address, on the same workspace and monitor.
- No reservation was applied at any point in S2, so the Bar's reservation
  did not cause it.
- What did is not known. A tiling change on the workspace, such as another
  window closing, is a hypothesis, not checked.
- The author did not say whether the Bar passed over the window, only that
  the window did not move.
