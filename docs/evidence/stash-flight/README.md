# Vol natif `desktop.window -> deck.stash.card` — 2026-12-30

**Commande :**

```bash
GNOS_NESTED_SURFACES_JSON='{"motion":{"desktop.window->deck.stash.card":{"dur_ms":700.0,"path":"straight","turn":"flipX"}}}' \
GNOS_INTERACT_STOP=stash-flight tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais lance `weston-terminal` (carte-fenêtre en cours), glisse la carte
de la fenêtre jusqu’à la poignée de la cache et la relâche : le vol part du
fantôme tenu vers la cache sous le contrat résolu
`desktop.window->deck.stash.card` en lisant l’override de Mouvements
(700 ms, droit, retournée), puis la fenêtre est rangée
(`GNOS_UX_STASH state=observed count=1`, `outcome=Ok("stashed")`).

Reçus (`receipts.log`) :

- `GNOS_UX_DECK_DRAG state=drop key=class:org.freedesktop.weston.wayland-terminal target=stash`
- `GNOS_UX_FLIGHT state=start key=class:org.freedesktop.weston.wayland-terminal contract=desktop.window->deck.stash.card dur_ms=700 path=Straight turn=FlipX`
- `GNOS_UX_FLIGHT state=settled … p=1.000`
- `STASH_FLIGHT_OK` ; capture `01j-stash-flight.png`.

**Implémentation :** `SceneHost::start_stash_flight` (`deck_flight.rs`) sur
`DropTarget::Stash` dans `deck_drop` ; cible = poignée de cache
(`product_stash::handle_rect`), source = fantôme tenu, mouvement réduit
respecté (`reduced_contract`).
