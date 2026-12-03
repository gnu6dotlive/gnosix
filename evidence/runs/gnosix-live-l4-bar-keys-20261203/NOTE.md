# Live run L4 (2026-12-03 08:18–08:29 EST)

**Setup:**

- The scene was release build `35e65c07…` of `e626088`: main `11bc8fe` plus
  the stop reasons and the idle wake. It had the `component-lab`,
  `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features and ran with `--review-native-rail`.
- The authority was built from the same commit and run by the real
  `in-gnu-os-profiles.service` through a runtime drop-in.
- The test store was a copy of the author's real store
  (`test-store-copied.sha256`). The copy itself is not kept here: it is the
  author's profile and output identities.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was unchanged throughout, and the author confirmed
    accented typing.

## Observed (OBSERVED, author's live session; `bar-keys-l4.log`)

- **The release after 30 s without a key.** Twice, with no key after the
  start: `state=stop reason=idle after_key_ms=30001` and `…=30002`, each 30 s
  after `state=start`.
- **Enter on a module.** The focus went Power → Workspaces → Clock →
  StatusIcons. Then `use module=StatusIcons done=true`, and
  `stop reason=used`.
- **Escape:** `stop reason=escape`.
- **A second signal:** `stop reason=signal`, several times.
- **Each stop line named a reason that matches what was done.**

## Not observed

- **The tray route.**
  - The profile names the Tray, but the focus never reached it: the Tray
    was not laid out on the Bar.
  - That no tray item was present is a HYPOTHESIS.
- **The 30 s counted from a later key.** Both attempts (K4) were cut short
  by a second signal sent too early.
- **A press giving the keyboard back.** A press in the middle of the desktop
  did nothing, and the author then used Escape.
  - The cause, found in source: the scene hears presses only on its own
    surfaces, and the desktop layer took input only on its modules.
  - The follow-up commit has the bare desktop take presses while the Bar
    holds the keyboard. That fix is not observed live.
- **K5.**
  - The author saw the focus disappear after 1–2 s.
  - The journal shows the drive held until the second signal, 7.9 s after
    the start.
  - The cause of what was seen is not known.

The operator's harness sent several second signals before the author had
answered (K2, K4, K5, K6). Those steps say nothing about their intended
release.
