# Live run L7 (2026-12-03 12:09–12:16 EST)

**Setup:**

- The scene was release build `d540da0a…` of main `246dfbf4` (#28, BAR-03A).
  It had the `component-lab`, `r12-production-client`,
  `r13-production-client` and `indicator-production-client` features and ran
  with `--review-native-rail`.
- The test store was the empty seed store, written on first boot. The seed
  sets the Bar on the left, shown on hover (`persistent: false`,
  `show_on_hover: true`), with no `reveal_reserves`. During V2 it gained
  `reveal_reserves: true` from Settings. It is kept in `store-test/` and
  holds nothing from the author's real profile.
- No keyboard signal was sent.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was unchanged throughout.

## Observed (OBSERVED, author's live session)

- **At rest, the hidden Bar reserves nothing.** After start, the last
  reservation lines are `edge=top zone=0` (`reservation-start-l7.txt`).
- **V1, the default: a Bar shown on hover reserves nothing while out.** The
  author pushed the pointer to the left edge and the Bar came out ("fait").
  No `GNOS_UX_SCENE_RESERVATION_APPLIED` line was logged from T1 until V2
  (`reservation-v1.txt` is empty).
- **V2, the choice: Settings › Bar › "Reserve space when shown".**
  - It wrote `reveal_reserves: true` to the test store.
  - From then on, every time the Bar came out, `edge=left zone=44` was
    applied, and every time it went back, `zone=0`. This happened five
    times (`reservation-v2.txt`).
  - The author saw the window shift and come back ("oui").

## Not established

- **That the windows stay still under the overlaid Bar.** The positions
  were read with `hyprctl activewindow`. The active window changed between
  the captures, both in V1 (sizes 1061×1062, 419×1062, 1141×1872) and
  in V2, so the positions cannot be compared.
  - The author gave no words on the overlay in V1.
  - What V1 shows is the reservation only: none was applied.
- **The exact 44 px shift of a window in V2.** This is for the same
  reason.

## Defect observed

At start, before the profile's Bar preferences reached the scene, two
frames applied `edge=left zone=60` (epoch 1). Then `zone=0` followed
(epoch 4). So a new scene briefly reserves the rail's full extent, and the
windows may move once, before a Bar shown on hover takes effect. This is
recorded, not fixed.
