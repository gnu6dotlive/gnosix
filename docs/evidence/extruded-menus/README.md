# Menus et surfaces extrudés — vérification surface par surface (2026-12-30)

Chaque surface contextuelle ou sortante est un membre du champ shell
(`ShellField`) : son corps est tracé avec le cadre et la Bar, le congé de
jointure fait le raccord, et la couche UI ne peint plus que son contenu
quand `shell_field_paint::paints` ou `field_painted` le confirme. Cette passe
verrouille la topologie de chaque famille et rejoue les captures imbriquées
avec les reçus `GNOS_UX_SHELL_FIELD`.

## Topologie (tests `gnos-ux-gpui --lib --features component-lab`)

| Surface | Test | Résultat |
|---|---|---|
| Menu de module / Bar / ajout, 4 côtés, révélation 0 / 0,5 / 1 | `scene_runtime::bar_menu::tests::every_bar_menu_joins_the_shell_field_as_one_piece` | 1 composant, 1 trou, 1 contour (12 combinaisons) |
| Menu de zone de notification, 4 côtés | `tray_menu_extrusion::tests::every_tray_menu_joins_the_shell_field_as_one_piece` | 1 composant, 1 trou, 1 contour |
| Fiche Modules du Deck (onglet/vague) | `shell_field_paint::tests::a_deck_action_sheet_is_one_field_piece_with_the_frame`, `a_sheet_is_painted_where_its_content_is_laid` | 1 pièce, contenu couvert |
| Panneau AppStack sur Deck fusionné | `shell_field_paint::tests::the_appstack_panel_joins_the_fused_deck_field` | 1 composant, 1 trou, 1 contour |
| Tiroir de cache soudé au Deck | `shell_field_paint::tests::a_fused_deck_and_its_stash_drawer_are_one_field_piece` | 1 composant, 1 trou, 1 contour |
| Popouts / statuts / OSD / débordement | `a_bar_popout_joins_the_frame_as_one_field_piece`, `a_surface_out_of_a_top_bar_reaches_into_it`, `a_drawer_reaches_into_the_frame_on_its_flush_sides_only` | 1 pièce ou rejointe par le côté affleurant |
| Réglages / panneaux flush | `a_settings_drawer_flush_with_the_frame_joins_it_and_an_inset_one_does_not` | flush = 1 pièce ; en retrait = 2 composants (repli propre documenté) |

## Captures imbriquées (`tools/nested-interact.sh`)

Harnais avec assertions `GNOS_UX_SHELL_FIELD … edge_loops=1
continuous=true` sur la dernière empreinte du champ après ouverture :

- `GNOS_INTERACT_STOP=bar-menu` → `BAR_MENU_CAPTURE_OK`, `members=2`,
  `01-bar-menu.png` (menu de l'horloge soudé au rail).
- `GNOS_NESTED_SURFACES_JSON='{"deck_look":{"module_form":"menu"}}'
  GNOS_INTERACT_STOP=deck-menu` → `DECK_MENU_OK`, `members=3`,
  `02-deck-menu.png` (fiche Modules du Deck, onglet + vague + base).
- `GNOS_INTERACT_STOP=utilities` → `UTILITIES_CAPTURE_OK`, `members=2`,
  `03-utilities.png` (enveloppe Réglages rapides jointe à la Bar).
- `GNOS_INTERACT_STOP=applications` → `APPLICATIONS_CAPTURE_OK`, `members=2`,
  `04-appstack.png` (panneau AppStack joint au Deck).
- Q9 v2 déjà couverts et recapturés les jours précédents : `bar-menu`,
  `bar-edition`, `deck-menu`, `deck-contexte`, `utilities`, `applications`,
  `matiere-photo` (`matiere-photo` pour la matière sur photo).

## Limite documentée

Réglages (`Settings`) reste une carte flottante à fond propre (comme la
maquette `.panel`) et n'entre dans le champ que par la variante flush testée ;
les surfaces qui portent leur propre opacité (`surface_alpha`) sortent du
champ et peignent leur propre contour, comportement voulu par ADR-016.
