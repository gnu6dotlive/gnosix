# Live run L1 (2026-12-02 22:03–22:15 EST): partial, superseded by L1-bis

The scene under test was built with `--features component-lab` only. The
deployed scene is built with `r12-production-client`, `r13-production-client`
and `indicator-production-client`. `strings` finds 0 occurrences of each
client crate in the test binary and 1334 / 935 / 1432 in the live one.

**Consequences:**

- Every keyboard move answered `outcome=NO_CLIENT` (`bar_drag.rs`, cfg
  `not(r12-production-client)`). The scene never reached the profile
  authority, so the test store stayed at revision 1. This run proves no
  handshake between the scene and the authority.
- The Tray and ActiveWindow modules were absent (no indicator or activation
  client), so the Tray and ActiveWindow steps (K2, K3) could not be run.
- The operator's report of "RegistryInitialized absent" is a false negative.
  The event is serialized as `"kind": "registry_initialized"` and is present
  in `store-test/identity/output-identities-v1.json`.

**What this run does observe (OBSERVED, live session, release build 8804ed59…):**

- `in-gnu-os-profiled` 4274cde, started by the real
  `in-gnu-os-profiles.service` on empty directories, initialized both stores:
  - an R11 registry at revision 1 with a single `registry_initialized` audit
    event;
  - the R12 profile at revision 1.
- The service stayed active.
- BAR-02B on the live layer:
  - `SIGUSR1` starts keyboard control on the focused output;
  - the arrows move the focus along the Bar;
  - Enter uses the module (`done=true` on StatusIcons and Workspaces) and gives
    the keyboard back;
  - a second signal gives it back as well.
- The restore was verified: the live scene's sha256 is 4e458df2…, the unit
  configuration is unchanged, and the real stores are byte-identical.
