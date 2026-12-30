# Carte tenue (V-006) — capture imbriquée `01d-deck-held.png` (2026-12-30)

**Commande :**

```bash
GNOS_INTERACT_SIZE=916x1042 GNOS_INTERACT_STOP=deck-held \
  tools/nested-interact.sh <gnos-ux-scene> --output-dir /tmp/opencode/deck-held
```

Le harnais imbriqué presse le centre de la première carte du Deck, déplace le
pointeur de `(+40, −30)` px jusqu’à `GNOS_UX_DECK_DRAG state=start source=card`,
puis capture le fantôme pendant le glisser (`01d-deck-held.png`) et rend
`DECK_HELD_OK`.

**Implémentation :**

- `DeckDrag` porte la largeur, la hauteur et la couleur de la carte
  (`size`, `height`, `suit`) ; `DeckPress` les capture à la pression ; le
  glisser d’une tuile AppStack prend aussi les dimensions `card_w × card_h`
  du look courant.
- `deck::held_card(form, face, width, height)` calcule la géométrie de la
  carte tenue, alignée sur le CSS `.held` de la maquette : rayon 12 pour une
  tuile / 5 sinon, pastille 64 % en tuile (sans fond) / 52 % (fond couleur
  app) sinon, décalage d’éventail tarot 8 px, coins présents hors tuile.
- `deck_ghost_layer` peint la face avec la forme et la face du Deck
  (ivoire/sombre, tuile sombre), la pastille et son icône (ou badge lettre),
  l’initiale et la couleur (♦/♥ rouge, rouge sombre sur face sombre) en haut
  à gauche et en bas à droite hors tarot ; le nom reste masqué comme dans
  `.held .nm` ; ombre tenue 0 8 20 ; l’anneau primaire/erreur et la cible
  désépingler existants restent par-dessus.
- Tests : `the_held_card_keeps_the_decks_form_and_face` (formes/faces,
  rayons, pastilles, tarot), `the_ghost_keeps_the_cards_width_and_height`
  (fantôme 48×67 et suit sa carte).
- **Inclinaison de la carte tenue (V-006, `moveClone`)** : `DeckDrag`
  calcule l’inclinaison à chaque déplacement du pointeur
  (`DeckDrag::point`, `tilt`) : `vx = Δx × 16 / Δt` borné en ms, cible
  `clamp(±16, vx × 0.6 × 0.6)` (soit `prefs.tilt = 0.6`), lissage
  `0.7 × ancien + 0.3 × cible`, nulle en mouvement réduit. Le fantôme
  tourne autour de son centre par canvas (face, pastille, bordure, ombre)
  au-delà de 0,05°, avec initiale/suite et badge moins placés tournés.
  Test : `the_carried_card_leans_into_its_horizontal_speed` (sens,
  vitesse, retour, mouvement réduit).

**Limite Q9 :** aucune paire pleine image `deck-tenue` n’est promue : la
maquette ajoute l’overlay « Discard » et sa main de fixture compte 7 cartes
contre les 5 applications installées de la fixture native ; la capture
native imbriquée (`01d-deck-held.png`) et les tests couvrent le composant,
inclinaison du pointeur tenu comprise.

**Vérifié aussi dans le même incrément :** icônes de la fiche Modules
(`SheetItem::icon`, capture `docs/evidence/q9-v2/deck-menu/01c-deck-menu-sheet.png`),
écart du sillon jusqu’à la poignée de cache (`handle_rect`), dispersion des
jetons au voisinage du pointeur (les clics des harnais visent à nouveau le
jeton après l’écartement).

**Dispersion clavier (V-006, 2026-12-30)** : voir
`docs/evidence/deck-keys/README.md` — le clavier du shell (SIGUSR1) passe
de la Bar au Deck par Tab (`GNOS_UX_BAR_KEYS state=focus region=deck`),
les jetons s’écartent (`GNOS_UX_DECK` modules), les flèches parcourent la
rangée, Entrée/Espace active, Tab revient à la Bar et Échap rend le clavier.
