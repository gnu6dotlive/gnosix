# ADR-021 — Autorité des macros et Jokers (V-008)

- **Status:** accepted (2026-12-30 : la table des macros par défaut est
  l’autorité native ; les Jokers sont dans l’AppStack, la main par défaut et
  le Deck).
- **Keeps:** SUR-012 — aucune page ni aucun contrôle de Réglages en plus
  (21 pages / 123 contrôles sur les faits par défaut).

## Context

ADR-019 avait laissé ★ Jokers sélectionnable mais vide
(`StackEmpty::NoMacros`) et ADR-015 laissait la main par défaut sans le
septième emplacement Joker, faute d’autorité des macros côté natif. La
maquette (`gnu6/desk` `src/controls/controls.js`, `src/render/seed.js`,
`src/appstack/search.js`) porte une table de macros (`macro.focus-mode`,
`macro.morning`), leur Joker `joker:<macro id>` dans la main et l’onglet
★ Jokers cherché par nom seulement (jamais dans « Tout », K3).

## Decision

1. **`macros.rs` est l’autorité pure** : table `DEFAULTS` dans l’ordre
   maquette — `macro.focus-mode` « Focus mode » (icône Tabler `target`,
   étapes `wm.ws.3`, `launch.terminal`, `launch.browser`,
   `notifications.dnd`) et `macro.morning` « Morning » (`sun`, `wm.ws.1`,
   `launch.browser`, `launch.files`). `parse_step` lit ces actions en
   `MacroStep::{Workspace, Launch(DefaultRoleKind), DoNotDisturb}` ;
   `joker_key`/`joker_macro` portent la clé `joker:macro.<id>` ;
   `search_score` ne cherche que le nom affiché (K3).
2. **Exécution** (`scene_runtime/macros_host.rs`) : une macro joue ses
   étapes dans l’ordre avec les autorités existantes — espace de travail
   observé par le contrôleur de produit (`activate_workspace_intent`),
   lancement d’application par rôle ADR-015 (`deck::role_entry` + lancement
   typé), `notifications.dnd` par la session de notifications ; une étape
   sans autorité ou sans application est **sautée et comptée** (reçus
   `GNOS_UX_MACRO_STEP … outcome=Skipped detail=…`, `GNOS_UX_MACRO state=run
   … ran=… skipped=…`), jamais remplacée silencieusement.
3. **Jokers dans l’AppStack** : `AppRow::joker` porte l’id de macro ;
   `refresh_stack_rows` ajoute les Jokers en mode Nom uniquement (ordre de
   table au repos, score fuzzy en recherche), hors « Tout » et des quatre
   suites, comptés seulement dans ★ Jokers (K1–K3). `StackTab::Jokers`
   dispose les tuiles sans en-têtes alphabétiques ; Entrée/clic renvoie
   `StackOutcome::macro_run` et joue la macro (K4), l’AppStack se referme
   comme après un lancement si `close_on_launch`. Les tuiles Jokers peignent
   la pastille rose `#f5b2e0` et l’icône Tabler de la macro.
4. **Main par défaut et Deck** : `deck::default_pins` ajoute le Joker
   `joker:macro.focus-mode` en septième position ; `deck_cards` résout les
   pins Joker en cartes `suit ★` (nom traduit, entrée nulle) ; le Deck peint
   la pastille rose et l’icône de la macro, le fantôme tenu suit ; un clic
   sur une carte Joker joue la macro (`activate_deck_card`). Le repli
   `Filesystem` complète le rôle Fichiers quand aucun
   `FileManager`/`FileTools` n’est installé (six rôles applicatifs + Joker
   = sept cartes comme la main maquette).
5. **Repli vide** : `StackEmpty::NoMacros` (« No macros in the registry. »)
   ne s’affiche plus que si le registre est vide ou hors recherche par nom.

## Consequences

- Nouveaux fichiers `crates/gnos-ux-gpui/src/macros.rs`,
  `crates/gnos-ux-gpui/src/scene_runtime/macros_host.rs` ; `lib.rs`,
  `scene_runtime.rs`, `scene_runtime/appstack.rs`, `deck.rs`,
  `deck/stack*.rs`, `deck/stack_view.rs`,
  `scene_runtime/deck_actions.rs`, `scene_runtime/deck_dock.rs`,
  `fr.json` (Focus mode/Matin, message de repli) et
  `tools/nested-interact.sh` (arrêts `jokers` et `joker-run`,
  `GNOS_INTERACT_SCENE_DATA_DIRS`) mis à jour.
- Vérifié en imbriqué : ★ Jokers montre Focus mode puis Morning
  (`08d-appstack-jokers.png`), la main par défaut compte 7 cartes
  (`GNOS_UX_DECK_PINS … joker:macro.focus-mode`), un clic sur le Joker joue
  la macro et journalise chaque étape (`JOKER_RUN_OK`). Preuves
  `docs/evidence/macros-jokers/`.
- Q9 v2 recapturée : **les 15 états passent**, avec un gain net
  (`applications` luma 0.0189 → 0.0148 ; `reglages` 0.0193 → 0.0154 ;
  `bureau-nu` 0.0130 → 0.0091) : la grille de sept cartes de la main
  native s’aligne sur celle de la maquette, Joker compris.
- Limites : la table est en lecture seule (création/édition des macros et
  la table signée de raccourcis restent S-006/Contrôles) ; les macros
  jouent leurs étapes sans délai de 160 ms entre elles ; le glisser d’une
  tuile Joker hors de l’AppStack n’est pas porté (le Joker s’y joue et se
  glisse depuis le Deck).
