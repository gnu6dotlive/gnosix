# Live run L10 (2026-12-03): the kept display layout, applied again at scene start (DISPLAY-02)

L10 swapped one binary: `gnos-ux-scene`, a release build of main `848aa35f` (#33). The profile authority and the real store
did not change (`real-store-diff.txt`: empty). Afterwards the live binary `4e458df2…` was restored. Timestamps are in
`T0`–`T3.txt`. Every display receipt, with its time, is in `display-receipts-timed.log`.

## Before

- The LG (HDMI-A-1) was at transform 3 and the Acer (DP-2) at transform 0 (`l10-mon-before.txt`).
- There was no `displays.json`.
- At start, the new scene logged `GNOS_UX_DISPLAY_RESTORE state=no_layout`, and the outputs were unchanged.

## S0, keeping a rotation in Settings › Display

- The author's first try took four rotation steps, which brought the Acer back to 0°. One more step and a second Keep
  gave the Acer at 90° (transform 1).
- `displays.json` named both screens by description. `displays.lua` held two `desc:` lines (`displays-s0.*`).

## S1, after a reset like a reboot's

- The Acer line from `hyprland.lua` was applied by hand (transform 0). Then the scene was restarted.
- The scene logged `state=applied kept=2 applied=1 unchanged=1 absent=0 ambiguous=0 failed=0`.
- The Acer was at 90° again (`MON-AS-KEPT`). The author: "Oui, 90°".

## S2, a second restart

- The scene logged `applied=0 unchanged=2`, and the outputs did not change.

## S3: a defect

- The author stepped the Acer from 90° back to 0° (1→2→3→0) and kept it. Hyprland showed transform 0.
- The kept file recorded transform **3** for the Acer (`displays-s3.json`), and the next restart applied 3.
- **Cause, read from the receipts:**
  - All three applications returned `Ok` between 13:56:44.35 and 13:56:45.86, and Keep came two seconds later.
  - After each change, the scene read the outputs back 8–15 ms after `hyprctl eval` returned. Hyprland had not yet made
    the last change, so the read still showed 3.
  - Settings then showed 270° while the screen was at 0°, and Keep wrote the value shown.
- **Fix (source-qualified, not yet observed live):**
  - A change is read back again every 50 ms, for up to 1 s, until Hyprland shows it (`settled=` in the receipt).
  - Keep writes a fresh read taken when it is pressed, not the last value shown.
  - A Keep that comes while a change is still applying waits for it (`display=keep_pending`).

## Left on the station

`~/.config/gnosix/displays.json` still says transform 3 for the Acer. The restored live binary does not read the file. The
Acer was put back to 0 by the one allowed command (`mon-final-diff2.txt`: empty). The file must be rewritten (one Keep with
the fixed build) before a build that reads it is deployed.
