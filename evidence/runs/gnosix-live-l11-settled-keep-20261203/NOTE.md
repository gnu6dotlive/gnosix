# Live run L11 (2026-12-03): after fast rotations, Keep writes what the screen shows (DISPLAY-02B)

L11 swapped one binary, `gnos-ux-scene`: a release build of main `914a89be` (#34). The profile authority and the real store
did not change (`real-store-diff.txt`: empty). Afterwards the live binary `4e458df2…` was restored.

**Before.**
- The LG was at transform 3 and the Acer at 0 (`l11-mon-before.txt`).
- The kept file left by L10 said 3 for both (`l11-displays-before.json`).

## S0, start

The scene applied the kept file:
`GNOS_UX_DISPLAY_RESTORE state=applied kept=2 applied=1 unchanged=1`.
The Acer turned to 270° (`mon-s0.txt`), and the author had been told it would.

## S1, five fast rotations, then Keep

- The author stepped the Acer 270° → 0 → 90 → 180 → 270 → 0, with clicks 0.6–2 s apart (15:26:45–49), then pressed Keep
  (15:26:50).
- Each change logged `display=applied outcome=Ok(()) settled=true`: five lines `settled=true`, none `settled=false`
  (`receipts-s1.log`).
- The kept file says 3 for the LG and **0** for the Acer, as the screen showed (`displays-s1.json`). L10 had kept 3 in
  the same case.
- The author: "Oui, 0°" (the screen upright, Settings at 0°).

## S2, a restart

The scene logged `applied=0 unchanged=2`, and the outputs matched the ones before.

## After

The live binary was restored, and the outputs matched the ones before; the fallback command was not needed. The kept file on the
station now describes the real layout (LG 3, Acer 0).

The run did not reach `keep_pending`: Keep came 1.4 s after the last change had settled.
