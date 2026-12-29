# ADR-003 — Reduced motion, a durable profile choice in Appearance

- **Status:** accepted (operator decision, 2026-12-28; portage wave 1,
  Agnosix M6 / Q4, `gnu6/desk` `docs/MAQUETTE.md`).
- **Keeps:** SUR-012 — the control ratchet rises because a user decision
  enters (and stops being read-only), and this ADR says why.

## Context

The fused Appearance page of Agnosix M6 offers « Mouvement réduit » with two
choices — « Suivre le système » and « Toujours » — beside the colour scheme
and the text scale. The native shell only showed the effective value read
from the desktop portal (`org.freedesktop.appearance reduced-motion`) and the
command line's `--reduced-motion` override, in read-only lines. The selected
profile already carried `MotionPreferences.reduced_motion`
(`FollowSystem` / `Reduce`), and the read model already resolved it, but no
write path existed to it (Bar and keyboard had one; motion did not).

## Decision

1. **The reduced-motion preference is durable in the selected profile**
   (`motion.reduced_motion`): `None` (or `FollowSystem`) follows the system;
   `Reduce` always reduces. Two bounded methods join the existing profile
   interface `in.gnu.os.DesktopProfiles1`: `ReadReducedMotion` and
   `SetReducedMotion` (request id, epoch, profile, expected version, one
   bounded choice or `null`; same receipt codes and CAS as the Bar).
2. **The writer seam stays closed:** `BarProfileWriter` gains
   `read_reduced_motion` / `apply_reduced_motion` behind the same 1024-entry
   replay table, and the service refuses oversized or unknown payloads
   (256 bytes maximum for the choice).
3. **The client sends one write, then reads back once** (no retry, no local
   fallback): `gnos-ux-profile-client` gains `read_reduced_motion` and
   `set_reduced_motion_once` with the same state vocabulary as the Bar.
4. **The shell applies it at once:** `MotionPreferenceState` carries the
   durable choice; effective reduced motion is the CLI override, else a
   durable `Reduce`, else the system portal reading. The preference is read
   at scene start and when Appearance opens (at most every 10 s); the fresh
   read is the truth shown. `apply_reduced_motion_projection` in the read
   model attributes the durable override in `EffectiveProductPreferences`.
5. **Settings › Apparence** shows, in profile-client builds
   (`r12-production-client`), one choice line « Reduced motion » that cycles
   « Follow the system » ↔ « Always » (`FollowSystem` ↔ `Reduce`); the write
   goes through the profile authority and its outcome is shown. Builds
   without the profile client keep the read-only On/Off line and the old
   caption. Colour scheme and text scale remain read-only in this increment.

## Consequences

- The control ratchet rises from **90 to 91** in the largest build (with the
  profile client); the default build without the client keeps 90. Recorded in
  `settings_pages.rs` and `AGENTS.md`.
- The French catalogue gains « Toujours », « Suivre le système » and the two
  captions (`fr.json`, 464 entries, 0 unused).
- Tests: `in-gnu-os-desktop-profiles` (durable write, replay, CAS, cleared
  override), `in-gnu-os-profile-service` (wire decoding, write and read
  back), `gnos-ux-profile-client` (applied, conflict, unconfirmed, unknown),
  `in-gnu-os-settings-read-model` (projection), `gnos-ux-gpui`
  (`motion_preference`, the Appearance page with and without the client).
- Limit: the material controls of the mockup's Appearance page (tint,
  opacity, blur, edge light, light, grain, glass) are not covered here; they
  follow in their own increment with the rating of each real native
  mechanism.
