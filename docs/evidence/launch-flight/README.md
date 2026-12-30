# Vols natifs de lancement (`held.card` / `appstack.card` → `desktop.window`) — 2026-12-30

**Commande :**

```bash
GNOS_NESTED_SURFACES_JSON='{"motion":{"held.card->desktop.window":{"dur_ms":650.0,"path":"arc","turn":"flipY"}}}' \
GNOS_INTERACT_STOP=launch-flight tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais prend une carte du Deck, la glisse hors du Deck sur le bureau et
la relâche : le vol part du fantôme tenu vers la zone de fenêtre ouverte au
point de dépôt (moitié de l’espace de travail, centrée sur le pointeur et
bornée à l’écran) sous le contrat résolu `held.card->desktop.window` avec
l’override Mouvements (650 ms, arc, basculée). Une tuile d’AppStack suit le
même chemin sous `appstack.card->desktop.window` (`DragSource::Tile`).

Reçus (`receipts.log`) :

- `GNOS_UX_FLIGHT state=start key=gparted.desktop contract=held.card->desktop.window dur_ms=650 path=Arc turn=FlipY`
- `GNOS_UX_FLIGHT state=settled key=gparted.desktop contract=held.card->desktop.window p=1.000`
- `GNOS_UX_DECK_LAUNCH entry=gparted.desktop via=drop outcome=SPAWN_FAILED …` (bac à sable isolé sans systemd utilisateur)
- `LAUNCH_FLIGHT_OK` ; capture `01k-launch-flight.png`.

**Implémentation :** `SceneHost::start_launch_flight` (`deck_flight.rs`) sur
`DropTarget::Launch` dans `deck_drop` (hors cartes `class:` et jokers),
`SurfacePrefs::motion_for(from_place, "desktop.window")`, mouvement réduit
respecté (`reduced_contract`). Test
`motion_overrides_persist_step_and_reset_through_the_surface_preferences`
étendu : `held.card->desktop.window` et `appstack.card->desktop.window`
résolus, override `650 ms / arc / flipY` relu.
