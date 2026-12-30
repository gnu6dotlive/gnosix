# Vol natif `deck.stash.card -> desktop.window` (restauration du tiroir de cache) — 2026-12-30

**Commande :**

```bash
GNOS_NESTED_SURFACES_JSON='{"motion":{"deck.stash.card->desktop.window":{"dur_ms":680.0,"path":"arc","turn":"fold"}}}' \
GNOS_INTERACT_STOP=stash-restore-flight tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais lance `weston-terminal`, range sa carte dans la cache depuis la
feuille (`stash:0`), ouvre le tiroir par la poignée, clique la carte de la
cache : la fenêtre est restaurée et vole de la carte du tiroir vers sa case
de bureau (moitié de l’espace, centrée) sous le contrat exact
`deck.stash.card->desktop.window` avec l’override Mouvements
(680 ms, arc, pliée, `arc=-40`). Le glisser-déposer hors du tiroir suit le
même chemin avec le point de dépôt comme cible.

Reçus (`receipts.log`) :

- `GNOS_UX_STASH state=restore entry=0 class=org.freedesktop.weston.wayland-terminal … outcome=Ok("restored:…")`
- `GNOS_UX_FLIGHT state=start key=org.freedesktop.weston.wayland-terminal contract=deck.stash.card->desktop.window dur_ms=680 path=Arc turn=Fold arc=-40.0`
- `GNOS_UX_FLIGHT state=settled … p=1.000`
- `STASH_RESTORE_FLIGHT_OK` ; capture `01l-stash-restore-flight.png`.

**Implémentation :** `SceneHost::start_stash_restore_flight` (`deck_flight.rs`)
appelé dans les deux branches de restauration de `deck_pointer_up` (clic et
glisser hors du tiroir) ; source = `product_stash::drawer_card_rect`, cible =
case de bureau (centre ou point de dépôt), override lu par
`SurfacePrefs::motion_for("deck.stash.card", "desktop.window")`, mouvement
réduit respecté. Test préférences étendu (contrat exact
`deck.stash.card->desktop.window`, override `680 ms / arc / fold` relu).
