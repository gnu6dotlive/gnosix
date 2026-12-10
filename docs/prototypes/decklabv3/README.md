# decklabv3

The modular rewrite of decklabv2 decided in `revue/04-architecture.md` (ADR-DL3-01):
a pure scene engine, with a renderer that only projects it.

| Folder | Role | State |
|---|---|---|
| `src/scene/` | ids derived from the state, schema checks for stored state | tranche 1 |
| `src/wm/` | the Hyprland model, taken from v2 and hardened: no module counters; a whole, checked snapshot (v2 of the layout format) | tranche 1 |
| `src/topology/`, `src/tx/`, `src/motion/`, `src/a11y/`, `src/render/`, `src/lab/` | — | tranches 2 to 7 |

```
node --test tests/
```

decklabv2 stays frozen as the reference until the parity suite (tranche 7) is green.
