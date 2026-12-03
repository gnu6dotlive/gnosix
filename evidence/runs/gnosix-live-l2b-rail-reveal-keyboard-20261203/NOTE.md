# Live run L2-bis (2026-12-03 04:47–06:22 EST)

**Setup:**

- The scene was release build `0db0d74a…` of `72dcc6a`: main `d86bf70`
  plus the native-rail reveal fix, merged as #18. It had the
  `component-lab`, `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features and ran with `--review-native-rail`.
- The authority was `121a3c37…`, built from the same commit and run by the
  real `in-gnu-os-profiles.service` through a runtime drop-in pointing at
  empty stores.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was put back with `hyprctl eval` to its values
    before the run (`ca` / `fr` / no options), and the author confirmed
    accented typing.

## Observed (OBSERVED, author's live session)

**First boot:**

- The seed was provisioned with `"edge": "left"`.
- The start reconcile logged `outcome=no_preference trigger=start`, and the
  layout was unchanged.

**The hidden rail (#18):**

- **R2–R4.** The seed's Bar started hidden. It appeared when the pointer
  reached the left edge, stayed while the pointer was on it, and hid when
  the pointer moved away, on both outputs.
- Each reveal reserved the rail's 44 px (`RESERVATION_APPLIED zone=44`), and
  each hide gave it back (`zone=0`), so windows move with every reveal
  (`r1234-journal.log`).
- **R1.** While the rail was hidden, the author still saw an empty strip at
  the left edge. Its cause is not known.

**Settings → Language & input (#16, #17):**

- **S1.** The page read the profile's layout as "the compositor's"
  (`keyboard_read outcome=current`).
- **S2.**
  - Searching `canada leg` listed `French (Canada, legacy) · ca fr-legacy`.
  - Choosing it reported "saved and applied to the keyboard".
  - The authority logged
    `outcome=applied layout=ca variant=fr-legacy prior_variant=fr trigger=settings`.
  - Hyprland read `ca` / `fr-legacy`, and the profile was at revision 3.
- **S3.**
  - Choosing `French (Canada) · ca` was applied: Hyprland read `ca` / empty,
    and the profile was at revision 5.
  - On the way there, one more pick, `fr latin9_nodeadkeys`, was written and
    applied (06:17:30). That accounts for revision 4. Each pick was applied
    exactly as sent.
- **S4.**
  - Clearing the layout reported "cleared; the compositor keeps the layout
    it has".
  - The authority logged `outcome=no_preference trigger=settings`.
  - Hyprland was unchanged (= S3), and the profile was at revision 6.
- **S5.** Escape closed the list. Arrows and Tab still moved through
  Settings.

## Not observed

- **K2, the Bar's Tray route.**
  - The run used Workspaces: `use module=Workspaces done=true`.
  - The signal was sent a second time before the author had answered.
- **K5, the 30 s release.**
  - The Bar keys stopped after about 16 s.
  - In source, a stop before the idle limit comes only from a second signal
    or from a press. So this run does not show the idle release.
  - The `state=stop` line does not say why it stopped.
- **Which way the author opened Settings.** It was either a status popout
  or `Ctrl+,`; the report does not separate them.
