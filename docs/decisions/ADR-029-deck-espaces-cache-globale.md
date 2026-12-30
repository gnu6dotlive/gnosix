# ADR-029 — Deck sans cartes ouvertes, aperçus dans le gestionnaire d’espaces, cache globale

- **Status:** accepted (2026-12-30, décision opérateur : « Acter et retirer
  les cartes ouvertes du Deck »).
- **Changes:** produit — le Deck n’est plus la liste des fenêtres ouvertes ;
  les aperçus des applications ouvertes vivent dans le gestionnaire
  d’espaces ; la cache à appcards est l’équivalent UX de « minimisé », une
  seule cache pour tous les moniteurs et toutes les scènes.

## Décision

1. **Deck = main** : le Deck n’affiche plus les cartes des applications
   ouvertes (les cartes créées par `deck_cards` à partir des fenêtres ne
   sont plus peintes) ; il garde les cartes épinglées de la main, les Jokers
   et les modules.
2. **Gestionnaire d’espaces** : les fenêtres ouvertes et leurs aperçus sont
   montrés dans le panneau Espaces de travail (vignettes par espace), plus
   dans le Deck.
3. **Cache = minimisé** : la cache (tiroir à cartes appcard) devient
   l’équivalent/variante UX de la minimisation ; une **seule cache** est
   partagée par tous les moniteurs et toutes les scènes (le workspace spécial
   `special:stash` et son modèle global, plus de `StashDrawer` par Deck).
4. **Flux conservés** : les gestes et contrats existants (rangement,
   restauration, vols `desktop.window ↔ deck.stash.card`, `held.card →
   desk.*`, `bar.ws`, retuilage) s’appliquent à cette cache globale ; le
   geste ADR-027 produit une carte dans la main/cache, pas une carte de
   fenêtre ouverte sur le Deck.

## Conséquences

- À implémenter : filtrage/retrait des cartes ouvertes de `deck_cards` et du
  rendu Deck, migration des aperçus vers `workspace_panel`, cache globale
  (modèle + état partagé multi-sorties), mise à jour des tests/Q9 et des
  ADR-015/020/021/025 qui décrivaient les cartes ouvertes sur le Deck.

## Livraison 2026-12-30 — Deck sans cartes ouvertes et ordre de cache partagé

- `deck::deck_cards` ne produit plus de carte pour une fenêtre ouverte non
  épinglée ; seules les cartes épinglées (main + Jokers + modules) demeurent.
  Une fenêtre ouverte rejoint sa carte épinglée si sa classe y résout
  (marque ouverte/focus) ; les aperçus des fenêtres ouvertes vivent dans le
  gestionnaire d’espaces (`workspace_panel`, lignes et miniatures WS-03/04).
- Cache globale : `product_stash` expose `stash_order_path` /
  `load_stash_order` / `save_stash_order` et
  `StashDrawer::merge_shared_order` ; l’ordre est stocké dans
  `$XDG_STATE_HOME/gnosix/stash-order` et partagé par tous les moniteurs et
  scènes. `sync_stash_entries` relit l’ordre global et l’écrit quand il
  change ; `move_entry` l’écrit.
- Tests : `open_windows_never_make_deck_cards_and_only_join_their_pinned_card`,
  `the_layout_ends_the_hand_with_a_separator_then_the_modules`,
  `pinned_hand_order_is_never_resorted_by_open_windows`,
  `one_global_cache_order_is_shared_between_monitors_and_scenes` ; suite
  1163 passés, 1 ignoré.
- Q9 : `bureau-nu` pass (`0.014337`/`0.039325`/`0.014225`), `applications`
  pass (`0.015034`/`0.045075`/`0.014082`), preuve `docs/evidence/adr029-deck/`.

## Livraison étape 2 — 2026-12-30 : cache globale (état complet) et aperçus

- `GlobalStash` (`product_stash`) porte l’état complet `StashState { open, order }`
  partagé par tous les `SceneHost` du processus (`shared_global_stash()`),
  persisté dans `$XDG_STATE_HOME/gnosix/stash-state` (écriture atomique,
  ancien `stash-order` accepté). Ouvrir/fermer/réordonner sur une sortie
  notifie et repeint les autres scènes (`register_stash_scene` /
  `notify_stash_scenes`). Plus d’état `stash_drawer_open` ni de tiroir local
  par scène.
- `product_scene::from_projection` : la cache est strictement
  `special:stash` ; les autres espaces spéciaux restent des fenêtres ouvertes.
  `workspace_manager_targets` inclut tous les espaces sauf `special:stash`, de
  sorte que chaque fenêtre ouverte non ignorée (hors popups/non mappées) a un
  aperçu dans le gestionnaire d’espaces, jamais une carte sur le Deck.
- Preuves : `docs/evidence/adr029-cache-globale/` (tests, nested
  `STASH_DRAWER_OK`, Q9 `bureau-nu`/`applications` pass). Limite : la
  notification en direct est en processus ; pas de veille de fichier
  inter-processus.
