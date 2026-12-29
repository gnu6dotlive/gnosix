# ADR-004 — The AppStack's behaviour moves to the Deck page (Q4)

- **Status:** accepted (operator decision, 2026-12-28; portage wave 1,
  Agnosix M6 / Q4, `gnu6/desk` `docs/MAQUETTE.md`).
- **Keeps:** SUR-012 — the control ratchet rises for the three Deck choices
  and the per-application list, and this ADR says why.

## Context

Agnosix M6 moved the AppStack's behaviour out of the mockup's lab prefs into
**Réglages › Deck** (`docs/MAQUETTE.md`, Q4):

- « Fermer après un lancement » (close on launch, default on);
- « Un appui sur la main le garde ouvert » (keep the AppStack open on a press
  on the Deck hand, default on);
- « Marquer les applications ouvertes » (mark open applications, default
  off — the mockup's default; the native AppStack already showed the running
  dot unconditionally under DECK-02 A04);
- « Montrées dans l'AppStack » — the installed applications, each shown or
  hidden.

The native AppStack had no user preferences: it always closed after a
launch, always kept the panel while the Deck's cards waited, always drew the
running dot, and offered `ApplicationSearchPreferences.hidden` without a
writer.

## Decision

1. **One `AppStackPrefs` section in `surfaces.json`** (`AppStackPrefs`):
   `close_on_launch` (true), `keep_on_hand` (true), `show_open` (false) and
   `hidden_apps` (entry ids, bounded to 256). An older `surfaces.json`
   without the section loads the defaults; unknown or invalid fields lose
   only themselves.
2. **The Deck page carries the AppStack section** in builds with the shell's
   surfaces (`component-lab`, like Surfaces/Behaviour/Dictation): the three
   choices and the applications in the AppStack's order (visible name, then
   entry id). Each row is one `LiveControl::Surface`; there is no separate
   store page.
3. **Each control drives a real mechanism:**
   - `close_on_launch` decides whether a successful launch from the AppStack
     closes it or keeps it open and refreshes the rows;
   - `keep_on_hand` decides whether a press on a Deck hand card while the
     AppStack is out keeps it open (on) or closes it (off);
   - `show_open` decides whether the running dot is drawn on the AppStack's
     tiles (and in the row model);
   - `hidden_apps` feeds `ApplicationSearchPreferences.hidden` so hidden
     applications leave the AppStack's rows; a launch cannot target them
     because they are not offered.
4. **The settings are read live** (`surface_prefs::current()`); the
   `SettingsChanged` signal refreshes an open AppStack's rows, so a change
   shows at once.

## Consequences

- The control ratchet rises from **91 to 94** in the `component-lab` build:
  the three Deck choices. The per-application rows are driven by the
  installed catalogue (empty on the default facts), like the notification
  rules and default applications. The defaults and the two build limits
  stay recorded in `settings_pages.rs` and `AGENTS.md`.
- The French catalogue gains the AppStack section's texts (`fr.json`,
  470 entries, 0 unused).
- Tests: `surface_prefs` (defaults, old files, bounds), `settings_pages`
  (the Deck section and its actions), `gnos-ux-gpui` default and
  `component-lab` suites. The live AppStack launch and press paths are
  covered by the shell's own receipts (`GNOS_UX_APPSTACK_LAUNCH
  kept_open=1`, `GNOS_UX_APPSTACK state=closed reason=settings`).
- The mockup's per-app list is shown in full; hiding many applications is a
  preference, not a surface: the rows come and go with the installed
  catalogue like the other observed lists.
