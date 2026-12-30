# ADR-029 — Deck sans cartes ouvertes, cache globale (2026-12-30)

- `deck::deck_cards` ne crée plus de carte pour une fenêtre ouverte non
  épinglée : le Deck est la main (cartes épinglées, Jokers, modules) ; une
  fenêtre ouverte rejoint seulement sa carte épinglée si sa classe y résout
  (marque « ouverte »/focus), sinon elle n’apparaît que dans le gestionnaire
  d’espaces (aperçus déjà portés par `workspace_panel` : lignes et miniatures
  WS-03/WS-04). Tests `open_windows_never_make_deck_cards_and_only_join_their_pinned_card`,
  `the_layout_ends_the_hand_with_a_separator_then_the_modules`,
  `pinned_hand_order_is_never_resorted_by_open_windows`.
- **Cache globale unique** : l’ordre du tiroir est partagé par tous les
  moniteurs/scènes via `$XDG_STATE_HOME/gnosix/stash-order`
  (`product_stash::{stash_order_path, load_stash_order, save_stash_order,
  StashDrawer::merge_shared_order}`) ; `sync_stash_entries` relit l’ordre
  partagé avant de synchroniser et l’écrit après un changement,
  `move_entry` l’écrit aussi. Test
  `one_global_cache_order_is_shared_between_monitors_and_scenes`.
- Q9 non-régression : `bureau-nu` **pass** (`0.014337`/`0.039325`/`0.014225`),
  `applications` **pass** (`0.015034`/`0.045075`/`0.014082`).
