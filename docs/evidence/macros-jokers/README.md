# Macros et Jokers (V-008, ADR-021) — preuves du 2026-12-30

**Décision :** `docs/decisions/ADR-021-autorite-macros-jokers.md`.

**Imbriqué `GNOS_INTERACT_STOP=jokers`** (XDG isolé, catalogue `/usr/share`) :
l’AppStack ouvert, le rail ★ Jokers sélectionné, montre la table dans son
ordre — **Focus mode** (cible, joker de la main par défaut, marque épinglée)
puis **Morning** (soleil) — avec leurs pastilles roses `#f5b2e0`. Capture
`08d-appstack-jokers.png` ; reçu
`GNOS_UX_APPSTACK state=settled … scope=jokers … tiles=[{entry=joker-macro-focus-mode.desktop …};{entry=joker-macro-morning.desktop …}]`.
Le harnais vérifie aussi que les deux tuiles sont présentes
(`JOKERS_CAPTURE_OK`).

**Main par défaut :** `nested-smoke.sh` (XDG isolé) :
`GNOS_UX_DECK_PINS status=default source=catalog count=7
pins=[gparted.desktop;com.mitchellh.ghostty.desktop;micro.desktop;google-chrome-beta.desktop;mpv.desktop;org.telegram.desktop.desktop;joker:macro.focus-mode]`
— les six rôles applicatifs (dont le repli `Filesystem` pour Fichiers quand
aucun `FileManager`/`FileTools` n’est installé) puis le Joker **Focus mode**
en septième carte ; capture `deck-default-hand.png`, `SMOKE_OK layers=6`.

**Exécution d’une macro :** `GNOS_INTERACT_STOP=joker-run` avec
`GNOS_INTERACT_SCENE_DATA_DIRS` pointant sur un annuaire sans `applications`
(les étapes de lancement ne démarrent donc aucune application externe) :
clic sur la carte Joker `joker:macro.focus-mode`, reçus
`GNOS_UX_MACRO_STEP id=macro.focus-mode index=0 action=wm.ws.3 outcome=Skipped detail=no_workspace_3`,
`index=1 action=launch.terminal … no_application_for_terminal`,
`index=2 action=launch.browser … no_application_for_browser`,
`index=3 action=notifications.dnd … dnd_unavailable`,
`GNOS_UX_MACRO state=run id=macro.focus-mode name="Focus mode" steps=4 ran=0 skipped=4`
et `JOKER_RUN_OK` ; reçus `receipts.log`.

**Tests :** `macros::tests` (table, étapes, clés Joker, recherche par nom),
`deck::tests::deck_cards_resolve_a_joker_pin_to_the_mockup_focus_macro_card`,
`deck::stack_content::tests::jokers_are_counted_in_the_star_scope_and_never_in_all_or_a_suit`,
`deck::stack::tests::the_jokers_tab_lists_the_macros_and_enter_runs_one`,
`scene_runtime::macros_host::tests::workspace_labels_yield_their_number`.
Suite `gnos-ux-gpui --lib --features component-lab` : **1121 passés,
1 ignoré**.

**Q9 v2 (recapture des 15 états) :** tous **pass** — `applications`
`mae=0.0153 / changed=0.0453 / luma=0.0148` (rail `0.0102/0.0322/0.0102`),
`bureau-nu` `0.0093/0.0272/0.0091`, `deck-formes` luma `0.0078`,
`deck-jetons` `0.0176/0.0422/0.0175`, `reglages` luma `0.0154`.

## ADR-024 — 160 ms entre étapes et glisser d’un Joker (2026-12-30)

**Rythme des étapes** (`GNOS_INTERACT_STOP=joker-run`,
`GNOS_INTERACT_SCENE_DATA_DIRS=/tmp/opencode/scene-data`, catalogue vide) :
`GNOS_UX_MACRO_STEP … elapsed_ms=0,184,364,524`, `JOKER_GAP=0,184,364,524`,
`JOKER_RUN_OK`, `GNOS_UX_MACRO state=run … gap_ms=160` — preuves
`02-gap-receipts.log`. En mouvement réduit les étapes s’enchaînent sans
attente (`macro_step_gap(true) == Duration::ZERO`, test unitaire).

**Glisser une tuile Joker hors de l’AppStack** (`GNOS_INTERACT_STOP=joker-drag`,
même catalogue vide) : l’AppStack s’ouvre, on sélectionne ★ Jokers, on
saisit la tuile `joker-macro-focus-mode`, on la porte au-dessus du bureau
(capture `01h-joker-drag.png` : fantôme Joker tenu, anneau de cible `launch`,
AppStack replié), puis on la lâche : `GNOS_UX_DECK_DRAG state=start source=tile
key=joker:macro.focus-mode`, `state=drop key=joker:macro.focus-mode
target=launch`, macro `elapsed_ms=0,160,320,480`, `JOKER_DRAG_OK` — preuves
`03-drag-receipts.log`.
