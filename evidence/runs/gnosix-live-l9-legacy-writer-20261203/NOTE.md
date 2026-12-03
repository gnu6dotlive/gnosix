# Live run L9 (2026-12-03): the end of the competing keyboard writer at login (issue #10)

**Operator decision (2026-12-03):** disable the legacy engine unit
`in.gnu.os.service`. It is a binary from 2026-09-20 in `~/.local/bin`,
outside this repository. At login it re-wrote the keyboard layout from its
own configuration file. Nothing was deleted, and
`systemctl --user enable --now in.gnu.os.service` brings it back.

## L9a, the disable (12:50:45)

- **Before** (`unit-before.txt`, `reverse-deps.txt`, `bus-names-before.txt`):
  - the unit was active and enabled, wanted by `graphical-session.target`;
  - it held `org.gnosis.Engine` and
    `org.freedesktop.impl.portal.desktop.gnosis`;
  - no portal file wires that backend (`portal-files.txt`).
- **The command:** `systemctl --user disable --now in.gnu.os.service`,
  exit 0.
- **After:**
  - the unit was `inactive` / `disabled`, and neither bus name was left;
  - the keyboard was unchanged (`ca` / `fr` / no options, repeat 35/250);
  - `gnos-ux-scene` and `in-gnu-os-profiles` were active, and Gnosix still
    served notifications;
  - the unit file, its binary and its configuration were byte-identical
    (`files.sha256`);
  - the author: everything fine (Bar, notifications, wallpaper, accents).

## L9b, the next login (13:14:46, after a reboot)

- The legacy unit stayed `inactive` / `disabled`, and its journal has no
  line since the login (`legacy-lines-login.txt`: 0).
- The one keyboard writer reported once (`keyboard-login.log`):
  `in-gnu-os-profiled: IN_GNU_OS_KEYBOARD outcome=no_preference`. The
  author's profile holds no layout preference, so nothing was written, and
  the compositor kept its own configuration.
- The keyboard after login matched the one before (`kb-login.txt`):
  `ca` / `fr` / no options, repeat 35/250.
- The author: keyboard, accents and screen fine; nothing missing.

## Notes

- **The missing `trigger=start`.** The line lacks it because the installed
  `in-gnu-os-profiled` (2026-12-03 00:46) predates that field. The source
  prints `{outcome} trigger=start` (`crates/in-gnu-os-profile-service/src/main.rs`).
- **Monitor rotation after the reboot.** It is unrelated to this run. The
  layout set in Settings › Display on 2026-12-02 had only ever been applied
  live: its file `~/.config/gnosix/displays.lua` is not loaded by the
  compositor's configuration. The author's `hyprland.lua` monitor lines
  were corrected by hand.
