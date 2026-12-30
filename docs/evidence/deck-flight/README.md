# Vol natif d’une carte déposée sur le Deck (ADR-025) — 2026-12-30

**Commande :**

```bash
GNOS_NESTED_SURFACES_JSON='{"motion":{"held.card->deck.*":{"dur_ms":800.0,"path":"arc","turn":"flipY"}}}' \
GNOS_INTERACT_STOP=deck-flight \
  tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais prend la première carte du Deck, la glisse de 150 px sur la
rangée, la relâche sur le Deck et attend le reçu de départ avec le contrat
résolu : `GNOS_UX_FLIGHT state=start key=gparted.desktop
contract=held.card->deck.* dur_ms=800 path=Arc turn=FlipY` (l’override
`surfaces.json` est bien lu par `SurfacePrefs::motion_for`). Capture
`01i-deck-flight.png` à ~250 ms (carte en vol au-dessus du Deck, face
retournée par la bascule), puis reçu `GNOS_UX_FLIGHT state=settled … p=1.000`,
sortie `DECK_FLIGHT_OK`.

**Implémentation :**
- `motion_contracts.rs` : `Pose`, `Flight`, `FlightPose`, `ease`, `face_at`,
  `Flight::pose_at` (port de `stepFlight` : centres, ease, arc
  perpendiculaire `sin(πe) × arc`, interpolation w/h/rot, phase de bascule
  suivant `turnAt`, face et turn) ; test
  `a_flight_interpolates_its_rect_along_its_path_and_turn`.
- `scene_runtime/deck_flight.rs` : `start_deck_flight`, `deck_flight_target`,
  `tick_deck_flight`, `deck_flight_layer` ; déclenché par `deck_drop` sur
  `DropTarget::Insert`, contrat résolu `held.card->deck.*` (carte du Deck) ou
  `* -> *` (tuile AppStack), mouvement réduit respectant `reduced_contract`
  (`snap` saute le vol, `short` le raccourcit) ; couche carte au-dessus du
  Deck, largeur modulée par `cos(turn)`.
- Reçus `GNOS_UX_FLIGHT state=start/settled` dans le harnais.
