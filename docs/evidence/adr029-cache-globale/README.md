# ADR-029 étape 2 — cache globale unique + aperçus dans le gestionnaire d’espaces

## Cache globale unique (état partagé, pas seulement l’ordre)

- **`product_stash::StashState`** : `{ open: bool, order: Vec<String> }`, persisté
  dans `$XDG_STATE_HOME/gnosix/stash-state` au format texte
  (`open=true|false`, `order=<clé>` par ligne, écriture atomique tmp+rename,
  ancien fichier `stash-order` accepté en repli).
- **`product_stash::GlobalStash`** ; un seul handle par processus
  (`shared_global_stash()`), cloné par chaque `SceneHost` (tous les moniteurs
  et toutes les scènes) :
  - `is_open`, `set_open`, `toggle_open`, `order`, `set_order`,
    `merge_observed`, `move_entry`, `snapshot` ; chaque mutation persiste
    l’état complet ;
  - ouvrir/fermer/réordonner depuis une sortie change immédiatement l’état
    vu par les autres handles ;
  - **notification multi-scènes** : `register_stash_scene` /
    `notify_stash_scenes` repaint les autres `SceneHost` (la scène qui mute
    est déjà dans son propre update et se notifie elle-même) ; plus de
    `stash_drawer_open` ni de `StashDrawer` d’état par scène.
- `sync_stash_entries` fusionne les clés observées dans l’ordre global et
  construit les entrées avec `entries_in_order` (ordre partagé, nouvelles
  fenêtres ajoutées à la fin).
- Tests : `one_global_cache_state_is_shared_across_scenes_open_and_order`,
  `the_global_cache_open_flag_and_order_persist_and_accept_the_legacy_file`,
  `entries_follow_the_shared_order_and_append_new_windows`.

## Aperçus : tous les fenêtres ouvertes dans le gestionnaire d’espaces

- **Cache = `special:stash` uniquement** (`product_scene::from_projection`) :
  les autres espaces spéciaux (`special:scratch`, …) ne sont plus aspirés dans
  la cache ; leurs fenêtres restent des applications ouvertes.
- **Gestionnaire d’espaces** : `workspace_manager_targets` inclut tout espace
  sauf `special:stash` (les autres spéciaux avec fenêtres sont donc
  prévisualisables) ; les seuls exclus restent les popups/surfaces non
  applicatives (`workspace_window_is_ignored`: `Unmapped`, classe vide,
  `xwl_popup`, `hide_in_bar`).
- Test `every_open_window_preview_belongs_to_the_workspace_manager_except_the_one_cache` :
  une fenêtre normale, une sur `special:stash`, une sur `special:scratch` et
  un popup → seule la fenêtre `special:stash` est dans
  `stashed_applications`, les fenêtres ouvertes non ignorées sont toutes
  rattachées à une cible du gestionnaire d’espaces, et aucune carte ouverte
  n’est créée sur le Deck (`deck::tests::open_windows_never_make_deck_cards_and_only_join_their_pinned_card`).
- Preuve imbriquée (`GNOS_INTERACT_STOP=stash-drawer`,
  `nested-stash-drawer.log`) : pendant que le terminal est sur l’espace 1,
  `GNOS_UX_WORKSPACES … cards=[{1 active=true windows=1}]` (aperçu dans le
  gestionnaire d’espaces) et le Deck ne porte que la main épinglée
  (`windows=0`) ; déplacé vers `special:stash`,
  `GNOS_UX_STASH state=observed count=1` ; clic sur la poignée →
  `GNOS_UX_STASH_DRAWER state=open count=1 … extrusion=field` et fichier
  `stash-state` `open=true` + `order=<clé>` ; second clic →
  `state=closed` et `open=false` ; sortie `STASH_DRAWER_OK`.

## Q9 non-régression

- `bureau-nu` **pass** (`mae=0.009289`, `changed=0.026997`,
  `luma=0.009029`).
- `applications` **pass** (`0.015147 / 0.045131 / 0.014198`).
- Suite `gnos-ux-gpui --lib` : **1167 passés, 1 ignoré**.

## Limite

- La synchronisation en direct est en processus (le multi-sorties de
  `gnos-ux-scene` vit dans un seul processus). Deux processus distincts qui
  ouvriraient `gnos-ux-scene` partagent le fichier au démarrage/écriture mais
  ne se notifient pas en direct (pas de surveillance de fichier).
