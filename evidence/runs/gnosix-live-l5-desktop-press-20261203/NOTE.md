# Live run L5 (2026-12-03 10:44–10:52 EST)

**Setup:**

- The scene was release build `f14e5361…` of main `1ca3e05` (#23 and #24). It
  had the `component-lab`, `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features and ran with `--review-native-rail`.
- The test store was the empty seed store. The service wrote it on first boot
  (`edge: left`), and it is kept in `store-test/`. It holds nothing from the
  author's real profile.
- One signal was sent per step.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged (`unit-diff.txt` is empty);
  - the real stores were byte-identical (`real-store-diff.txt` is empty);
  - the keyboard layout was unchanged throughout (`kb-restored-diff.txt` is
    empty).

## Observed (OBSERVED, author's live session; `desktop-press-l5.log`)

- **D0, the baseline.** The author pressed on the desktop clock with no
  signal sent. The press was logged as
  `GNOS_UX_DESKTOP press at=[284,1662] takes_presses=false` at 10:48:51.358,
  and nothing else followed. The desktop hears a press on its modules, and
  the press releases nothing while the Bar does not hold the keyboard.
- **D1, a press on the bare desktop gives the keyboard back.** This is the
  redo, signal at 10:50:19:
  - 10:50:19.721: `BAR_KEYS state=start module=Workspaces` and
    `DESKTOP takes_presses=true`;
  - 10:50:32.774: `DESKTOP press at=[745,1974] takes_presses=true`;
  - 10:50:32.782: `BAR_KEYS state=stop reason=press after_key_ms=13061`, 8 ms
    after the press, then `DESKTOP takes_presses=false`.

## Not a press on the desktop

The first D1 attempt (signal at 10:48:57) ended
`stop reason=idle after_key_ms=30001` at 10:49:27. No `DESKTOP press` line
was logged, so that press never reached the desktop layer. It probably landed
on a window, since the layer lies under every window. As the protocol
required, no second signal was sent, and the 30 s gave the keyboard back.

## Still not observed

- The tray and active-window routes (L4, L4-bis: neither module was laid out).
- A press in an application window. It is not the shell's to see; the 30 s
  cover it.
