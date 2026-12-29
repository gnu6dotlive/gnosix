# ADR-002 — The Region choice (formats of date and time)

- **Status:** accepted (operator decision, 2026-12-28; Agnosix M6, Q4/Q12 in
  `gnu6/desk` `docs/MAQUETTE.md`).
- **Keeps:** SUR-012 — the control ratchet rises because a user decision
  enters, and this ADR says why.

## Context

Agnosix M6 added « Région » to the Langue et région page: Canada, France,
United States, United Kingdom, for « les formats des dates, des nombres et de
l'heure (simulé dans le laboratoire) ». The native shell stored only the
language (`~/.config/gnosix/language.json`, `gnos-i18n`) and read the clock
cycle from `LC_TIME`; the lock screen always composed its date as
« weekday day month » and followed the system locale for the 24/12 cycle.

## Decision

1. **A region preference lives beside the language** in `language.json`
   (`LanguageChoice.region`, `None` = the system's, deduced from `LC_TIME`,
   `LC_ALL`, `LANG`, `LC_MESSAGES`; Canada when none names a shipped region).
2. **The Langue et région page shows one Region choice** (the system's, then
   Canada, France, United States, United Kingdom), after the shell language.
3. **The region has a real effect:**
   - the 24/12-hour cycle of the shell clock (the `gnos-clock` observer) and of
     the lock screen, unless the lock's own explicit cycle is set;
   - the date line of the lock screen: « weekday day month » (CA, FR, GB) or
     « weekday, month day » (US). Weekday and month names stay the language's.
4. **Number formatting:** the mockup names dates, numbers and time; no native
   surface formats grouped numbers yet, so the region carries no number-format
   rule until the first surface needs one — it will follow the same region
   without a new control.

## Consequences

- The control ratchet rises from **89 to 90** (one choice on Language and
  region), recorded in `settings_pages.rs` and `AGENTS.md`.
- `gnos-clock` depends on `gnos-i18n` for the active region; its observer and
  the lock daemon initialise the stored choice (`gnos_i18n::init()`).
- The French catalogue gains the region texts (`Région`, `États-Unis`,
  `Royaume-Uni`, `Système ({region})`, `Les dates et l’heure suivent la
  région.`), 460/460; the old caption on the system's region is removed.
- Tests: `gnos-i18n` locale → region, cycle and date line; `gnos-clock` and
  `gnos-lock` build and tests; the settings pages (729 lib tests, 975 with
  `component-lab`); `tools/i18n.py --check`; `cargo xtask ci`.
