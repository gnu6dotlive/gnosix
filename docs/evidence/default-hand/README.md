# Main par défaut (V-006, ADR-015 amendé) — 2026-12-30

**Changements :** `deck::default_pins` résout les six rôles de la main
maquette (Files, Terminal, Editor, Browser, Music, Chat) dans cet ordre, par
catégories freedesktop d’abord — `FileTools` accepté aux côtés de
`FileManager` pour Fichiers — puis, si aucune entrée ne porte la catégorie,
par les identifiants/noms usuels des applications de ce rôle (Nautilus,
Kitty, Code/Text Editor, Firefox, Spotify, Discord…). Un même logiciel ne
remplit qu’un rôle. Le septième emplacement de la main maquette (Joker
« Mode focus ») reste hors main faute d’autorité des macros (V-008), comme
documenté dans l’ADR-015.

**Tests :** `gnos-ux-gpui --lib --features component-lab` :
`default_cards_follow_the_mockup_roles_in_order`,
`default_cards_fall_back_to_the_generic_player_and_never_repeat_an_app`,
`default_roles_cover_file_tools_and_mockup_names_without_categories`,
`default_roles_prefer_a_category_match_over_a_name_hint` ; total
**1112 passés, 1 ignoré**.

**Imbriqué `tools/nested-smoke.sh` (XDG isolé, catalogue `/usr/share`) :**
`GNOS_UX_DECK_PINS status=default source=catalog count=5
pins=[com.mitchellh.ghostty.desktop;micro.desktop;google-chrome-beta.desktop;mpv.desktop;org.telegram.desktop.desktop]`
— les six rôles sont couverts dès qu’un gestionnaire de fichiers est installé
(`FileManager`/`FileTools` ou nom usuel) ; `SMOKE_OK layers=6`. Capture
`nested-smoke.png`, reçus `receipts.log`.

**Q9 v2 (recapture complète des 15 états) :** tous **pass**. `bureau-nu`
`mae=0.0133`, `changed=0.0327`, `luma=0.0130` (rail `0.0071`/`0.0281`/
`0.0071`) ; `applications` `0.0195`/`0.0552`/`0.0189` ; `deck-jetons`
`0.0193`/`0.0425`/`0.0192` ; `deck-formes` luma `0.0081` ; `reglages` luma
`0.0193`. Rapports `q9-bureau-nu-report*.json`.

**Mise à jour 2026-12-30 (ADR-021)** : l’autorité des macros est portée ;
la main par défaut ajoute le Joker `joker:macro.focus-mode` en septième
carte et le rôle Fichiers accepte `Filesystem` en dernier recours. Le reçu
ci-dessus (`count=5`, sans Joker) est celui de l’incrément ADR-015 ; la
recapture `docs/evidence/macros-jokers/` montre `count=7` avec le Joker.
