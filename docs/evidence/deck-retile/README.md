# Retuilage natif des cartes du Deck (`desktop.layout`) — 2026-12-30

**Commande :**

```bash
GNOS_NESTED_SURFACES_JSON='{"motion":{"held.card->deck.*":{"dur_ms":800.0,"path":"arc","turn":"flipY"}}}' \
GNOS_INTERACT_STOP=deck-flight tools/nested-interact.sh <gnos-ux-scene>
```

Au dépôt d’une carte sur le Deck, la carte vole sous `held.card->deck.*`
(override 800 ms, arc, bascule) et les cartes déjà présentes glissent de
leur ancienne case à la nouvelle sous `desktop.layout` : `retile_duration`
borne le retuilage à `retile_ms` (140 ms par défaut) et toujours 40 ms avant
l’atterrissage. Reçus :

- `GNOS_UX_FLIGHT state=start key=gparted.desktop contract=held.card->deck.* dur_ms=800 path=Arc turn=FlipY`
- `GNOS_UX_RETILE state=start dur_ms=140 contract=desktop.layout->desktop.layout cards=7`
- `GNOS_UX_RETILE state=settled frames=23 contract=desktop.layout->desktop.layout`
- `GNOS_UX_FLIGHT state=settled key=gparted.desktop contract=held.card->deck.* p=1.000`

**Implémentation :** `motion_contracts::{LayoutRect, Retile}` (interpolation
sous l’ease du contrat `desktop.layout`, test
`a_retile_slides_its_rect_under_the_layout_contract_ease`),
`SceneHost::{start_deck_retile, apply_deck_retile, tick_deck_retile}` :
à chaque frame la forme du Deck est interpolée de l’ancienne case vers la
nouvelle ; mouvement réduit ou `retile_ms = 0` : saut. Capture
`01i-deck-flight.png` ; `receipts.log`.
