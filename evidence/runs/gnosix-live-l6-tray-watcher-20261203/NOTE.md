# Live run L6 (2026-12-03 11:34–11:37 EST)

**Setup:**

- The scene was release build `2d99e11b…` of main `f3831152` (#26, TRAY-02).
  It had the `component-lab`, `r12-production-client`,
  `r13-production-client` and `indicator-production-client` features and ran
  with `--review-native-rail`.
- The test store was the empty seed store, written by the service on first
  boot (`edge: left`) and kept in `store-test/`. It holds nothing from the
  author's real profile.
- One signal was sent.
- Afterwards:
  - the live scene was restored (`4e458df2…`), and its tray came back with 5
    items;
  - the unit configuration was unchanged;
  - the real stores were byte-identical;
  - the keyboard layout was unchanged throughout. The author confirmed both
    accented typing and the tray icons.

## Observed (OBSERVED, author's live session)

### T0, with no gesture (`tray-start-l6.log`)

- **The build of this tree serves the watcher.** It logged
  `GNOS_UX_TRAY_WATCHER state=serving` at 11:34:32.093, and `busctl` names
  the scene's own PID (3977327) as the owner of
  `org.kde.StatusNotifierWatcher`.
- **The applications registered their items with it.** Three came within
  3 ms; Steam and Blueman followed within 1.7 s.
- **The tray host found it.** The scene's tray host registered with the
  watcher: `HOST_REGISTERED … watcher=org.kde.StatusNotifierWatcher`.
- **The tray is available** on both outputs: `RECEIPT available=true items=3`,
  then 4, then 5.
- **The Bar laid out the Tray:**
  `BAR_MODULES … [{Workspaces};{Tray};{Clock};{StatusIcons};{Power}]`.
- No `GNOS_UX_TRAY_OBSERVER_ERROR` was logged. Every main build before #26
  logged one every 2 s (L4, L4-bis, L5).

### T1, Enter on the Tray (`tray-keys-l6.log`)

- 11:35:42.264: `BAR_KEYS state=start module=Workspaces`.
- 11:35:43.988: `focus module=Tray`.
- 11:35:51.555: `use module=Tray done=true`, then `stop reason=used`.
- 11:35:51.561: `GNOS_UX_TRAY_INTENT outcome=completed operation=Activate
  tone=Success`.

Enter activated the first item, as a primary click does. That item asked for
activation rather than a menu, so the menu path was not exercised.

## Not observed

- The menu path of Enter on a Tray item.
- The active-window route.
- Which application the activated item belongs to was not recorded.
