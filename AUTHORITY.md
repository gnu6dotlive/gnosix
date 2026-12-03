# Authority boundaries

Authority in gnosix is explicit. A crate name, dependency edge, service file, process, package path, or UI control never establishes permission to mutate another domain.

## Current owners

| Domain | Owns | Does not imply |
| --- | --- | --- |
| Hyprland | Current compositor/runtime reality | durable identity or profile ownership |
| `gnosix-desktop-model` | Pure desktop semantics and reconciliation | observation, persistence, launch, or mutation |
| `gnosix-hyprland` | Bounded Hyprland observation/integration | generic shell-command authority |
| `gnos.ux` | Product presentation, interaction intent, local semantic generation | durable writer, compositor-wide authority, or arbitrary execution |
| `in.gnu.os` identity/profile components | Selected durable identity/profile contracts | presentation ownership or generic configuration authority |
| `in.gnu.os` activation | Typed admission, freshness revalidation, bounded execution | arbitrary command execution or profile mutation |
| systemd user manager | Qualified independent application process lifetime | semantic selection or launch-target authority |
| `gnoshow` | Rear-plane rendering | desktop semantics, activation, or profile mutation |

## Admitted boundaries

Current-session output/workspace/surface observation and multi-output routing are qualified without turning transient compositor tokens into durable identities.

The durable logical output identity core is source-qualified with explicit association to session state. The profile store/projection path is source-qualified; an authenticated profile write has also been live-qualified against an isolated selected profile. Those facts do not silently select a default personal profile.

Typed workspace activation is installed-path and live qualified through the authenticated production caller. The authority revalidates the requested typed workspace target and does not accept display labels or shell strings as authority-bearing input.

The selected activation lifecycle is lazy-start/session-resident and has been qualified across real user-session replacement. Application processes launched from the product are owned independently by the user service manager so stopping the scene does not implicitly kill an admitted launched application.

## Still separate or open

- Whole-product release acceptance and end-user accessibility review.
- Live-session deployment of default personal-profile provisioning, and profile selection for ordinary daily use.
- Broader Settings/provider mutation capabilities beyond individually admitted operations.

## Keyboard-layout input (`compositor.input.keyboard`)

- **State owner**: the durable preference is `in-gnu-os-desktop-profiles::KeyboardPreference`
  (`DesktopPreferences::keyboard`, additive and optional; `None` means no durable override and is not a
  request for a fallback layout). Malformed values cannot be constructed or decoded; nothing silently
  substitutes `us`. Syntactic validity is not existence: validity against real `xkb` data is checked at
  mutation time.
- **Semantic contract**: `in-gnu-os-settings-core::keyboard_layout_setting_descriptor()`
  (`input.keyboard.layout`, `SettingCategory::Input`, `SettingScope::User`, `ApplyStrategy::Immediate`,
  `PrivilegeRequirement::Never`). It declares semantics; it does not claim mutation authority.
- **Mutation authority**: `in-gnu-os-profiled`, the profile authority that owns the durable state,
  through `gnosix-keyboard-input::KeyboardInputSettingsExecutor`. That crate is repository-hermetic
  (no Wayland, no GPUI) and spawns only `hyprctl -i <instance> getoption|eval` and `xkbcli`. Exact
  operation set: project exactly `input:kb_layout`, `input:kb_variant`, `input:kb_options` (three strings)
  via one atomic `hl.config({input = {...}})`. It validates the name against `xkb` first
  (`xkbcli compile-keymap --test`, fail closed if unavailable), snapshots prior live values in memory,
  applies, then reads back and verifies; any step that cannot be observed is an error, never a silent
  no-op. `restore` reissues the snapshot. No generic command execution, no shell, no other compositor
  key, no persistent store, no daemon, no IPC.
- **Caller trust boundary**: the executor carries no ambient authority; only `in-gnu-os-profiled` calls
  it. Two bounded methods on `in.gnu.os.DesktopProfiles1` reach it, each authenticated by pidfd like the
  Bar's (the caller must be `gnos-ux-scene.service`): `ReadKeyboard` returns the selected profile's
  preference at an exact version, and `SetKeyboard` takes one `KeyboardPreference` or `null` (clear the
  override) against that version. Nothing else of the profile, and no compositor key, is reachable.
- **When**: once per authority start, after the profile service is on the bus, from the durable value read
  under the writer's lock, and once per `SetKeyboard`. `SetKeyboard` validates the name against `xkb`
  **before** committing (a name that does not compile never becomes durable), commits by profile CAS
  (a stale version is a conflict, as for the Bar), then reconciles while still holding the lock, so two
  writes and their projections never interleave. `reconcile` writes only if the compositor differs, so a
  login with a valid persisted layout writes nothing. A profile without a keyboard preference writes
  nothing either; clearing the override writes nothing to the compositor, which keeps what it holds.
  Its one sender is Settings' Language & input page in a scene built with `component-lab` and
  `r12-production-client`: it reads the profile's layout, offers every layout and variant of the `xkb` rules
  list (`/usr/share/X11/xkb/rules/evdev.lst`, read as data, never executed), and sends one
  `set_keyboard_once` per pick or clear. The scene validates nothing itself and shows the authority's
  answer; it holds no keyboard authority and never calls `hyprctl` or `xkbcli`.
- **No other writer**: nothing else may write the layout at login. The legacy engine unit
  (`in.gnu.os.service`, outside this repository) that applied its own `input` table at login was disabled
  on the author's station on 2026-12-03 (operator decision; reversible, nothing deleted). A host that still
  runs such a unit has two writers, and the last one wins.
- **Visibility**: every start and every projected `SetKeyboard` leave exactly one
  `IN_GNU_OS_KEYBOARD outcome=…` journal line (`trigger=start` or `trigger=settings`): `no_preference`,
  `unchanged`, `applied` (with the prior values), or `refused` with its reason. The same outcome is
  returned to the caller in the write's receipt.
- **Failure**: an invalid layout, a missing compositor, or an unobservable value writes nothing to the
  compositor and falls back to nothing. A committed preference whose projection is refused stays durable
  and is projected again at the next start. The authority keeps serving profiles; a keyboard failure is
  not a profile failure.
- **Freshness / replay**: writes carry the exact profile version and a request id; a replayed request
  returns its first receipt, the same id with another body is refused. Prior compositor values are
  snapshotted immediately before applying, in memory.
- **Other writers, not exclusive**:
  - The host's legacy `in.gnu.os` service applied `shell.input.*` at login. On the author's workstation
    that startup apply is disabled by a host drop-in (`GNOSIS_QUALIFICATION_MODE=1`, 2026-12-03); the
    drop-in is host configuration, not part of this repository.
  - The same service still exposes `org.gnosis.Engine.SetShellProperty("shell.input.*")` on the session
    bus. No running client calls it, but nothing prevents one. It goes away when that service's
    remaining roles (it also serves the desktop Settings portal) are absorbed.
  - Until then, **no exclusive ownership of `compositor.input.keyboard` is claimed**.
    `docs/status/STATUS.md` continues to list any global keybinding/input producer backend as open.
- Production `gnoshow` integration/control boundaries.
- Any global keybinding/input producer backend beyond the currently qualified bounded observation/research scopes.
- New external-control or cross-process transports unless explicitly ratified.

## Rule

Every new mutation path must identify its state owner, caller trust boundary, exact operation set, freshness/replay semantics, failure behavior, and closure evidence. If those facts are missing, the authority remains unselected.
