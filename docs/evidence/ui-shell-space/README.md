# Extrusions shell, négociation d’espace et upgrade visuel (2026-12-30)

## Négociation d’espace (`crates/gnos-ux-gpui/src/shell_space.rs`)

- **`shell_space::negotiate`** : géométrie pure, sans popout. Un menu
  extrude depuis son rail et négocie sa place avec les composants du shell
  déjà sortis : `Preferred` si son ancre est libre, sinon `Slide` le long du
  rail vers l’emplacement libre le plus proche (avec `gap` de 8 px), sinon
  `MinimalOverlap` (moindre recouvrement, à distance minimale de l’ancre).
  Le résultat reste toujours dans `margin` du viewport.
- **Menu contextuel de la Bar** (`scene_runtime/bar_menu.rs`,
  `scene_runtime/shell_space.rs`) : `shell_space_obstacles()` collecte Deck,
  poignée de cache, tiroir de cache ouvert, panneau AppStack, Réglages,
  gestionnaire d’espaces, overflow, popout de statut et menu tray ; le menu
  Bar glisse le long de son rail pour ne pas recouvrir le Deck et consigne
  `GNOS_UX_SHELL_SPACE surface=bar_menu strategy=… dx=… dy=… overlap_before=…
  overlap_after=…`. `field_member`/`join_bridge` suivent le nouveau rect : le
  menu reste un membre du champ shell, joint au rail.
- **Fiches du Deck** (`deck_actions.rs`) : la hauteur voulue par
  `sheet_height` est négociée avec la place disponible entre le Deck et le
  bord/la Bar opposés (`fit_sheet_height`, minimum une ligne) ; si elle est
  réduite, le reçu `GNOS_UX_SHELL_SPACE surface=deck_sheet strategy=fit
  wanted=… fitted=… available=…` le dit et le contenu est borné à la fiche.
- Tests : `shell_space` **6 passés** (ancre libre, glissement vertical pour
  éviter le Deck, glissement horizontal autour d’un panneau, moindre
  recouvrement sans place libre, marge viewport, ajustement de fiche).

## Upgrade visuel Réglages : la rangée de nav rejoint la carte de page

- `settings_panel::nav_join_for` calcule le pont de la maquette
  (`.nv.joins` + `.panel[data-join]::before`) : quand la rangée courante de
  navigation touche le côté de la carte de page (dernière colonne), ses coins
  droits sont carrés et un pont de la couleur de la carte traverse le gap de
  16 px, aligné sur la hauteur de la rangée ; rien n’est peint si la rangée
  n’est pas dans la dernière colonne ou sort de la carte.
- Test : `the_current_nav_row_joins_the_page_card_when_it_touches_it`.
- Effet Q9 : `reglages-deck` passe de `mae 0.019745` à **`0.016107`**
  (`changed 0.072693`, `luma 0.015497`).

## Q9 non-régression (même binaire)

| état | mae | changed | luma | verdict |
|---|---|---|---|---|
| `bar-menu` | 0.014679 | 0.042248 | 0.014548 | pass |
| `deck-menu` | 0.016835 | 0.044355 | 0.016763 | pass |
| `reglages-deck` | 0.016107 | 0.072693 | 0.015497 | pass |
| `bureau-nu` | 0.016744 | 0.045526 | 0.016639 | pass |
| `applications` | 0.015041 | 0.045130 | 0.014088 | pass |

Rapports dans ce dossier. Suite `gnos-ux-gpui --lib` : **1179 passés,
1 ignoré** ; `cargo fmt --all --check`, i18n `691/691`, clippy `-D warnings`,
`cargo xtask ci` verts.

## Extension 2026-12-30 — obstacles de tous les composants du shell

`shell_space_obstacles` inclut désormais aussi le panneau Réglages rapides
(`utilities`), le panneau de session, l’OSD volume/luminosité et le centre de
notifications (drawer), en plus du Deck/cache/tiroir, de l’AppStack, de
Réglages, du gestionnaire d’espaces, du débordement, du bar_popout et du menu
tray. Les menus contextuels négociés (Bar, tray) et les fiches du Deck
donnent donc place à tous les composants debout sur la sortie.
