# Live run L4-bis (2026-12-03 08:47–08:55 EST)

**Setup:**

- The scene was release build `425a625a…` of `874ae8e`: main `11bc8fe` plus
  the stop reasons, the idle wake and desktop presses (PR #23). It had the
  `component-lab`, `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features and ran with `--review-native-rail`.
- The test store was a copy of the author's real store. The copy is not kept
  here.
- One signal was sent per step.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was unchanged throughout, and the author confirmed
    accented typing.

## Observed (OBSERVED, author's live session; `bar-keys-l4b.log`)

- **The 30 s counted from a later key (K2, redone):**
  - `state=start` at 08:51:25.362;
  - `focus module=Workspaces` at 08:51:28.714;
  - `stop reason=idle after_key_ms=30001` at 08:51:58.715.
  - The release came 30 s after the key, 33 s after the start.
- **The release after 30 s with no key (K3):** `reason=idle after_key_ms=30002`.
- **Escape (K4):** `reason=escape`. The author watched the Bar for 10 s
  first and saw the focus stay.
- **Enter on a module (K1):** `use module=StatusIcons done=true`, then
  `reason=used`.
- **The desktop took presses while the Bar held the keyboard.** Every
  `state=start` came with `GNOS_UX_DESKTOP takes_presses=true`, and every
  stop with `takes_presses=false`.

## Not observed

- **A press on the bare desktop giving the keyboard back (K3).**
  - The author pressed on the desktop. The release came by `idle`, not
    `press`.
  - The desktop logged nothing about presses in this build, so where the
    press went is not known. It may have landed on a window or on the other
    output, or not reached the desktop layer.
  - The follow-up commit logs every press the desktop hears
    (`GNOS_UX_DESKTOP press at=[…] takes_presses=…`).
- **The tray route (K1).**
  - The focus went Power → Workspaces → Clock → StatusIcons.
  - `GNOS_UX_BAR_MODULES` lists no Tray: it was not laid out.
  - Whether an application with a tray icon was running is not known; none
    was named.
