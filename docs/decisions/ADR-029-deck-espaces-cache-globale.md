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
