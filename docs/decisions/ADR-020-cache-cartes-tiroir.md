# ADR-020 — Cache : cartes titrées dans le tiroir

- **Status:** accepted (V-006 follow-up, 2026-12-30 : le tiroir de cache peint
  les fenêtres rangées comme des cartes titrées à la forme/face du Deck, en
  grille qui se replie, à la place des rangées de liste d’ADR-012).
- **Keeps:** SUR-012 — aucune page ni aucun contrôle de Réglages en plus
  (21 pages / 123 contrôles sur les faits par défaut).

## Context

ADR-012 avait livré le tiroir de cache comme une liste de rangées
(220 px de large, 30 px par fenêtre, pastille + titre). La maquette
(`gnu6/desk`, `src/render/view.js` `renderDrawer`, `index.html` `.drawer`,
`.dcard`, `.dface`, `.dt`) peint chaque fenêtre rangée comme une **carte
titrée** : une face 48 px de large à la forme et à la face du Deck (carte à
jouer 67 px, tuile 48 px, tarot 84 px), la pastille de l’application et ses
coins initiale/suite, puis un titre centré sur deux lignes ; les cartes
s’enroulent dans le tiroir. V-006 gardait cette pile du tiroir comme reste.

## Decision

1. **Modèle de carte** (`product_stash`) : `StashEntry` porte en plus
   `icon: Option<String>` et `suit: &'static str` (♣ par défaut), remplis par
   `scene_runtime::sync_stash_entries` quand la classe de la fenêtre se résout
   dans le catalogue installé, comme les cartes du Deck ; `StashEntry::badge`
   donne l’initiale du titre.
2. **Géométrie en grille** : `DRAWER_COLUMNS = 2`, cartes de 88 px, écart
   8 px, marge 8 px, carte de `face_h + 4 + gap 4 + titre 28 + 4` px ;
   `drawer_face_height(CardForm)` rend 48/67/84 px (tuile/carte/tarot).
   `drawer_rect_with_face` / `drawer_rect` calculent le tiroir (une carte :
   une colonne de 104 px ; deux et plus : 200 px ; une ligne par deux cartes,
   croissance vers le haut ou le bas comme avant), `drawer_card_rect` place
   la carte d’un index et `drawer_target_index` résout la cible de glisser
   dans la grille.
3. **Rendu** (`deck_dock`) : chaque carte reprend la forme/face du Deck
   (`deck::held_card`) — fond ivoire/sombre, rayon 5 ou 12 (tuile), ombre,
   pastille colorée (transparente en tuile), icône résolue ou initiale,
   coins initiale/suite (sauf tuile, coin bas droit masqué en tarot) — puis
   son titre sur deux lignes en encre de surface. Le tiroir reste un membre
   du champ shell (ADR-016) ; la source atténuée, la cible bordée en primaire
   et le glisser hors tiroir pour restaurer restent ceux d’ADR-013/014.
4. **Télémétrie** : `GNOS_UX_STASH_DRAWER state=open count=… rect=…
   cards=[{i class=… title=… rect=…}] extrusion=…` remplace `rows=[…]` ;
   `tools/nested-interact.sh` lit `cards=\[\{0` et vise le centre des cartes.

## Consequences

- Tests `product_stash` : géométrie de la grille (deux cartes côte à côte,
  troisième carte repliée, largeur une colonne, hauteur vide), cibles de
  glisser, hauteurs de face par forme, initiale de carte ; les tests
  d’ordre/réordonnancement/restauration restent verts.
- Vérifié en Hyprland imbriqué (`GNOS_INTERACT_STOP` non posé, scénario
  complet) : deux cartes titrées dans le tiroir (`14b-stash-drawer.png`,
  `14c-stash-reordered.png`), réordonnancement 0→1 journalisé
  `cards=[…]` avec les nouvelles positions, restauration de la carte 0 et
  glisser hors tiroir ; sorties `STASH_OK stashed=special:stash restored=1
  title2_restored=1 drawer=1 reorder=1 remaining=special:stash;1`,
  `STASH_DRAG_OK card_to_stash=1 row_to_desktop=1 remaining=special:stash`,
  `INTERACT_OK`. Preuves sous `docs/evidence/stash-cards/`.
- Q9 v2 non-régression (tiroir fermé dans les états Q9) : `applications`
  PASS (`mae=0.0194`, `changed=0.0551`, `luma=0.0188`), `deck-jetons` PASS
  (`mae=0.0193`, `changed=0.0427`, `luma=0.0192`).
- Limites : l’état entrouvert au survol tenu (`ajar`) et les vols animés
  fenêtre ↔ carte du tiroir ne sont pas portés ; les fenêtres dont la classe
  ne résout pas d’entrée catalogue montrent l’initiale colorée au lieu de
  l’icône.
