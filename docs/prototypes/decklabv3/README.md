# decklabv3

The modular rewrite of decklabv2 decided in `revue/04-architecture.md` (ADR-DL3-01):
a pure scene engine, with a renderer that only projects it.

| Folder | Role | State |
|---|---|---|
| `src/scene/` | ids derived from the state, schema checks for stored state | tranche 1 |
| `src/wm/` | the Hyprland model, taken from v2 and hardened: no module counters; a whole, checked snapshot (v2 of the layout format) | tranche 1 |
| `src/scene/kinds.js` | entity kinds in in.gnu6's vocabulary: role, keyboard region, minimal target, containment (`within`), attachment (`attachedTo`); paint-only fields | tranche 2 |
| `src/topology/rail.js` | TOPO-01, a port of `rail_topology.rs` (`RailSide`, insets, rail space, `Relocation`); the Rust tests are translated in `tests/rail.test.js` | tranche 2 |
| `src/topology/outputs.js` | an output is a value; reservations declared by entities, resolved per output into insets, work area and drawer edge | tranche 2 |
| `src/tx/tx.js` | intents → (scene′, class); `topologyRevision` moves only when a topological input changes; misdeclared intents are recorded as violations; a scene that breaks containment is refused whole | tranche 2 |
| `src/topology/profile.js` | the one shape: contributors (cards, extrusions) combined into one sampled profile, regularised by morphology (closing by the fillet, opening by the round radius); checks for regularity, margin and containment | tranche 3 |
| `src/topology/negotiate.js` | a surface's size from its measured content: fit, then columns, then scroll; never clipped | tranche 3 |
| `src/topology/material.js` | v2's material (inflated cards, hole, clip path), kept for the hole and the v2 comparison | tranche 3 |
| `lab/profile-compare.mjs` | draws the v2 contour beside the v3 one shape (`revue/img/profile-compare.png`) | tranche 3 |
| `src/motion/`, `src/a11y/`, `src/render/` | — | tranches 4 to 7 |

```
node --test tests/
```

decklabv2 stays frozen as the reference until the parity suite (tranche 7) is green.
