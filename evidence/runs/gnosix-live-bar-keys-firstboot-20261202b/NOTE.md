# Live run L1-bis (2026-12-02 23:34–23:50 EST)

**Setup:**

- The scene was release build `cb110f67…` of 4274cde, with the
  `component-lab`, `r12-production-client`, `r13-production-client` and
  `indicator-production-client` features. `strings` counts: profile client
  1191, activation client 934, indicator client 1427.
- The authority was `a9515d35…`, run by the real `in-gnu-os-profiles.service`
  through a runtime drop-in pointing at empty stores.
- Afterwards:
  - the live scene was restored (`4e458df2…`);
  - the unit configuration was unchanged;
  - the real stores were byte-identical.

## Observed (OBSERVED, author's live session)

**First boot and handshake:**

- The identity registry was created with a single `registry_initialized`
  event.
- The profile was provisioned at revision 1.
- The scene receipted
  `GNOS_UX_UXE05_PROFILE status=Current revision=Some(1)`: it read the
  first-booted profile through the authority.
- A startup write (`GNOS_UX_SETTINGS_LIVE notification_prefs=sent`, with the
  Deck pins) took the store to revision 2. Attributing that write to the
  settings sync is a HYPOTHESIS; the revision count is observed.
- Four `GNOS_UX_BAR_KEYS state=move … outcome=SENT` took the store from
  revision 2 to revision 6, one revision per move.

**Keyboard, typed by the author:**

- The signal gives the Bar the keyboard.
- The arrows move the focus.
- Enter uses the module (`done=true` on StatusIcons and Workspaces) and gives
  the keyboard back.
- Shift + arrows commit the order to the profile.
- A second signal gives the keyboard back.

## Not observed

- **Tray, active window:** the profile lists both modules, but the Bar laid
  out neither (`GNOS_UX_BAR_MODULES`), so the keyboard could not reach them.
  The author saw tray icons, but no Tray module was ever focusable.
- **The 30 s release:** the K5 session stopped after 15 s because a second
  signal was sent during it, so the release timeout is not measured.
- **Protocol deviations, by the runner:**
  - K2 signalled twice;
  - extra moves in K4;
  - K5 re-signalled.

  Revisions and moves stay in one-to-one correspondence regardless.

## Defect found

The profile reported `edge=Some(Top)` with empty Bar preferences: the
authority had provisioned `DesktopPreferences::default()`, not the shipped
seed (`edge: left`). `resolve_seed()` looked for the seed at
`/usr/share/gnosix/profiles/` (which nothing installs) and then relative to
the working directory, and fell back silently. The fix compiles the seed in;
see `docs/workstreams/DEFAULT-PROFILE-BOOTSTRAP.md`. It has not been observed
live.
