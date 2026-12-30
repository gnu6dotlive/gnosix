# ADR-024 — Macros : 160 ms entre étapes, glisser d’un Joker hors AppStack

- **Status:** accepted (2026-12-30 : amende ADR-021 sur le rythme d’exécution
  et le glisser-déposer des Jokers).
- **Keeps:** SUR-012 — aucune page ni aucun contrôle de Réglages en plus
  (21 pages / 123 contrôles sur les faits par défaut).

## Context

ADR-021 exécutait une macro d’un seul bloc synchrone et laissait la tuile
Joker de l’AppStack immobile au glisser ; la carte Joker du Deck se laissait
déjà saisir mais son dépôt hors du Deck tentait un lancement d’application
sur une clé `joker:…` sans entrée de catalogue (`STALE`). La maquette
(`src/render/main.js` `runMacro`, `dropStackCard`, `launchAt`, `launchFromStack`)
joue les étapes **160 ms après la précédente** (immédiatement en mouvement
réduit) et, lorsqu’un Joker est lâché sur le bureau, joue sa macro.

## Decision

1. **Rythme des étapes** (`scene_runtime/macros_host.rs`) :
   `macro_step_gap(reduced)` rend `Duration::from_millis(160)` hors mouvement
   réduit et `Duration::ZERO` en mouvement réduit. La première étape part
   immédiatement ; les suivantes sont planifiées par une boucle
   `cx.spawn` + `cx.background_executor().timer(gap)`, chaque étape étant
   appliquée sur la vue par `this.update`. Chaque reçu `GNOS_UX_MACRO_STEP`
   porte `elapsed_ms` depuis le début de la macro et le reçu final
   `GNOS_UX_MACRO state=run` porte `gap_ms`. Un échec de vue arrête la boucle.
2. **Glisser un Joker hors AppStack** (`deck/stack.rs`,
   `scene_runtime/deck_actions.rs`) : la garde `row.joker.is_none()` qui
   interdisait la saisie d’une tuile Joker est levée ; l’AppStack se replie
   au départ du glisser comme pour une application. `deck_tile_drag` porte
   pour un Joker la clé `joker:<macro>` (et la suite `★`) au lieu de
   l’entrée factice `joker-…desktop`, ce qui peint sa face Joker et donne
   sa cible au dépôt.
3. **Dépôt sur le bureau** : dans `deck_drop`, une cible `Launch` dont la clé
   est un Joker joue `run_macro(macro_id, window, cx)` au lieu de
   `launch_entry_key` ; les autres cibles (épingler dans le Deck, désépingler,
   cache) gardent leur sens. Une tuile Joker déposée sur le Deck s’épingle
   donc comme une application (`pins_after_drop` conserve `joker:…`), et
   déposée hors du Deck joue la macro (la première fenêtre n’est pas encore
   placée au point de dépôt, limite notée ci-dessous).
4. **Harnais** : l’arrêt `joker-run` vérifie désormais l’espacement mesuré des
   `elapsed_ms` (≥ 110 ms et ≤ 400 ms par intervalle, dernier ≥ 330 ms) et
   affiche `JOKER_GAP=…` ; l’arrêt `joker-drag` ouvre l’AppStack sur ★
   Jokers, saisit la tuile Joker, la dépose sur le bureau, capture
   `01h-joker-drag.png` pendant le port et exige les reçus
   `GNOS_UX_DECK_DRAG state=start source=tile key=joker:macro.focus-mode`,
   `state=drop key=joker:macro.focus-mode target=launch` et
   `GNOS_UX_MACRO state=run id=macro.focus-mode`.

## Consequences

- `macros_host.rs` (délai asynchrone, `macro_step_gap`, reçus horodatés),
  `deck/stack.rs` + test `a_joker_tile_can_be_dragged_out_for_its_macro`,
  `deck_actions.rs` (clé/suite Joker de tuile, macro au dépôt), harnais.
- Preuves imbriquées : `JOKER_GAP=0,184,364,524`, `JOKER_RUN_OK` ;
  `JOKER_DRAG_OK` avec `01h-joker-drag.png` (fantôme Joker tenu au-dessus du
  bureau, AppStack replié, cible `launch`) et macro rejouée en 4 étapes
  `elapsed_ms=0,160,320,480` ; preuves `docs/evidence/macros-jokers/`.
- Limites : une macro lancée par dépôt sur le bureau ne place pas sa première
  fenêtre au point de largage (la maquette le fait via `where`), et l’édition /
  signature de la table des macros reste S-006.
