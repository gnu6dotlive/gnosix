# V-008 — glyphes Tabler, couleurs de jeton et canal alpha (2026-12-30)

- `deck::stack_view::catalog_app` mappe les applications connues (Nautilus,
  Terminal, Éditeur, Navigateur, Musique, Discussion, Réglages, Galerie,
  Notes, Courrier, Calculatrice, Applications) vers la clé et le glyphe
  Tabler de la maquette ; `appstack_colour` prend alors l’index de couleur
  du catalogue (`files #7aa2f7`, `browser #ff9e64`, …). Les entrées inconnus
  gardent leur icône installée et la couleur hachée stable.
- **Bug de canal alpha corrigé** : les couleurs 24 bits (`PIP_COLOURS[..]`,
  `JOKER_COLOUR`, `entry.colour`) étaient combinées avec `| 0xff00_0000`
  (alpha dans l’octet rouge) au lieu de `(rgb << 8) | 0xff` ; les pastilles,
  le Joker et les tranches de cache prennent enfin leurs couleurs de jeton
  (`stack_view.rs`, `deck_dock.rs`, `deck_actions.rs`, `deck_flight.rs`).
- Test `known_apps_take_the_mockup_glyph_and_colour_and_unknowns_the_hash`.
- Q9 `applications` recapturé : pleine image **pass** (`mae=0.014887`,
  `changed=0.044770`, `luma=0.013936`), rail **pass**
  (`0.007812`/`0.028935`/`0.007777`) — amélioré depuis `0.0195`/`0.0553`/
  `0.0189`. Non-régression `bureau-nu` **pass** (`0.015348`/`0.042043`/
  `0.015255`, rail `0.007737`/`0.029095`/`0.007700`).
