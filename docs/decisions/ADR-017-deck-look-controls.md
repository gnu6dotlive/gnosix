# ADR-017 — Réglages › Deck : les contrôles de l’apparence des cartes et des modules

- **Status:** accepted (portage Agnosix, 2026-12-30 : exposition des
  préférences `DeckLookPrefs` livrées par MR !101 dans Réglages › Deck).
- **Keeps:** SUR-012 — le plafond reste **21 pages / 121 contrôles** sur les
  faits par défaut ; aucune page nouvelle, aucun contrôle hors du plafond.

## Context

MR !101 a livré le modèle et le rendu des formes et états du Deck
(`DeckLookPrefs` dans `surfaces.json` : forme tuile/carte/tarot, face
ivoire/sombre, taille 36–72 px, composition rangée/éventail avec arc,
rotation et élévation, modules en jetons ou en cartes avec échelle, languette
de nom et hauteur). Ces valeurs étaient stockées et rendues, mais aucun
contrôle de Réglages ne permettait de les choisir : la page Deck gardait les
sept réglages historiques de la vague et de la place, les contrôles AppStack
(Q4) et les modules.

La maquette Agnosix (`gnu6/desk` `src/render/settings.js`, page `deck`) groupe
ces choix en **Cartes** (forme, face, taille, grossissement, nom au survol,
hauteur du nom), **Modules** (forme, taille des jetons) et **Composition de
la main** (rangée/éventail, arc, rotation maximale, élévation au centre). Le
grossissement, la portée, le tempo et les épingles/modules restent les
contrôles natifs existants.

## Decision

1. **Douze contrôles `SurfaceSetting`** sur la page Deck, dans le même
   `DeckLookPrefs` porté par `surfaces.json` (pas de nouveau magasin) :
   - `DeckCardForm` (segment Tuile / Carte / Tarot) ;
   - `DeckCardFace` (segment Ivoire / Sombre) ;
   - `DeckCardSize` (curseur 36–72 px, pas 1) ;
   - `DeckCardTab` (interrupteur Nom au survol) ;
   - `DeckTabHeight` (curseur 18–40 px, pas 1) ;
   - `DeckModuleForm` (segment Jetons / Cartes) ;
   - `DeckModuleScale` (curseur 40–100 % du petit côté, pas 2) ;
   - `DeckComposition` (segment Rangée / Éventail) ;
   - `DeckFanArc` (curseur 0–100 centièmes, pas 5) ;
   - `DeckFanRotation` (curseur 0–20°, pas 1) ;
   - `DeckFanLift` (curseur 0–30 px, pas 1) ;
   - `DeckReserve` (interrupteur « Réserver sa place »), adossé à
     `DeckLookPrefs.reserve_deck` : `edge_reservation::edge_zones_with_deck`
     réserve la bande du Deck sur son bord (zone = marge + hauteur du Deck)
     quand il est activé.
2. **Les segments passent par `SurfaceChoice`** (comme la teinte de
   Apparence) ; les interrupteurs et curseurs par `Surface(setting, ±1)`,
   avec les mêmes bornes que `DeckLookPrefs::is_valid`. Chaque changement
   sauvegarde `surfaces.json`, annonce `SettingsChanged` et rafraîchit la
   scène : le Deck se redessine avec la nouvelle forme/éventail sans
   redémarrage (reçus `GNOS_UX_SETTINGS_LIVE surface=…`).
3. **Dépendances (S-005)** : la face est masquée en forme tuile (une tuile n’a
   pas de face) ; la hauteur du nom est masquée quand le nom au survol est
   coupé ; la taille des jetons est masquée quand les modules sont en cartes ;
   les trois curseurs de l’éventail ne paraissent qu’en composition Éventail.
   Les valeurs restent stockées et ne sont pas perdues en changeant de mode.
4. **La page Deck reprend la disposition Agnosix de la maquette** : les
   groupes **Place** (bord du Deck segmenté Auto/Bas/Haut/Gauche/Droite,
   réserver sa place, masqué jusqu’au bord), **Cartes**, **Modules**,
   **Composition** et **La vague** sont peints en lignes flex (`settings_panel`
   `layout_deck`, `deck_row`) : le contrôle se place à droite du libellé
   quand l’ensemble tient, sous le libellé sinon ; les aides se replient dans
   la colonne du libellé, les interrupteurs sont des bascules 34×20
   (`SettingsLine::Toggle`), les curseurs ont la piste 160 px et la valeur
   alignée à 64 px de la maquette. Les anciens contrôles de profil (bord,
   masqué, grossissement, portée, tempo) sont rendus en segments/curseurs
   quand le client de profil est compilé (`profile_writes`) et en valeurs
   sinon ; `Deck form` et `Tab shoulders` ne figurent plus sur la page (leurs
   valeurs restent stockées) et la page utilise la barre de défilement des
   pages Agnosix.
5. **Plafond SUR-012 : 21 pages / 121 contrôles** sur les faits par défaut.
   L’inventaire par défaut passe de **113 à 121** contrôles (les huit
   contrôles visibles par défaut : forme, face, taille, nom, hauteur, forme
   des modules, taille des jetons, composition ; les contrôles de profil
   ci-dessus restent des `Value` sur ces faits et ne sont pas comptés) ; les
   trois curseurs d’éventail sont des contrôles dépendants, comme les trois
   valeurs du ressort de matière personnalisé (ADR-001), et n’ajoutent rien
   hors du mode Éventail. Aucune page n’est ajoutée, aucun autre contrôle
   n’est retiré du budget.
5. **Libellés et aides** suivent la maquette anglaise (source) et sa
   traduction française (`fr.json`) ; le vocabulaire de carte (tuile, carte,
   tarot, ivoire, sombre) et l’aide de l’éventail sont repris tels quels.

## Consequences

- `settings_pages.rs` : `SurfaceSetting` gagne les douze variantes,
  `deck_look_lines` construit les segments/curseurs/interrupteurs et
  `PageId::Deck` les insère avant les modules et l’AppStack ; le commentaire
  du ratchet et `AGENTS.md` nomment ADR-017 ; le test
  `settings_controls_hold_their_ratchet` reste à **121** et passe.
- `scene_runtime/utilities.rs` applique les nouveaux `Surface` et
  `SurfaceChoice` sur `DeckLookPrefs`, avec tests de pas et de bornes dans
  `surface_prefs.rs`, `settings_pages.rs` et
  `settings_panel::deck_rows_wrap_like_the_mockups_flex_rows` (placement
  au-delà/à côté, largeurs et dépendances).
- `edge_reservation::edge_zones_with_deck` et `sync_edge_reservation`
  réservent la bande du Deck quand `reserve_deck` est vrai (test des zones).
- Le harnais imbriqué (`tools/nested-interact.sh`) gagne l’arrêt
  `reglages-deck` et vérifie qu’un clic de segment change la forme des cartes
  (`GNOS_UX_SETTINGS_LIVE surface=DeckCardForm choice=… outcome=Ok(())`,
  `surfaces.json` mis à jour, capture `09b-settings-deck.png`).
- Q9 v2 : nouvelle paire dédiée `reglages-deck` (page Deck ouverte côté natif
  et maquette, mouvement réduit) ; preuve sous
  `docs/evidence/q9-v2/reglages-deck/`.
- Le plafond par défaut reste 121 ; les faits avec écriture de profil peuvent
  exposer davantage de contrôles de Bar/Deck historiques, comportement
  antérieur non modifié par cet ADR.
