# ADR-018 — Deck › Modules : menu, contexte, jetons serrés et groupes

- **Status:** accepted (portage Agnosix, 2026-12-30 : formes de modules
  restantes de la page Deck, suite d’ADR-017).
- **Keeps:** SUR-012 — le plafond passe de **21 pages / 121 contrôles** à
  **21 pages / 123 contrôles** sur les faits par défaut ; aucune page nouvelle.

## Context

ADR-017 avait porté les contrôles d’apparence du Deck, mais `ModuleForm`
ne connaissait que Jetons et Cartes. La maquette (`gnu6/desk`
`src/render/settings.js`, `src/render/deck-layout.js`, `src/render/view.js`)
en offre quatre formes — jetons, cartes, **Bouton + menu** (un seul jeton
`modmenu` qui ouvre sa fiche listant les modules) et **Selon la place**
(jetons ou menu selon la part prise par la main et la cache) — ainsi que
**Jetons serrés au repos** (`tokStack`), le **Seuil du menu** (`ctxShare`) et
**Entre les groupes** (`deckGroups` : un espace ou un sillon).

## Decision

1. **Préférences dans `DeckLookPrefs`** (`surfaces.json`, pas de nouveau
   magasin) : `ModuleForm::{Tokens, Cards, Menu, Context}`,
   `tok_stack` (true), `ctx_share_bp` (30–90, défaut 55),
   `deck_groups: DeckGroups::{Space, Groove}` (défaut `Space`). Un fichier
   ancien garde les défauts ; les bornes sont validées par `is_valid`.
2. **`DeckLook` porte la forme résolue** : `module_menu`, `tok_stack`,
   `deck_groups`, les deux écarts de groupe (`gap + 8` pour un espace,
   `1.3 × joint + 2 × 6` pour un sillon) et `module_spread`.
   `look_for_context(prefs, crowd, band)` résout `Context` : `crowd` est le
   nombre de cartes de la main plus la cache (`T.cards` de la maquette),
   `band` la largeur libre du Deck ; le menu sort quand
   `crowd × (carte + écart) > band × ctx_share`.
3. **Géométrie** : `slots` émet un unique `Slot::ModuleMenu` quand la forme
   résolue est Menu ; `DeckLayout.menu` / `DeckShape.menu` portent son
   rectangle, `menu_at`/`menu_tab_target` le ciblent. `gap_between` donne
   aux jetons voisins l’écart `−0,42 × jeton` au repos (`tok_stack`) et
   `0,75 × écart` quand une surface est ouverte (`module_spread`, le
   `modSpread` de la maquette) ; un sillon élargit les deux écarts autour du
   séparateur entre la main et les modules. `module_at` cherche parmi les
   jetons du dernier au premier pour que le jeton du dessus gagne.
4. **Rendu et comportement** : le jeton Modules (cercle ivoire, glyphe
   `category`, anneau primaire quand sa fiche est ouverte) ouvre par clic
   une fiche `DeckSheet` (`SheetItem::Module`) listant les modules épinglés
   dans leur ordre ; une rangée active le module correspondant (Settings,
   Dictation, Applications), un clic hors fiche ou sur le jeton la referme,
   et elle reste ouverte quand le pointeur s’éloigne. Le jeton est dessiné
   sous les libellés de la fiche comme une fiche de carte (`deck_wave` avec
   l’index sentinelle `usize::MAX`).
5. **Page Réglages › Deck** : le segment Forme des modules offre ses quatre
   choix avec l’aide de la maquette ; Taille des jetons et **Jetons serrés
   au repos** (bascule) restent visibles hors modules en cartes ; **Seuil du
   menu** (curseur 0,30–0,90, pas 0,05) n’apparaît qu’en mode Selon la
   place ; le groupe **Groupes** porte **Entre les groupes** (Un espace / Un
   sillon). L’inventaire des faits par défaut gagne ces deux contrôles
   (Jetons serrés, Entre les groupes), de **121 à 123** ; le plafond est
   relevé à **21 pages / 123 contrôles** par cet ADR, sans autre retrait.
6. **Reçus et harnais** : `GNOS_UX_DECK` ajoute `menu=[…]` ; la fiche émet
   les mêmes reçus `GNOS_UX_DECK_SHEET ... key=modmenu items=[module:…]` ;
   `tools/nested-interact.sh` gagne l’arrêt `deck-menu` qui ouvre la fiche,
   la capture (`01c-deck-menu-sheet.png`), la referme et rend `DECK_MENU_OK`.

## Consequences

- `surface_prefs.rs`, `deck.rs`, `deck/wave.rs`, `deck/sheet.rs`,
  `scene_runtime/deck_dock.rs`, `scene_runtime/deck_actions.rs`,
  `scene_runtime.rs` et `settings_pages.rs` portent les nouveaux champs,
  écarts, rendu et fiche ; `scene_runtime/frame.rs` ne change pas.
- Tests : `module_forms_menu_and_context_choose_the_token_row`,
  `token_stacking_and_group_gaps_follow_the_look`,
  `a_modules_menu_token_takes_the_modules_slot_and_hits`,
  `the_modules_menu_sheet_lists_one_row_per_module`,
  `the_deck_page_exposes_the_deck_look_controls`,
  `settings_controls_hold_their_ratchet` (123).
- Q9 v2 : trois paires dédiées `deck-menu`, `deck-contexte` et `deck-jetons`
  (menu explicite, contexte résolu au menu, contexte résolu aux jetons
  serrés + sillon) ; preuves sous `docs/evidence/q9-v2/`.
- Limites : le sillon n’élargit pas le bord de la cache. **Mise à jour
  2026-12-30** : la dispersion suit désormais la proximité du pointeur
  (MR !104) et le clavier du shell lorsqu’il est posé sur un module du Deck
  par Tab (`DeckKeyTarget`, `deck_keys_active`, `GNOS_UX_BAR_KEYS state=focus
  region=deck`) ; la fiche du menu porte ses icônes. **Ressort d’approche
  (2026-12-30)** : `DeckLook::module_spread` est une fraction 0–1 animée par
  `deck::spread_approach` (constante 70 ms divisée par le tempo du mouvement,
  réduction immédiate), pilotée par `tick_deck_spread` dans le driver de
  mouvement (`GNOS_UX_DECK_SPREAD state=settled value=… frames=…`), l’écart
  des jetons interpolant `−0,42 × jeton` → `0,75 × écart` ; l’écart du jeton
  de menu reste ponctuel.
