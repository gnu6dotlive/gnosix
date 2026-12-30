# Vol natif `held.card -> bar.ws` (dépôt d’une carte-fenêtre sur un espace de la Bar) — 2026-12-30

**Commande :**

```bash
GNOS_NESTED_SURFACES_JSON='{"motion":{"held.card->bar.ws":{"dur_ms":520.0,"path":"arc"}}}' \
GNOS_INTERACT_STOP=bar-ws-flight tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais lance `weston-terminal`, prend sa carte-fenêtre dans le Deck et la
glisse jusqu’au module Workspaces de la Bar : la carte vole vers la case
d’espace visée sous le contrat `held.card->bar.ws` (override Mouvements
520 ms, arc, `arc=30`), puis l’autorité d’activation reçoit la demande de
déplacement de la fenêtre vers cet espace.

Reçus (`receipts.log`) :

- `GNOS_UX_FLIGHT state=start key=class:org.freedesktop.weston.wayland-terminal contract=held.card->bar.ws dur_ms=520 path=Arc turn=None arc=30.0`
- `GNOS_UX_BAR_WS action=move key=class:org.freedesktop.weston.wayland-terminal ws=0 pid=171406 outcome=ClientTransport`
- `GNOS_UX_FLIGHT state=settled … p=1.000`
- `BAR_WS_FLIGHT_OK` ; capture `01m-bar-ws-flight.png`.

**Implémentation :** `BarPointerRouter::workspace_rect_at` et
`BarPopoutHost::workspace_rect_at` donnent la case d’espace sous le pointeur
et son rectangle (dans les quatre côtés de la Bar) ; `deck_drop` intercepte
le dépôt d’une carte à fenêtres sur une case, appelle
`SceneHost::start_bar_ws_flight` (`held.card->bar.ws`, override lu par
`SurfacePrefs::motion_for`, mouvement réduit respecté) puis
`ProductController::move_application` vers la cible observée
(`workspace_manager_targets`). Test préférences étendu
(`held.card->bar.ws`, override 520 ms / arc relu). Dans le bac à sable
isolé, le service `in.gnu.os.Activation1` n’est pas actif : le déplacement
rend `ClientTransport` (le vol et la demande sont vérifiés).
