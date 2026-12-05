# gnosix — current status

The public claim boundary for Gnosix 26.11 « Ardoise », the first release.
It says what the shell does and how far each claim has been proven; it is not
a mirror of the engineering record.

**Development state:** Experimental. 26.11 is the first public release of a
desktop shell in daily use by its author; it is not offered as a finished
desktop for others yet.

## State vocabulary

| State | Meaning |
| --- | --- |
| **PROVEN** | Qualified in source and observed working in the author's live session, confirmed by the author. |
| **QUALIFIED** | Qualified in source and in an isolated nested Wayland session (real compositor, private services); deployed in the author's session; the author's confirmation is pending. |
| **SOURCE-QUALIFIED** | Contracts and invariants exercised in source; broader runtime behavior is not implied. |
| **EXPERIMENTAL** | Active work with a limited claim. |
| **OPEN** | A named obligation remains unresolved. |

## The shell

| Capability | State | Claim boundary |
| --- | --- | --- |
| The Bar | **QUALIFIED** | A persistent Bar on any edge of any output; it travels between edges along the frame, its modules riding with it and turning with it; modules reorder by drag; edge, density, thickness and visibility are durable settings. A Bar shown on hover overlays the windows when it comes out, unless the operator sets it to reserve its space (BAR-03A, source-qualified). Observed live on 2026-12-03 (`evidence/runs/gnosix-live-l7-hover-overlay-20261203/`): out by default, it applied no reservation; with the setting on, each reveal reserved 44 px and each hide none, and the author saw the window shift and come back. L7 also saw a new scene reserve the rail's full extent for two frames at start, before the profile's first read; the scene now holds its Bar hidden and reserves nothing until that read settles (BAR-03B). Observed live on 2026-12-03 (`…-l8-start-reservation-20261203/`): on a first start and on a restart, no reservation was applied before or after the read, and a window followed by its address stayed at the same place and size through the restart and while the Bar was out. |
| The Deck and the AppStack | **QUALIFIED** | A dock of appcards (pins, running applications) with magnification; the AppStack in it searches the application catalogue (recent, A–Z, categories, search modes) and launches through the launch authority; pins are durable. The Deck can hide until the pointer reaches its edge (Settings › Deck, durable in the profile; absent, it stays visible): it slides out through its own edge and back, stays while the pointer, the AppStack, a sheet, a press or a carry holds it, and its strip and delays are advanced settings (BAR-04B, ported from the archive branch). By default the Deck is one material with the frame: it rests on the frame and joins the shell's one shape, its hump rising out of the same material; Settings › Deck can make it a separate shape again, 16 px off its edge (DECK-FORM-01A, ported). Both observed live on 2026-12-04 (`evidence/runs/gnosix-live-l12-deck-v2-20261204/`): the Deck on the frame as one material, the separate shape and back, and a hidden Deck sliding out through its edge and back. L12 found no AppStack or Settings button on the Deck. The Deck's modules (DECK-MOD-01A, ported) bring them back: the AppStack, Settings and the microphone are cards of the row, sized by the same wave, and a click on the AppStack's or Settings' card opens it; the module order is kept in the pins store (`deck.json`), not yet in the profile. Settings › Deck › Modules pins the microphone back or unpins it and moves any module one place; the AppStack and Settings move but are never removed (DECK-MOD-01B, ported). Both observed live on 2026-12-04 (`evidence/runs/gnosix-live-l13-deck-modules-20261204/`): the three cards, the AppStack and Settings opened from them, and the microphone unpinned, pinned back and moved. A pins store written by the archive scene, with its own module order, was read as it was. After L13 (the author clicked a refused place eleven times), the place of the AppStack and Settings is text, not a button; only their arrows act (source-qualified). Settings opens in the Deck's panel, the envelope the AppStack extrudes from (SETTINGS-DECK-01, DECK-PANEL-01A/B, ported with their live fixes from the archive): the gear and the magnifier switch the panel's content by resizing it, never closing it; Escape or a press outside puts it back; without a Deck, Settings keeps its own surface. Observed live on 2026-12-04 (`evidence/runs/gnosix-live-l14-deck-panel-20261204/`): Settings in the Deck's envelope with the row visible, a clean switch to the AppStack and back, and Escape, Ctrl+, and a press outside behaving as designed. Settings › Deck › « Bord du Deck » puts the Deck on the bottom, top, left or right edge, never the Bar's (the opposite one then; Auto is the bottom), durable in the profile as `bar.deck_edge` (DECK-FORM-01C/D, ported from the archive branch): on a side edge the Deck stands upright, its row read from the top down and its hump toward the screen; it hides and comes back through its side; a hovered card's name stands upright beside it; the Deck's panel (the AppStack, or Settings) opens sideways from it. Source-qualified (hermetic tests); not yet observed live. The microphone's card is the dictation control (HANDY-03A, ported): it shows the published state (unavailable, dimmed; idle; recording; transcribing) and a click asks the dictation publisher to toggle through `gnos.ux.Indicator1Control`, off the UI thread, with a `GNOS_UX_DECK_DICTATION` receipt; with no publisher the click is refused and nothing is sent. Source-qualified; not yet observed live. |
| Utilities and OSD | **QUALIFIED** | Quick toggles (do not disturb, keep awake, microphone, Wi-Fi, Bluetooth), brightness (backlight and DDC/CI) and volume, with an on-screen display. |
| Session | **QUALIFIED** | Lock, suspend, log out, reboot and power off through logind, heavy actions held, blockers shown. |
| Dashboard | **QUALIFIED** | Calendar, media controls (MPRIS) and resources from the Bar's clock. |
| Workspaces | **QUALIFIED** | A workspace manager extruded from the Bar, with live window thumbnails (memory only, never while the session is locked, an application deny-list). |
| Notifications | **PROVEN** | Gnosix is the session's notification service (`org.freedesktop.Notifications`), with per-application rules and do not disturb. |
| Tray | **SOURCE-QUALIFIED** | TRAY-02: Gnosix serves the StatusNotifierItem watcher (`org.kde.StatusNotifierWatcher`) itself, so applications can register their tray icons with no other shell running. It never displaces a watcher that already serves, and the Bar's tray hosts with whichever one owns the name. Qualified by registry laws and a private-bus test. Observed live on 2026-12-03 from a build of this tree (`evidence/runs/gnosix-live-l6-tray-watcher-20261203/`): the scene owned the watcher name, the session's applications registered their five items with it, and the Bar laid out the Tray. |
| Lock screen | **QUALIFIED** | Session lock with PAM, idle lock and its settings. |
| Settings | **QUALIFIED** | One Settings surface: Bar, Deck, surfaces, displays (resolution, rate, scale, rotation, position, with keep-or-revert), default applications, notifications, language, wallpaper, advanced values. A kept display layout used to be written as a Lua file that nothing loaded, keyed by connector, so it was lost at the next login (seen on the author's station on 2026-12-03). It is now kept as `displays.json` and applied again at session start, each output matched by its description (maker, model, serial), not by its port; an output absent, disabled or sharing its description is left as it is (DISPLAY-02). Observed live on 2026-12-03 (`evidence/runs/gnosix-live-l10-display-restore-20261203/`): with the Acer reset as a reboot leaves it, a scene restart applied the kept rotation again (`applied=1 unchanged=1`), and a second restart changed nothing (`applied=0 unchanged=2`). The same run found that a change read back at once could still show the output as it was, so Settings showed, and kept, a rotation one step behind the screen. A change is now read back until Hyprland shows it, and Keep writes a fresh read. Observed live on 2026-12-03 (`…/gnosix-live-l11-settled-keep-20261203/`): five fast rotation steps each settled, Keep wrote the rotation the screen showed, and a restart changed nothing. A Keep pressed while a change is still applying waits for it; that path is source-qualified only. A screen plugged in during the session is not covered. |
| Desktop | **QUALIFIED** | The wallpaper and desktop modules (clock, audio visualizer) drawn by Gnosix on each output. |
| Languages | **PROVEN** | English and French throughout the shell and the lock screen, chosen in Settings, with a coverage gate. |
| Icons | **PROVEN** | Tabler Icons, stroked natively. |
| Fluidity | **PROVEN** | No redraw at rest; motion on 4 ms deadlines, measured at the output's refresh rate (75 and 165 Hz). |

## The system underneath

| Capability | State | Claim boundary |
| --- | --- | --- |
| Current-session multi-output routing | **PROVEN** | Output-local surfaces and topology add/remove/reattach for the current session; not physical-hardware identity. |
| Durable logical output identity | **SOURCE-QUALIFIED** | Persistent logical identities with explicit association to session outputs. |
| Profile store | **PROVEN** | The durable profile behind every setting, written through its authenticated authority. |
| Default profile provisioning | **SOURCE-QUALIFIED** | First-boot provisioning of the ratified default Personal profile: idempotent, race-safe under concurrent callers, and crash-consistent across a kill between the candidate write and the atomic install. On an empty machine the authority initializes an empty, audited identity registry and, until an output is identified, serves the deployed profile as the default. The first-boot handshake (the real authority binary on empty stores, pidfd-authenticated in both directions, read by the scene's client and projected into its preferences) is exercised on a private bus. Observed live on 2026-12-02: a release build was swapped into the author's session on empty stores, then restored. The scene read the first-booted profile through the authority, and four keyboard reorders committed four revisions. The same run found that the deployed authority provisioned empty preferences instead of the shipped seed. The seed is now compiled in. Observed live on 2026-12-03 (`evidence/runs/gnosix-live-l2b-rail-reveal-keyboard-20261203/`): first boot provisioned the seed's left-edge Bar. The seed's hidden Bar came back when the pointer reached the edge and hid when it left, on both outputs (#18). That run still showed an empty strip at the edge while the Bar was hidden: the shell kept the rail's width there. With #20, observed live the same day (`…/gnosix-live-l3-hidden-rail-20261203/`), only the thin frame remains. The Bar now stays out while Settings or a popout is out, and Settings stands joined to the frame. |
| Typed workspace activation | **PROVEN** | Exact workspace activation through the authenticated scene caller. |
| User-session lifecycle | **PROVEN** | UWSM/greetd session start and selected lazy-start activation. |
| Keyboard layout | **SOURCE-QUALIFIED** | The profile holds the durable keyboard layout. The authority validates each layout with `xkbcli` and projects it into Hyprland at start and on each write. Settings → Language & input is the one sender: it searches the `xkb` list, writes through the authenticated authority and shows the result. Exercised end to end on a private bus. Observed live on 2026-12-03 with the author: the page read the layout, two picks were saved and applied to Hyprland, and clearing left the compositor's layout as it was, each logged `trigger=settings`. The authority is the one writer at login: on the author's station the legacy engine unit that re-wrote the layout at login was disabled, and the next login left one line from the authority (`no_preference`), none from the legacy unit, and the layout unchanged (`evidence/runs/gnosix-live-l9-legacy-writer-20261203/`). |
| Accessibility mechanics | **SOURCE-QUALIFIED** | Keyboard traversal, focus and bounded AT-SPI naming on implemented surfaces; end-user screen-reader usability is not claimed. |
| Keyboard on the Bar | **SOURCE-QUALIFIED** | BAR-02B: a signal gives the focused output's Bar the keyboard; arrows move between modules, Shift + arrows reorder them, Enter or Space uses a module as its click does (a module without an action refuses with a reason), and Escape, a second signal, a press on the shell or on the bare desktop, or 30 s without a key give it back. A press in an application window is not the shell's to see; the 30 s cover it. Each release logs its reason. Exercised on a real scene host in GPUI test windows. Exposed only under `--review-native-rail`. Observed live on 2026-12-02 with the author typing: the signal, the arrows, Enter on a module, Shift + arrows committed to the profile, and a second signal. Observed live on 2026-12-03 (`evidence/runs/gnosix-live-l4-bar-keys-20261203/`, `…-l4b-bar-keys-20261203/`, `…-l5-desktop-press-20261203/`), each release with its reason: 30 s without a key, also counted from a later key (30.0 s after it); Escape; a second signal; Enter on a status module; and a press on the bare desktop (`reason=press`, 8 ms after the press). Enter on the Tray activated its first item as a primary click does (`…-l6-tray-watcher-20261203/`). Not observed live: the active-window route, and the Tray's menu path from the keyboard. |
| `gnoshow` rendering substrate | **EXPERIMENTAL** | A rear-plane renderer; production integration is separate work. |

## Open obligations

- **Whole-product acceptance** (R19) is open: 26.11 is a public experimental release, not a stable desktop for others.
- **The author's review** of the QUALIFIED surfaces above (MEGA-REVIEW-02); each moves to PROVEN when confirmed.
- **End-user screen-reader usability** has not had its human review.
- **Keyboard on the Bar** in the default product (outside `--review-native-rail`) awaits ratification. Its active-window route and the Tray's menu path from the keyboard have not been observed live.
- **Mods**: third-party modules as confined processes are designed, not built; a threat model comes first.

## License

MIT for first-party code and documentation; bundled third-party material keeps
its own terms ([THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)).

## Repository qualification

The canonical check is `cargo xtask ci`; GitHub CI runs the same contract.
Host and live checks live under `cargo xtask verify` and are not part of it.
Every release is cut from the private engineering tree and proven alone in the
runner's environment before it is published.

See [evidence policy](../evidence/README.md), [architecture](../../ARCHITECTURE.md),
and [authority boundaries](../../AUTHORITY.md).
