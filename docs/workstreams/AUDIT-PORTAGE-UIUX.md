# Revue exhaustive du portage UI/UX Agnosix → Gnosix (2026-12-30)

Matrice surface / comportement / preuve. **OBSERVED** = vérifié par test ou
harnais ; **QUALIFIED** = paire Q9 ou mesure ; **OPEN** = hors périmètre ou
limite documentée. Aucune ligne n’est réputée portée sans preuve nommée.

## Surfaces et pages

| Surface / comportement | Implémentation native | Preuve | État |
|---|---|---|---|
| Bar (modules, flancs, thème Ivory) | `reference_bar`, `product_bar`, `bar_pointer_routing` | Q9 `bureau-nu`/`bar-menu`/`bar-edition`/`utilities`/`ivoire` pass ; `cargo xtask ci` 44/44 | QUALIFIED |
| Bar en transit (armes dans le champ) | `bar_travel`, `shell_field_paint` (ADR-023) | imbriqué `bar-travel` `BAR_TRAVEL_CAPTURE_OK` ; `docs/evidence/bar-travel/` | OBSERVED |
| Menus extrudés (Bar, tray, Dech sheet, Settings) | `shell_field_paint`, `explosion` champ | MR !114 : tests topologie 4 côtés + `GNOS_UX_SHELL_FIELD` ; `docs/evidence/extruded-menus/` | OBSERVED |
| Deck (rangée, formes, éventail, tuiles, groupes, jetons, contexte) | `deck::wave`, `deck::stack`, `deck_dock` | Q9 `deck-formes`/`eventail`/`tuiles`/`menu`/`contexte`/`jetons` + `bureau-nu` pass ; `CARGO xtask ci` | QUALIFIED |
| AppStack (panneau flottant, rail 4 suites + ★, recherche, jokers, marques) | `deck/stack.rs`, `deck/stack_view.rs`, `appstack.rs` | Q9 `applications` pass (`0.0149/0.0448/0.0139`) ; test `known_apps_take…`, `appstack_marks_follow…` | QUALIFIED |
| AppStack pastilles | `catalog_app`/`appstack_colour` + bug alpha `(rgb<<8)|0xff` corrigé | Q9 `applications` amélioré ; `docs/evidence/v008-appstack-glyphes/` | QUALIFIED |
| Réglages — 23 pages, 253 contrôles | `settings_pages.rs` (ratchet 253), `settings_panel/view` | `settings_controls_hold_their_ratchet` ; Q9 `reglages`/`reglages-deck`/`reglages-mouvements`/`reglages-controles` pass | QUALIFIED |
| Contrôles — 93 contrôles, TextField clavier, bloc signé, écarts, reçus, écriture/rollback | `shortcuts.rs`, `surface_prefs.rs`, `settings_*`, `utilities.rs` | test write/rollback/simulate ; harnais `reglages-controles` ; Q9 4/4 pass ; `docs/evidence/q9-v2/reglages-controles/` | QUALIFIED |
| Macros / Jokers (table, 160 ms, glisser, lieu de dépôt) | `macros.rs`, `macros_host.rs` (ADR-021/024) | imbriqué `joker-drag` (`MacroPlace`, `place_decides`), `joker-gap`, `joker-drag` | OBSERVED |
| Dictionnaire / Dictée / panneaux WS / Notifications / Session | modules natifs existants | tests unitaires + `GNOS_UX_*` reçus ; hors paires Q9 dédiées | OBSERVED (partiel) |
| Matière (loi, photo, Ivory, ombres) | `material_image`, `shell_field_paint`, `theme.rs` | Q9 `matiere`/`ivoire` pass ; test `ivory_shadow_tokens…` ; `docs/evidence/v009-ivory-shadows/` | QUALIFIED |

## Contrats de vol (`motion_contracts`, 14 contrats / 12 vols)

| Contrat | Chemin natif | Preuve | État |
|---|---|---|---|
| `held.card -> deck.*` | `start_deck_flight` (drop Insert) | imbriqué `deck-flight`, `DECK_FLIGHT_OK` | OBSERVED |
| `* -> *` (tuile → Deck) | `start_deck_flight` (DragSource::Tile) | code + test `motion_for` | OBSERVED |
| `desktop.window -> deck.stash.card` | `start_stash_flight` (DropTarget::Stash) | imbriqué `stash-flight` `STASH_FLIGHT_OK` | OBSERVED |
| `deck.stash.card -> desktop.window` | `start_stash_restore_flight` (tiroir clic + glisser) | imbriqué `stash-restore-flight` `STASH_RESTORE_FLIGHT_OK` | OBSERVED |
| `held.card -> desktop.window` | `start_launch_flight` (DropTarget::Launch) | imbriqué `launch-flight` `LAUNCH_FLIGHT_OK` | OBSERVED |
| `appstack.card -> desktop.window` | `start_launch_flight` (DragSource::Tile) | test `motion_for` + bras partagé | OBSERVED (code) |
| `held.card -> bar.ws` | `start_bar_ws_flight` + `move_application` | imbriqué `bar-ws-flight` `BAR_WS_FLIGHT_OK` (déplacement `ClientTransport` en bac à sable) | OBSERVED |
| `desktop.layout` (retuilage) | `start/apply/tick_deck_retile` | test `a_retile_slides…` ; imbriqué `deck-flight` `GNOS_UX_RETILE` | OBSERVED (cartes du Deck ; fenêtres Hyprland non animées) |
| `desktop.window -> held.window`, `held.window -> desktop.window`, `held.window -> deck.stash.card` | aucun chemin | `motion.js` déclare ces contrats mais aucun appel dans `desk/src/render/*` | OPEN (sans chemin maquette) |

## Limites résiduelles / décisions

1. **Retuilage des fenêtres Hyprland** : le shell ne compose pas les
   fenêtres ; le retuilage natif porte sur les cartes du Deck. Animer les
   fenêtres réelles relève d'Hyprland (animations compositor) ou d'un layer
   de rendu de fenêtres qui n'existe pas côté natif — **OPEN**.
2. **V-008 marques/pastilles** : glyphes, couleurs de jeton, alpha et marques
   armée/ouverte alignés sur `tokens.js`/`index.html`, testés ; l'écart Q9
   résiduel vient de la fixture (main installée réelle contre exemples de la
   maquette) — **QUALIFIED avec réserve de fixture**.
3. **V-009 shader GPU — tranché et livré (ADR-026, 2026-12-30)** :
   décision opérateur « hybride » — image CPU en cache **par défaut**
   (référence Q9 `matiere`/`ivoire`), voie shader GPU **optionnelle**
   (`GNOSIX_MATERIAL_GPU=1`, compute wgpu/WGSL `material_gpu.rs`, repli CPU,
   test d’équivalence ≤ 4/255) ; Q9 GPU `matiere`/`ivoire` passent et CPU
   défaut reste pass ; sans contrôle SUR-012, V-009 clos sur le défaut.
4. **`held.window`** : contrats déclarés sans chemin joué par la maquette —
   aucun branchement natif tant que la maquette ne les émet pas.
5. **Preuves Q9** : 16 paires Q9 passent (dont `reglages-mouvements`,
   `reglages-controles`, `applications`, `matiere`, `ivoire`) ; `bureau-nu`
   est archivé dans `docs/evidence/q9-v2/q9-pass/`. Les états `deck-*` ont
   leurs preuves sous `docs/evidence/q9-v2/deck-*`.

## Décision 2026-12-30 — geste fenêtre → carte (ADR-027)

L’opérateur tranche : bind souris Hyprland `SUPER+CTRL` + helper pour armer
le holdclick sur une fenêtre ouverte ; une fois la carte prise (anneau
complet, `desktop.window -> held.card`), SUPER et CTRL peuvent être relâchés
tant que le clic reste enfoncé — la carte reste grabée par le curseur.
Implémentation à venir (bind + helper + machine d’état + tests imbriqués).

## ADR-029 livré 2026-12-30 (étape 1)

Le Deck n’affiche plus de cartes d’applications ouvertes non épinglées
(`deck_cards` = main + Jokers + modules) ; les fenêtres ouvertes restent
visibles dans le gestionnaire d’espaces (aperçus WS-03/WS-04) et rejoignent
seulement leur carte épinglée. L’ordre de la cache est désormais global
(`$XDG_STATE_HOME/gnosix/stash-order`), partagé entre moniteurs et scènes.
Q9 `bureau-nu`/`applications` restent passants.

## ADR-028 livré 2026-12-30 (FrameClock par sortie)

`gnos-ux-surface::frame_clock` porte un `FrameClock` par sortie (Auto = mode
du moniteur 75/165 Hz, plafond `CapHz` configurable par sortie dans
`cadence.conf`, dirty-only, 0 tick au repos, `TimerClock` de repli). Le vendor
`gpui-pre` expose `wl_output.mode.refresh` et le nom du connecteur. La scène
n’a plus de boucle 4 ms ni de boucle 16 ms : `render()` chaîne
`window.on_next_frame` et le `FrameClock` rythme Dictée, vols, retuilage et
retile. Preuve : `docs/evidence/adr028-frameclock/`.

## ADR-029 étape 2 livrée 2026-12-30

La cache est un seul état global (`GlobalStash`: ouvert/fermé + ordre,
persisté dans `stash-state`, partagé et notifié entre toutes les scènes du
processus). Seul `special:stash` est la cache ; le gestionnaire d’espaces
liste tous les autres espaces (y compris les autres spéciaux) et toutes les
fenêtres ouvertes non ignorées, le Deck restant la main épinglée. Preuve
imbriquée `STASH_DRAWER_OK` et Q9 `bureau-nu`/`applications` pass dans
`docs/evidence/adr029-cache-globale/`.

## ADR-027 livré 2026-12-30 (geste fenêtre → carte)

Bind souris Hyprland `SUPER+CTRL + mouse:272` (bloc signé gnosix.conf +
Lua du harnais), helper evdev/IPC `gnosix-window-card-helper`, état partagé
`GlobalWindowCard` branché sur `WindowCardGesture`, anneau d’armement et carte
tenue peints au curseur, grab vers `special:stash`, dépôt Deck (cache) ou
bureau (restauration), clic droit cache, Échap annule. Preuve imbriquée
`WINDOW_CARD_OK` (modificateurs relâchés après grab sans annulation) et Q9
`bureau-nu`/`applications` pass dans `docs/evidence/adr027-window-card/`.
Limites : cibles AppStack/Bar/défausse et vol de saisie non routés ; bind Lua
hôte non édité (bloc gnosix.conf comme ADR-025).

## Négociation d’espace des extrusions + join Réglages — 2026-12-30

`shell_space::negotiate` (pur) fait glisser le menu contextuel de la Bar le
long de son rail pour éviter le Deck/la cache/AppStack/Réglages/WS/etc.
(`Preferred`/`Slide`/`MinimalOverlap`, reçu `GNOS_UX_SHELL_SPACE
surface=bar_menu`) ; la hauteur des fiches du Deck est négociée avec la place
entre le Deck et le bord/la Bar opposés (`fit_sheet_height`, reçu
`surface=deck_sheet strategy=fit`). Réglages gagne le pont de navigation de la
maquette (`.nv.joins` + `::before`) : la rangée courante dans la dernière
colonne ouvre sur la carte de page (`nav_join_for`, coins droits carrés,
pont 16 px). Q9 : `reglages-deck` amélioré `0.019745 → 0.016107`, `bar-menu`
0.014679, `deck-menu` 0.016835, `bureau-nu` 0.016744, `applications` 0.015041
tous pass ; tests `shell_space` 6 + join Réglages ; suite 1179 passés.
Preuve : `docs/evidence/ui-shell-space/`.

## Surfaces Q11 + finitions shell — 2026-12-30

Vue d’ensemble / sélecteur (`overview_surface.rs`), presse-papiers
(`clipboard_history.rs` + `wl-copy`/`wl-paste`), invite polkit
(`polkit_prompt.rs` + PAM réel `libpam`), capture/partage
(`capture_share.rs` + capture réelle portail xdg `ashpd::desktop::screenshot`)
et panneau natif cliquable/clavier `scene_runtime/q11.rs`. Menus contextuels
Bar négociés dans l’espace (`shell_space::negotiate`), fiches Deck ajustées,
pont nav Réglages (`nav_join_for`), dispersion pointeur des jetons.
Q9 pass : `bureau-nu` 0.016389, `applications` 0.014889, `bar-menu`
0.015941, `deck-menu` 0.015144, `reglages-deck` 0.016047 ; tests 1190
passés, 1 ignoré ; preuve `docs/evidence/q11-surfaces/`. Limites : agent D-Bus
polkit, veilleur presse-papiers, ScreenCast vidéo et rectangle de zone natif
restent à brancher.

## Mise à jour 2026-12-30 (après lots Q11, ADR-027/028/029, shell_space)

- **Q9** : 17/17 états pass (les 17 paires du harnais `q9_v2_capture.py`, y
  compris `reglages-mouvements`, `reglages-controles`, `applications`,
  `matiere`, `ivoire`, `deck-*`). Les écarts textuels/antialias et les
  fixtures d’applications restent documentés dans les README par état.
- **wp_presentation_feedback** : explicite dans le présentateur Wayland
  gpui-pre (`wp_presentation` + `presented` → `PresentationFeedback`), branché
  sur `FrameClock` ; preuve imbriquée `GNOS_UX_PRESENTATION_FEEDBACK
  source=wp_presentation`.
- **Généralisation shell_space** : obstacles étendus à Réglages rapides,
  session, OSD et centre de notifications ; menus Bar/tray et fiches Deck
  négocient contre tous les composants debout.
- **ScreenCast** : `CreateSession`/`SelectSources` atteignent le portail réel
  (runtime tokio) ; le flux PipeWire complet a été validé par une sonde
  enregistrée (`node=88`, 1920×1080, WebM VP8 841 Ko, `ffprobe` ok), après
  correction des arguments `gst-launch-1.0`.
- **ADR-027** : cibles AppStack/Bar/défausse, anneau de maintien 700 ms,
  vol `desktop.window->held.card`, rejeu imbriqué scripté **et** rejeu via le
  vrai helper evdev sur composieur imbriqué isolé avec bind hôte actif
  (preuves dans `docs/evidence/adr027-window-card/`).
- **Retuile Hyprland (ADR-030)** : délégué au compositeur par
  `gnosix-retile.lua` (`windowsMove`, durée `motion_retile_ms`, rechargement
  ciblé + vérification `hyprctl animations`) ; `held.window` reste non
  branché par décision (aucun chemin émis par la maquette).
- **Reste ouvert** : upgrade visuel fin au-delà de la parité Q9 mesurée et
  essai evdev sur périphérique physique avec seat isolé (non disponible).


## Mise à jour 2026-12-30 — parité ciblée AppStack/Deck/Réglages (ADR-031)

- **AppStack propositions (`applications-modes`, Q9 pass)** : panneau
  réduit à la feuille 316×416 (comme la maquette), grille/rail masqués,
  `Name` sans `@n`/`default`, largeur de champ 288 px.
- **Bar (`reglages-bar`, Q9 pass 4/4)** : lignes de modules de la maquette
  (place/zone/flèches + aide requise), 17 contrôles `SurfacePrefs.bar`
  persistés, actions `ModulePlace`/`ModuleZone`/`ModuleOrder`/`DeckModulePin`
  et `BarSide`. Limites : consommation complète de `BarPrefs` au rendu à
  brancher ; `Deck` arbitraire d’un module de Bar non porté ; `Clipboard`
  labo inerte.
- **Avancé (`reglages-advanced`, Q9 pass 4/4)** : curseurs et segments de la
  maquette, désactivation du ressort hors `Custom`, champs
  `extrude_style`/`extrude_content`/`matter_render` persistés ; largeurs de
  segments mesurées pour Space Grotesk Medium 12,5 px (repli des aides
  conforme). Limites : consommation des 3 nouveaux champs au rendu encore
  ouverte ; défauts `ShapePrefs` ADR-001 conservés (fixture synchronisée en
  Q9).
- **Survol Deck (`deck-hover`, Q9 pass)** : vague et languette vérifiées
  (`amount=1.000`, carte `scale=1.500`, tab 26 px) ; limite : cartes de
  fixture différentes, fiche native au survol (`sheet_dwell_ms`) hors
  maquette, neutralisée dans la paire.
- **Surfaces/plafond** : ADR-031 porte SUR-012 à **23 pages / 272 contrôles**
  (décision opérateur, correction de mesure 271 → 272). Preuves :
  `docs/evidence/q9-v2/{applications-modes,deck-hover,reglages-bar,reglages-advanced}/`.
