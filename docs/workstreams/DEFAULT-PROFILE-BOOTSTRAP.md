# 🪟 Gnosix Architecture Workstream — Default Personal-Profile Provisioning & Bootstrap

> **Document Type:** Autonomous Agent Handoff Specification  
> **Repository:** `~/Projects/gnosix`  
> **Status:** CLOSED 2026-12-02 — Phase 3 handshake gated on a private bus; first boot of the seed observed live 2026-12-03, the author's confirmation pending  
> **Ratified Date:** 2026-10-27  
> **Target Subsystem:** `in-gnu-os-desktop-profiles`, `in-gnu-os-profile-service`, `gnos-ux-scene`  

> [!NOTE]
> This specification was written before implementation. Where it names an API
> that was not built, the delivered API is recorded below and the original is
> marked superseded. The claim boundary is in
> [`docs/status/STATUS.md`](../status/STATUS.md); this document is the
> engineering record.

---

## 1. Context & Architectural Problem

In Gnosix's current status ([`docs/status/STATUS.md`](../status/STATUS.md)), the persistent profile store/projection is classified as **PROVEN**, but bears a critical open obligation:
> **"Default personal-profile provisioning/selection remains separate from the isolated profile-write qualification."**

### The Core Tension
1. **Isolated Qualification:** Bounded profile CAS mutations (e.g., live Bar-edge placement, cardinal visibility) were qualified on an isolated, authenticated profile under test fixtures.
2. **First-Boot Gap:** On a fresh session or clean operator workstation, no `desktop-profiles-v1.json` exists in the user profile directory. Currently, there is no autonomous mechanism to bootstrap a ratified personal profile without violating Gnosix's fundamental invariants (such as inventing fake durable IDs or bypassing CAS tokens).

---

## 2. Workstream Objective

**Primary Goal:** Architect and implement the idempotent first-boot personal profile bootstrap lifecycle in `in-gnu-os-desktop-profiles` and `in-gnu-os-profile-service`.

When a session starts without an initialized profile:
1. Validate the system profile template seed (`share/gnosix/profiles/default-profile-seed.json`).
2. Perform an atomic, authority-guarded initialization CAS transaction creating `desktop-profiles-v1.json`.
3. Associate physical/session output monitors with durable logical identities via `in-gnu-os-output-identity` without guessing or synthesizing identities.
4. Provide the effective read-only projection to `gnos-ux-scene` with zero presentation-to-storage authority leaks.

---

## 3. Strict Invariants & Anti-Goals

> [!CAUTION]
> The Gnosix architecture strictly separates semantic state, presentation, persistence, and mutation authority. Agents implementing this workstream MUST enforce these boundaries.

* **ANTI-GOAL 1 (Presentation Never Persists):** `gnos.ux` and `gnos-ux-scene` must never write profile JSON directly to disk, nor receive raw writer handles. Presentation components only receive read-only projections and submit typed mutation intents to `in-gnu-os-profile-service`.
* **ANTI-GOAL 2 (No Synthesized Identities):** Never infer or synthesize a durable logical output identity from transient compositor tokens (Wayland output names, DRM connectors, or ephemeral geometry). Association must be explicit, verifiable, or fail closed.
* **ANTI-GOAL 3 (No Fallback-on-Conflict Synthesis):** If a CAS generation conflict occurs during profile commit, the store must fail closed (`ProfileError::CasGenerationMismatch`), never silently overwriting concurrent writes with a synthesized default.
* **ANTI-GOAL 4 (No Host Workstation Mutation Outside Scope):** Build, test, and qualification code must never alter the operator's real `~/.config/gnosix/` during automated tests; tests must execute inside isolated directories under `.ci-cache/` or hermetic test roots.

---

## 4. Architectural State Machine

```
                  ┌──────────────────────────────┐
                  │      User Session Starts     │
                  │   (UWSM / gnos-ux-scene)     │
                  └──────────────┬───────────────┘
                                 │
                 Query Active Profile Projection
                                 │
                                 ▼
                  ┌──────────────────────────────┐
                  │ Does desktop-profiles-v1     │
                  │       exist on disk?         │
                  └──────┬────────────────┬──────┘
                         │ YES            │ NO
                         │                ▼
                         │     ┌───────────────────────────────────┐
                         │     │  Atomic Bootstrap Initialization  │
                         │     │  1. Read default seed template    │
                         │     │  2. Acquire exclusive store lock  │
                         │     │  3. Associate Output Hub Identity │
                         │     │  4. Commit Gen-1 CAS Document     │
                         │     │  5. Touch '...initialized' marker │
                         │     └──────────────────┬────────────────┘
                         │                        │
                         ▼                        ▼
                  ┌────────────────────────────────────────┐
                  │ Emit Effective Read-Only Projection    │
                  │ (Bar Placement, Dock, Workspace Caps)  │
                  └──────────────────┬─────────────────────┘
                                     │
                                     ▼
                  ┌────────────────────────────────────────┐
                  │ gnos-ux-scene Paints Native Wayland UI │
                  └────────────────────────────────────────┘
```

---

## 5. Implementation Phases & Milestones

### Phase 1: Canonical Seed Template & Deserialization Invariants — DELIVERED
* Location: `crates/in-gnu-os-desktop-profiles/src/seed.rs`
* **Delivered:** `DesktopProfileSeed` with the ratified default Personal profile
  (`c978753b-6cef-3b26-d05d-bfb692825b2e`), `into_document`, and
  `into_provision_plan`; the seed ships as
  `share/gnosix/profiles/default-profile-seed.json`.
* **Gate:** met — `into_document` passes schema validation and produces a valid
  Gen-1 document. The seed does not mint a CAS token: the store derives the
  version from the committed bytes.

### Phase 2: Idempotent First-Boot Provisioner — DELIVERED
* Location: `crates/in-gnu-os-desktop-profiles/src/authority.rs`
* **Superseded signature:**
  `DesktopProfileStore::initialize_default_if_absent(&self, seed, identity_snapshot)`.
  It was never implemented and should not be. The store is documented as a
  schema/CAS/projection type that chooses no production paths and allocates no
  identifiers; provisioning is policy over the store, not part of it.
* **Delivered:** `provision_initial_profile(&DesktopProfileStore, &InitialProfileProvisionPlan)`
  behind `r12-production-provisioner`. It validates the plan, refuses divergent
  or recoverable stores, commits from `ProfileVersion::Absent`, and verifies the
  result through an independent readback.
* **Gates:** met, in three forms.
  1. `concurrent_initial_provisioners_commit_once_and_report_existing_state` —
     ten threads held at the commit boundary: one commit, nine existing-state
     receipts, revision 1, no pending candidate.
  2. `concurrent_initial_provisioners_with_divergent_plans_fail_closed` — one
     commit, nine `DivergentExistingState`, no silent adoption.
  3. `concurrent_first_boot_processes_commit_once_across_processes` — the same
     guarantee across ten real processes.

### Phase 3: Service-Level Provisioning & Projection Export — DELIVERED (observed live 2026-12-03)
* Location: `crates/in-gnu-os-profile-service/src/main.rs`
  (the specification named `lib.rs`; the bootstrap runs in the binary before the
  D-Bus service starts, so it lives with the startup path).
* **Delivered:** `bootstrap_if_absent` runs before `BarProfileWriter` is
  constructed, resolves the seed from `/usr/share/gnosix/profiles/` or the
  source tree, reads the R11 identity registry, and provisions an absent store.
  `bootstrap_initializes_absent_store_with_identities_and_is_idempotent` covers
  the service path.
* **Handshake gate (2026-12-02):**
  `tests/private_bus_handshake.rs` starts the real `in-gnu-os-profiled` on an
  absent store against a private `dbus-daemon`, with a minimal `systemd1`
  stand-in answering `GetUnitByPIDFD` from the bus-pinned pid. The real
  `ProfileClient` authenticates the authority, reads the bootstrapped snapshot,
  and `apply_bar_projection` carries it into the scene's preferences. An
  impostor authority and a foreign caller are both refused. The operator's
  session is never touched. It is host-native (`test-profile-handshake`,
  `cargo xtask native`): pidfd authentication needs a `dbus-daemon` whose
  credentials carry `ProcessFD` (dbus >= 1.15), which the GitHub runner's does
  not.
* **Defects the gate found (fixed 2026-12-02):** on an empty machine the
  authority could not start. Nothing created the R11 identity registry the
  profile store reads under lock, and R12 served only a profile some
  identified output selects, while identifying an output needs an
  operator-approved binding. R11 gains a `RegistryInitialized` audit event and
  `initialize_empty_registry`; R12 serves the deployed profile as the default
  until any output has a selection. `in-gnu-os-profiled` runs both in
  `first_boot`, and `an_empty_machine_boots_to_a_served_and_writable_default_profile`
  covers it in process.
* **Live observation (2026-12-02):**
  - **Setup:** a release build of this branch (scene with
    `r12`/`r13`/`indicator-production-client`) was swapped into the author's
    session. A runtime drop-in pointed the real `in-gnu-os-profiles.service`
    at empty stores. Both were restored afterwards; the real stores were
    byte-identical and the live scene was back at its own sha256.
  - **What it showed:**
    - The authority initialized both stores.
    - The scene receipted `GNOS_UX_UXE05_PROFILE status=Current
      revision=Some(1)`.
    - A startup write took the store to revision 2.
    - Each of the four keyboard reorders (`outcome=SENT`) added one revision,
      ending at 6.
  - **Evidence:** `evidence/runs/gnosix-live-bar-keys-firstboot-20261202b/`.
    The first attempt, `…-20261202/`, built the scene without its clients and
    proves no handshake; its `NOTE.md` says why.
* **Defect the live run found (fixed 2026-12-02):** the deployed authority
  never loaded the shipped seed.
  - It looked for the seed at `/usr/share/gnosix/profiles/`, which nothing
    installs, and then relative to its working directory, which is valid only
    in the source tree.
  - It then fell back silently to empty preferences; the profile reported
    `edge=Top`, not the seed's `left`.
  - The hermetic gates missed it because they run from the source tree.
  - The seed is now compiled into `in-gnu-os-profiled` from the one shipped
    file. `an_empty_machine_boots_to_a_served_and_writable_default_profile`
    asserts that the provisioned Bar edge is the seed's.
  - Observed live on 2026-12-03 (run L2, below): first boot provisioned
    `"edge": "left"`.
* **Live observation (2026-12-03, runs L2 and L2-bis):**
  - **Setup:** the same swap as above, with release builds of main `d86bf70`
    (L2) and of `72dcc6a`, merged as #18 (L2-bis). Both were restored
    afterwards: the live scene was back at its own sha256, the unit
    configuration was unchanged, the real stores were byte-identical and the
    keyboard layout was back to its values before each run.
  - **What it showed:**
    - First boot provisioned the seed: the Bar was on the left.
    - The start reconcile logged `IN_GNU_OS_KEYBOARD outcome=no_preference
      trigger=start` and left the layout unchanged.
  - **Defect L2 found (fixed by #18):**
    - The seed's Bar is hover-revealed (`persistent: false`,
      `show_on_hover: true`). On the native rail it started hidden and never
      came back, so the author could not reach Settings.
    - The rail touches its edge, so the grammar gives it no sensing region,
      and a hidden body is not input.
    - `hidden_reveal_region` now gives such a Bar an 8 px reveal strip along
      its edge. L2-bis observed the Bar appear at the left edge and hide on
      leaving, on both outputs.
  - **Defect L2-bis found (fixed by #20):**
    - While the Bar was hidden, the author still saw an empty strip at its
      edge. The shell kept the rail's width on that side.
    - `reference_shell_border_shown` now leaves the ordinary border there.
    - The Bar stays out while Settings, a popout, Utilities, Session,
      Workspaces, the overflow or a tray menu is out, so those surfaces
      stay joined to it.
    - L3 observed only the thin frame while the Bar was hidden, on both
      outputs. The Bar stayed out with a status popout and with Settings,
      and hid once Settings had closed.
  - **Evidence:**
    - `evidence/runs/gnosix-live-l2-keyboard-settings-20261203/` (L2,
      stopped at P3);
    - `evidence/runs/gnosix-live-l2b-rail-reveal-keyboard-20261203/` (L2-bis);
    - `evidence/runs/gnosix-live-l3-hidden-rail-20261203/` (L3).
  - The author's confirmation still keeps the STATUS claim at
    SOURCE-QUALIFIED.

---

## 6. Verification & Evidence Requirements

1. **Repository Check:** `cargo xtask ci` passes with zero warnings and all
   tests green (38/38 at closure).
2. **Crash-Consistency Check:** `crash_between_candidate_write_and_install_leaves_a_provisionable_store`
   kills a child with SIGKILL between the candidate write and the atomic
   install, then proves the store is still `Absent` and that a retry provisions
   it. The pause point lives in `src/test_hooks.rs` behind the `test-hooks`
   feature, which no production build enables.
3. **Evidence Record:** `evidence/runs/gnosix-profile-bootstrap-20261202/`
   carries the xtask summary, provenance and logs, plus the gate results.

---

## 7. Closure record

The specification named three gates. None had been implemented when the
workstream was declared in progress, and implementing them exposed two product
defects:

| Defect | Effect | Fix |
| --- | --- | --- |
| Lost initial-commit race surfaced `StaleVersion` | A first boot started by two processes failed the losing one | Re-read on a lost CAS: the same document reports `AlreadyProvisioned`, anything else stays divergent |
| Candidate written, never installed, marker present | Store became `Unrecoverable` with no previous generation: a killed first boot bricked the profile store | A pending candidate proves an uninstalled commit; the store is `Absent` and the next commit discards the candidate under the lock |
| `ensure_initialized` used `create_new` | The retry after a crash failed with `EEXIST` on the marker | Re-initialising a marked store is a no-op |

Each gate was observed red against the unfixed code before it was observed
green. The defects are the reason the gates exist; a gate that has never been
red is not evidence.
