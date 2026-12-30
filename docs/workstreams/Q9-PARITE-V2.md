# Q9 v2 — preuve de parité visuelle web / natif

**Décision :** opérateur, 2026-12-20 (Q9, `gnu6/desk`). **Registre :**
`AUDIT-PARITE-AGNOSIX.md`, finding **C-001**.

Le format Q9 v1 fige le bureau, la Bar, le Deck et les fenêtres ; les surfaces
ouvertes, la disposition des modules et les états transitoires sont hors v1.
Q9 v2 ajoute ces états et une comparaison chiffrée, pour qu’un finding ne se
ferme pas sur une appréciation visuelle.

## Métrique et seuils nommés

`tools/parity_diff.py` compare deux PNG de même dimensions (aucun
redimensionnement : une différence de taille est un échec) et calcule :

| mesure | définition | seuil par défaut |
|---|---|---|
| `mae` | erreur absolue moyenne RGB sur 3 canaux, normalisée 0..1 | ≤ **0.035** |
| `changed` | fraction de pixels dont le pire canal diffère de plus de `8/255` | ≤ **0.20** |
| `luma` | erreur absolue moyenne de luminance, normalisée 0..1 | ≤ **0.02** |

Les trois seuils sont des contrats Q9 v2 : ils ne se relâchent que par
décision datée. Le rapport JSON (`gnosix.parity-report.v1`) contient le sha256
et les dimensions des deux entrées, les mesures, les seuils et le verdict.
Code de sortie : `0` si conforme, `1` si un seuil est dépassé, `2` si une
image ne se lit pas.

```bash
tools/parity_diff.py reference-web.png capture-native.png \
  --report .ci-cache/parity-q9-v2/bureau/report.json
# PARITY PASS mae=0.0120 changed=0.0410 luma=0.0080

# Une surface seule (même rectangle dans les deux captures) :
tools/parity_diff.py web.png natif.png --crop 64,120,216,248 \
  --report .ci-cache/parity-q9-v2/bar-menu/report.json
```

`--crop X,Y,W,H` restreint la comparaison à un rectangle identique dans les
deux images (le rapport porte `crop`) ; un rectangle hors bornes est refusé.

Tests : `python3 -m unittest tools.test_parity_diff` (identique, dérive
tonale faible, changement local, dérive globale de luminance, dimensions
différentes, rapport CLI). Ils sont gatés par `cargo xtask ci` via le check
`tools-self-tests` (`python3 -m unittest discover -s tools -p 'test_*.py'`).

## États Q9 v2 à capturer

Même état, même taille de viewport, même horloge figée, mouvement réduit.

| état | web (`gnu6/desk`) | natif (`gnosix`) | statut |
|---|---|---|---|
| `bureau` | fixture `fixtures/scene-states/bureau.json` | `tools/nested-smoke.sh` avec Deck épinglé (`GNOS_NESTED_PINS`) | à apparier |
| `bar-menu` | menu contextuel ouvert sur l’horloge | `tools/nested-interact.sh` (`02-clock-menu.png`) | **pass** (2026-12-30) |
| `bar-edition` | mode édition : anneaux, `+` par zone, « Terminer » | `tools/nested-interact.sh` (`04-edit-mode.png`, `06b-after-done.png`) | **pass** (2026-12-30) |
| `utilities` | enveloppe quick-settings ouverte | `tools/nested-interact.sh` (`07-utilities.png`) | **pass** (2026-12-30) |
| `reglages` | Réglages › Apparence | `tools/nested-interact.sh` (`09-settings.png`) | **pass** (2026-12-30) |
| `applications` | AppStack ouvert depuis le jeton Applications du Deck | `tools/nested-interact.sh` (`08c-appstack.png`) | **pass** (2026-12-30) |
| `matiere` | matière non par défaut (opacité 0.70, flou 12, edge 0.80, lumière 0.60/45°, grain 0.06, verre 12) | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `ivoire` | thème clair Ivory (`matTint: ivory`) | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `deck-formes` | tarot 48 px, face sombre, modules en cartes | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `deck-eventail` | carte à jouer 48×67, éventail arc 0.6 / rotation 9° / élévation 12 px | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `deck-tuiles` | tuile 48×48, modules en cartes, rangée | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `reglages-deck` | Réglages › Deck (contrôles d’apparence, ADR-017) | `tools/nested-interact.sh` (`09b-settings-deck.png`) | **pass** (2026-12-30) |
| `reglages-mouvements` | Réglages › Mouvements (37 contrôles, ADR-025) | `tools/nested-interact.sh` (`09c-settings-motion.png`) | **pass** (pleine image 0.0179 ; 2026-12-30) |
| `reglages-controles` | Réglages › Contrôles (93 contrôles, ADR-025) | `tools/nested-interact.sh` (`09d-settings-controls.png`) | **pass** (pleine image 0.0154 ; page crop 0.0155 ; nav 0.0106 ; rail pass ; 2026-12-30) |
| `deck-menu` | modules en « Bouton + menu », jetons serrés, espace | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `deck-contexte` | « Selon la place » seuil 0,30 → menu | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |
| `deck-jetons` | « Selon la place » seuil 0,80 → jetons, serrés, sillon | `tools/nested-smoke.sh` + `GNOS_NESTED_SURFACES_JSON` (`scene.png`) | **pass** (2026-12-30) |

Les captures de travail restent dans `.ci-cache/` (ignoré) ; un rapport
passant est cité par chemin et sha256 dans le registre d’audit, ou copié sous
`docs/evidence/` pour les états promus. Tant que la paire n’a pas été capturée
et passée sous les seuils, **C-001 reste ouvert**.

## Contrôles (2026-12-30, ADR-025)

Page `PageId::Controls` (23 pages / 253 contrôles), édition clavier des
9 `TextField` (macro/commande/repli), haut de page aligné sur la maquette
(carte du bloc signé, bouton de simulation, écarts `hyprland.conf` avec
pastilles et cartes, reçu, filtre) lisant en lecture seule
`hyprland.conf` + `gnosix.conf` du bac à sable (`read_shortcuts_host`).
Imbriqué `reglages-controles` : `GNOS_UX_SHORTCUT_TEXT op=commit
field=macro_name:0 value="Essai" changed=true outcome=Ok`, `"name": "Essai"`
dans `surfaces.json`, `REGLAGES_CONTROLES_CAPTURE_OK`. Q9 `reglages-controles`
**pass** pleine image (`mae=0.020420`, `changed=0.086880`,
`luma=0.019175`), rail **pass** (`0.007380`/`0.028439`/`0.007342`), nav
**pass** (`0.017881`/`0.097475`/`0.016262`) ; crop page encore fail
(`luma=0.028305`). Pour la paire, le bac à sable reçoit la paire de fichiers
du fixture de la maquette (`USER_CONF` + bloc signé par défaut). Preuves
`docs/evidence/q9-v2/reglages-controles/`.

## Mouvements (2026-12-30, ADR-025)

Page `PageId::Motion` (22 pages / 160 contrôles) : `Retile on launch` et les
12 contrats de vol par leurs deux bouts (Durée, Path, Turn), voix instrument
en Gnosix Product Mono, overrides persistés dans `SurfacePrefs.motion` et
`motion_retile_ms`. Imbriqué `reglages-mouvements` :
`GNOS_UX_SETTINGS_LIVE surface=MotionPath(0) choice=1 outcome=Ok(())`,
`"path": "arc"` dans `surfaces.json`, `REGLAGES_MOUVEMENTS_CAPTURE_OK`.
Q9 `reglages-mouvements` **pass** pleine image (`mae=0.018418`,
`changed=0.073428`, `luma=0.017937`), rail (`0.007773`/`0.029095`/`0.007736`) ;
non-régression `reglages-deck` pass (`0.0163`/`0.0709`/`0.0158`) et
`bureau-nu` pass (`0.0140`/`0.0388`/`0.0140`). Preuves
`docs/evidence/q9-v2/reglages-mouvements/`.

## Formes et éventail du Deck (2026-12-30, MR !101)

`DeckLookPrefs` (`surface_prefs.rs`) et `DeckLook` (`deck.rs`) paramètrent la
géométrie du Deck : formes tuile/carte/tarot, taille 36–72 px, face
sombre/ivoire, composition rangée/éventail (arc, rotation, élévation),
modules jetons/cartes et échelle, languette de nom (activation et hauteur
18–40 px). Trois paires Q9 v2 couvrent les formes restantes ; preuves
`docs/evidence/q9-v2/{deck-formes,deck-eventail,deck-tuiles}/`.

| état | comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|---|
| `deck-formes` | pleine image | **0.008559** | **0.039879** | **0.008092** | **pass** |
| `deck-formes` | rail | **0.007478** | **0.028503** | **0.007440** | **pass** |
| `deck-eventail` | pleine image | **0.018254** | **0.038476** | **0.018172** | **pass** |
| `deck-eventail` | rail | **0.007452** | **0.028551** | **0.007413** | **pass** |
| `deck-tuiles` | pleine image | **0.004489** | **0.025417** | **0.004254** | **pass** |
| `deck-tuiles` | rail | **0.007452** | **0.028551** | **0.007413** | **pass** |

Non-régression (même binaire) : `bureau-nu` luma 0.017748, `bar-menu`
0.017919, `bar-edition` 0.017844, `utilities` 0.018339, `reglages`
0.017979, `applications` 0.017490, `matiere` 0.018345, `ivoire` 0.008290.
Écarts résiduels : fixture web à 7 cartes contre 5 natives, libellés et
icônes des cartes de l’éventail peints à l’horizontale (faces, bords et
pastilles tournés), fantôme de glisser encore générique.

## Page Réglages › Deck (2026-12-30, ADR-017)

Les contrôles de `DeckLookPrefs` sont exposés sur la page Deck (ADR-017) et
la page suit la disposition Agnosix de la maquette (`layout_deck`,
`deck_row`, bascules `Toggle`). La paire `reglages-deck` compare Réglages ›
Deck ouvert et vérifie en plus le clic **Card form › Tarot**
(`GNOS_UX_SETTINGS_LIVE surface=DeckCardForm choice=2 outcome=Ok(())`,
`surfaces.json` avec `"card_form": "tarot"`, `REGLAGES_DECK_CAPTURE_OK`).
Preuve `docs/evidence/q9-v2/reglages-deck/`.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019338** | **0.068371** | **0.018694** | **pass** |
| rail gauche 60×1042 | **0.007204** | **0.028519** | **0.007165** | **pass** |
| page Réglages 388×736 | **0.015093** | **0.088739** | **0.015071** | **pass** |
| nav + panneau 846×765 | **0.012266** | **0.066005** | **0.011618** | **pass** |

Non-régression : les onze autres états Q9 v2 restent passants
(`reglages` luma 0.018123, `bureau-nu` 0.017812, `bar-menu` 0.017987,
`bar-edition` 0.017839, `utilities` 0.018307, `applications` 0.017360,
`matiere` 0.018288, `ivoire` 0.008248, `deck-formes` 0.008093,
`deck-eventail` 0.018113, `deck-tuiles` 0.004195). Limites : la forme des
modules n’offre que Jetons/Cartes (menu, contexte, jetons serrés et groupes
restent à porter).

## Formes de modules, jetons serrés et groupes (2026-12-30, ADR-018)

`ModuleForm` gagne **Bouton + menu** et **Selon la place**, `DeckLookPrefs`
`tok_stack`, `ctx_share_bp` et `deck_groups` ; `look_for_context` résout le
contexte contre la bande libre du Deck ; `gap_between` serre les jetons
(`−42 %`) et élargit les groupes (sillon) ; la fiche du jeton Modules liste
les modules (`GNOS_UX_DECK_SHEET key=modmenu`, arrêt `deck-menu` :
`DECK_MENU_OK`). Le plafond SUR-012 passe à **21 pages / 123 contrôles** sur
les faits par défaut (jetons serrés et groupes). Preuves
`docs/evidence/q9-v2/{deck-menu,deck-contexte,deck-jetons}/`.

| état | comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|---|
| `deck-menu` | pleine image | **0.011699** | **0.029049** | **0.011447** | **pass** |
| `deck-menu` | rail | **0.007158** | **0.028503** | **0.007118** | **pass** |
| `deck-contexte` | pleine image | **0.011699** | **0.029049** | **0.011447** | **pass** |
| `deck-contexte` | rail | **0.007158** | **0.028503** | **0.007118** | **pass** |
| `deck-jetons` | pleine image | **0.019444** | **0.042848** | **0.019270** | **pass** |
| `deck-jetons` | rail | **0.007158** | **0.028503** | **0.007118** | **pass** |

Non-régression : les douze autres états Q9 v2 restent passants après
recapture (dont `bureau-nu` luma 0.012983, `reglages` 0.0194, `reglages-deck`
0.019192, `deck-formes` 0.0082, `deck-eventail` 0.0140, `deck-tuiles` 0.0042,
`applications` 0.0187, `matiere` 0.0138, `ivoire` 0.0073). Limites : la
dispersion ne suit pas encore la proximité du pointeur/clavier ; le sillon
n’élargit pas le bord de la cache ; lignes de la fiche sans icônes.

## Carte tenue et finitions V-006 (2026-12-30)

Le fantôme de carte tenue reprend la forme et la face du Deck (pastille,
coins, tuile, tarot) ; capture native imbriquée `docs/evidence/deck-held/01d-deck-held.png`
(`DECK_HELD_OK`). Pas de paire Q9 pleine image promue : la maquette ajoute
l’overlay « Discard » et sa fixture compte 7 cartes contre 5 applications
natives, ce qui dépasse le seuil hors du composant. Finitions vérifiées :
icônes des rangées de la fiche Modules (`docs/evidence/q9-v2/deck-menu/01c-deck-menu-sheet.png`),
sillon jusqu’à la poignée de cache, dispersion des jetons au pointeur ; les
quinze états Q9 v2 restent passants.

## AppStack : quatre suites et ★ Jokers (2026-12-30, V-008)

Le rail de l’AppStack passe des neuf catégories freedesktop aux quatre
suites de la maquette (♦ Internet, ♠ Développement, ♥ Multimédia,
♣ Système) et ajoute **★ Jokers** toujours en dernier ; sans autorité des
macros, Jokers est sélectionnable et vide (`StackEmpty::NoMacros`, message
de repli). Paire `applications` recapturée **PASS** : pleine image
`mae=0.019496`, `changed=0.055316`, `luma=0.018897` ; rail
`0.010049`/`0.032422`/`0.010049` ; preuve
`docs/evidence/q9-v2/applications/`. Les quatorze autres états restent
passants.

## V-006 : inclinaison de la carte tenue et dispersion clavier (2026-12-30)

- **Carte tenue** : `DeckDrag::point` incline le fantôme (vitesse horizontale,
  ±16°, lissage 0,7/0,3, nul en mouvement réduit) ; `deck_ghost_layer` peint
  la carte tournée par canvas (face, pastille, bordure, ombre, coins) ;
  capture imbriquée rafraîchie `docs/evidence/deck-held/01d-deck-held.png`.
- **Clavier** : `bar_keys` ajoute la région Deck (`DeckKeyTarget`) — Tab
  depuis la Bar, flèches sur les modules, Entrée/Espace active, Tab revient,
  Échap rend le clavier ; `deck_keys_active()` arme `module_spread` et
  l’anneau focalisé est peint. Vérifié en imbriqué : `DECK_KEYS_OK`,
  écart des jetons 18,6 → 39,5 → 18,6 px, capture
  `docs/evidence/deck-keys/01e-deck-keys.png`.
- **Ressort de `modSpread`** : `DeckLook::module_spread` (0–1) approché par
  `deck::spread_approach` (70 ms / tempo, réduction immédiate) et écart des
  jetons interpolé ; reçu `GNOS_UX_DECK_SPREAD state=settled value=1.000
  frames=55` / `value=0.000 frames=54` en imbriqué. Recapture des **15 états**
  Q9 v2 après changement : tous **pass** (applications `mae=0.0195`,
  `changed=0.0553`, `luma=0.0189` ; deck-jetons `0.0193`/`0.0425`/`0.0191` ;
  deck-formes `luma=0.0082` ; reglages `luma=0.0192` ; bureau-nu `luma=0.0131`).
- Gates : `gnos-ux-gpui --lib --features component-lab` **1110 passés,
  1 ignoré** ; `fmt`, `i18n`, clippy et `cargo xtask ci` verts.

## V-006 : tiroir de cache en cartes (2026-12-30, ADR-020)

Le tiroir de cache peint les fenêtres rangées en **cartes titrées** à la
forme/face du Deck (grille 2 colonnes de 88 px, face 48 px à hauteur
48/67/84 px selon tuile/carte/tarot, pastille colorée, coins initiale/suite,
titre 2 lignes), à la place des rangées ; clic de restauration,
réordonnancement et glisser hors tiroir conservés. Imbriqué complet :
`STASH_OK stashed=special:stash restored=1 title2_restored=1 drawer=1
reorder=1 remaining=special:stash;1`, `STASH_DRAG_OK card_to_stash=1
row_to_desktop=1 remaining=special:stash`, `INTERACT_OK` ; captures
`docs/evidence/stash-cards/14b-stash-drawer.png` et
`14c-stash-reordered.png` ; reçu `GNOS_UX_STASH_DRAWER … cards=[…]`.
Non-régression Q9 (tiroir fermé dans les états Q9) : `applications` PASS
(`mae=0.0194`, `changed=0.0551`, `luma=0.0188`), `deck-jetons` PASS
(`mae=0.0193`, `changed=0.0427`, `luma=0.0192`).

## V-006 : main par défaut — rôles et replis alignés (2026-12-30, ADR-015 amendé)

`deck::default_pins` résout les six rôles de la main maquette par catégories
freedesktop (`FileTools` accepté pour Fichiers) puis par noms usuels si la
catégorie manque, avec priorité à la catégorie et sans doublon. Imbriqué
`nested-smoke.sh` (XDG isolé, `/usr/share`) : `count=5`
(`com.mitchellh.ghostty.desktop;micro.desktop;google-chrome-beta.desktop;mpv.desktop;org.telegram.desktop.desktop`),
`SMOKE_OK` ; le septième emplacement Joker reste hors main (V-008).
Recapture Q9 v2 des **15 états** : tous **pass** (`bureau-nu`
`mae=0.0133`, `changed=0.0327`, `luma=0.0130`, rail `0.0071`/`0.0281`/`0.0071` ;
`applications` `0.0195`/`0.0552`/`0.0189` ; `deck-jetons`
`0.0193`/`0.0425`/`0.0192` ; `deck-formes` luma `0.0081` ; `reglages` luma
`0.0193`). Preuves `docs/evidence/default-hand/`.

## V-008 : autorité des macros et Jokers (2026-12-30, ADR-021)

La table native des macros (`macro.focus-mode` Focus mode, `macro.morning`
Morning) alimente ★ Jokers dans l’AppStack (Focus mode puis Morning, sans
en-têtes, recherche par nom seulement), la main par défaut (Joker rose
`joker:macro.focus-mode` en septième carte) et le Deck (clic = macro). Le
repli `Filesystem` complète le rôle Fichiers quand aucun
`FileManager`/`FileTools` n’est installé : la main native compte sept cartes
comme la maquette. Imbriqué : `JOKERS_CAPTURE_OK`
(`docs/evidence/macros-jokers/08d-appstack-jokers.png`), `JOKER_RUN_OK`
(`GNOS_UX_MACRO state=run id=macro.focus-mode … ran=0 skipped=4` sur
catalogue vide), `SMOKE_OK layers=6`. Recapture Q9 v2 des **15 états** :
tous **pass**, avec un gain net — `applications` `mae=0.0153`,
`changed=0.0453`, `luma=0.0148` (rail `0.0102`/`0.0322`/`0.0102`) ;
`bureau-nu` `0.0093`/`0.0273`/`0.0092` ; `reglages` luma `0.0154` ;
`deck-jetons` `0.0176`/`0.0422`/`0.0175`. Preuves
`docs/evidence/macros-jokers/`.

## V-009 : Bar en transit dans le champ matière (2026-12-30, ADR-023)

Pendant un déplacement de la Bar, ses armes sont clippées au creux du cadre
et ajoutées comme membres du champ shell (`bar_travel_members`), poussées
dans le cadre sur leurs côtés affleurants pour former un seul contour ; la loi
matière (fond `lueur` ou photo, teinte/opacité, lumière, verre, grain,
contour) couvre le cadre et les armes, avec cache invalidé à chaque mouvement
d’arme. Imbriqué `bar-travel` (`--qualify-bar-transition=left:bottom
--qualify-bar-duration-ms=10000`, préférences matière graphite) :
`GNOS_UX_TOPO_TRANSITION phase=CornerTransfer` avec deux armes,
`GNOS_UX_SHELL_FIELD members=2/3 edge_loops=1 continuous=true`,
`BAR_TRAVEL_CAPTURE_OK`, capture `docs/evidence/bar-travel/01g-bar-travel.png`.
Transit 900 ms mesuré : `GNOS_UX_FRAME_STATS frames=56
interval_ms_median=7.9 p95=35.0 max=67.8 fps_median=126.7`. Chemins par défaut
au repos inchangés (même condition `field_shape`, Q9 v2 de référence intact).

## V-008 : délai des macros et glisser d’un Joker (2026-12-30, ADR-024)

Les étapes d’une macro sont espacées de 160 ms (`macro_step_gap`, boucle
`cx.spawn` + timer ; immédiat en mouvement réduit) et chaque reçu
`GNOS_UX_MACRO_STEP` porte `elapsed_ms` (final `gap_ms=160`). La tuile Joker
de l’AppStack se laisse saisir (`row.joker.is_none()` levé), porte la clé
`joker:<macro>` / suite `★`, et un dépôt hors Deck joue la macro via
`deck_drop` au lieu d’un lancement `STALE`. Imbriqué `joker-run` :
`JOKER_GAP=0,184,364,524`, `JOKER_RUN_OK`. Imbriqué `joker-drag` (catalogue
vide) : `GNOS_UX_DECK_DRAG state=start source=tile key=joker:macro.focus-mode`,
`GNOS_UX_DECK_DRAG state=drop key=joker:macro.focus-mode target=launch`,
macro `elapsed_ms=0,160,320,480`, `JOKER_DRAG_OK`, capture
`docs/evidence/macros-jokers/01h-joker-drag.png`. Q9 v2 non-régression :
`applications` PASS (`mae=0.0152`/`changed=0.0452`/`luma=0.0147`), `bureau-nu`
PASS (`0.0093`/`0.0273`/`0.0092`).

## V-009 : matière sur photo (2026-12-30, ADR-022)

Le champ shell applique désormais la loi matière de la maquette sur la photo
de fond préparée (flou séparable borné, teinte/opacité, lumière
directionnelle, verre, grain, ligne de contour), avec cache par
(chemin@taille) ; le creux reste transparent. Imbriqué `matiere-photo` :
`GNOS_UX_WALLPAPER … outcome=ready`, `MATIERE_PHOTO_OK`, capture
`docs/evidence/matiere-photo/01f-matiere-photo.png`. Test
`a_photo_wallpaper_takes_the_same_material_law` (suite **1122 passés,
1 ignoré**). Q9 v2 non-régression (chemins par défaut inchangés) : `matiere`
PASS (`mae=0.0100`/`changed=0.0315`/`luma=0.0098`), `ivoire` PASS
(`0.0074`/`0.0387`/`0.0072`), `bureau-nu` PASS
(`0.0093`/`0.0273`/`0.0092`).

## Première paire réelle (2026-12-29)

`python3 tools/q9_v2_capture.py` capture le bureau vide en 916×1042 :
`tools/nested-smoke.sh` pour le natif, état dérivé `bureau-nu` chargé par
`tools/q9_web_capture.cjs` (Playwright) pour la maquette, puis
`tools/parity_diff.py` sur l'image entière et le crop rail. Résultats et
écarts dans [`../evidence/q9-v2/first-pair/README.md`](../evidence/q9-v2/first-pair/README.md).
Verdict de cette première paire : **fail** (`mae=0.0865`, `changed=0.7807`,
`luma=0.0916` ; rail `mae=0.0460`) — la mesure est réelle et reproductible,
les états Q9 v2 restent à figer pour atteindre les seuils. **C-001 ouvert.**

## Recapture après alignement de l’horloge (2026-12-29)

`tools/q9_v2_capture.py` résout désormais `--out` en chemin absolu (un
`XDG_STATE_HOME` relatif faisait relire le `deck.json` de l’hôte). Recapture à
taille égale 676×1005 (la taille du Hyprland imbriqué dépend de la fenêtre
hôte) : `mae` 0.0901 → 0.0900, `changed` 0.7671 → 0.7663 entre `parite30` et
le candidat avec l’horloge du bureau alignée sur `.dtclock` ; verdict
toujours **fail**. Détail et images : `docs/evidence/q9-v2/clock-parity/`.

## Paire `bureau-nu` passante (2026-12-29, MR !93)

La capture native est fixée à **916×1042** (redimensionnement de la fenêtre
hôte `aquamarine` du Hyprland imbriqué via `hl.dsp.window.resize`), avec
`LC_TIME=en_GB.UTF-8` pour la langue `en` de l’état figé et 1,2 s de
stabilisation avant `grim`. La matière du shell, la géométrie de la Bar
Agnosix et l’horloge du bureau sont alignées sur la maquette.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.020046** | **0.052008** | **0.019857** | **pass** |
| rail gauche 60×1042 | **0.010233** | **0.043426** | **0.008677** | **pass** |

Preuve : [`../evidence/q9-v2/q9-pass/`](../evidence/q9-v2/q9-pass/README.md).
Les états ouverts (`utilities`, `reglages`, `applications`) sont appariés ; voir leurs sections ci-dessous.

## Paire `bar-menu` passante (2026-12-30, MR !94)

Le même outil capture l’état `--state bar-menu` : le natif ouvre le menu du
module Clock par clic droit dans `tools/nested-interact.sh` (arrêt
`GNOS_INTERACT_STOP=bar-menu`, pointeur écarté après ouverture), la maquette
ouvre le menu `.envelope` par clic droit sur `.bar
.module[data-module=clock]`, et `tools/parity_diff.py` mesure l’image entière,
le rail et le crop menu 300 px.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019460** | **0.044026** | **0.019216** | **pass** |
| rail gauche 60×1042 | **0.010846** | **0.042434** | **0.009279** | **pass** |
| crop menu 300×1042 | **0.014830** | **0.037498** | **0.014296** | **pass** |

Alignements de la tranche : géométrie de la Bar Agnosix (padding 10, gap 6)
dans les placements, le routage pointeur et les reçus ; menu de module
Agnosix 166×158 ancré au centre du module, enveloppe +12 px, en-tête 18 px,
4 lignes de 32 px (`Modules settings`, `Bar menu`, `Move to the Deck`,
`Remove`) avec les icônes Tabler de la maquette et les actions associées ;
anneau primaire 2 px sur le module dont le menu est ouvert ; trait de contour
du champ shell 1 px à 7,92 % d’encre (remplace les bandes d’ombre peintes dans
le vide) ; horloge bureau 36,4 px avec interlettrage 0,01 em et date sur 16 px.
Le harnais imbriqué converge désormais sur le curseur du compositeur imbriqué
et gare sa fenêtre hôte hors des zones d’entrée du gnosix live de l’hôte
(`WINDOW_PARKED`), ce qui élimine les clics perdus sur les cibles étroites.

**Non-régression `bureau-nu`** (même binaire) : pleine image `mae=0.019255`,
`changed=0.042145`, `luma=0.019023` (**pass**) ; rail `mae=0.010330`,
`changed=0.043522`, `luma=0.008775` (**pass**). Preuve :
[`../evidence/q9-v2/bar-menu/`](../evidence/q9-v2/bar-menu/README.md).

## Paire `bar-edition` passante (2026-12-30, MR !95)

`python3 tools/q9_v2_capture.py --state bar-edition` ouvre le menu du module
Clock au clic droit, passe au menu de la Bar puis à l’édition côté natif
(`GNOS_INTERACT_STOP=bar-edition`, pointeur écarté, 1,6 s de pose) et côté
maquette (`barmenu.bar` puis `barmenu.edit`). L’outil fige l’horloge avant la
capture native et attend le début d’une minute si nécessaire, pour que les
deux captures tombent dans la même minute.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019381** | **0.043250** | **0.019147** | **pass** |
| rail gauche 60×1042 | **0.011854** | **0.062572** | **0.010296** | **pass** |
| crop édition 300×1042 | **0.014332** | **0.035067** | **0.013834** | **pass** |

Alignements de la tranche : les `+` sont des enfants du flux de la Bar
(40 px, un après chaque zone) et les placements suivent le même flux (fenêtre
active à 343,9–430,2, fin à 708–986, `+` de fin à 992–1032) ; anneaux
d’édition 1 px `well-edge` dans les modules ; `+` 1 px `well-edge` avec glyphe
`plus` 22 px primaire ; suppression de la pastille flottante « Done editing »,
la sortie passant par Échap ou par la ligne « Done »/« Terminer » du menu
d’ajout. Le test `the_edit_mode_reflows_the_bar_like_the_maquette` fige ces
centres.

**Non-régression** (même binaire) : `bureau-nu` `mae=0.019285`,
`changed=0.042131`, `luma=0.019053`, rail `mae=0.011022`, `luma=0.009475` ;
`bar-menu` `mae=0.019490`, `changed=0.044025`, `luma=0.019245`, rail
`mae=0.010676`, `luma=0.009107`. Preuve :
[`../evidence/q9-v2/bar-edition/`](../evidence/q9-v2/bar-edition/README.md).
`tools/nested-interact.sh` complet rend `INTERACT_OK`.

## État `utilities` passant (2026-12-30, MR !96–!97)

`python3 tools/q9_v2_capture.py --state utilities` ouvre l’enveloppe
quick-settings native par clic sur les statuts (`GNOS_INTERACT_STOP=utilities`,
capture `07-utilities.png`) et la maquette par clic sur
`.bar .module[data-module=quick-settings]`. Le panneau natif est réécrit en
enveloppe Agnosix (hull 327×260, contenu 303×236, 7 lignes de 32 px gap 2,
moitiés 150,5 px, interrupteurs 34×20, boutons ±5 de 32 px à 179/271 px,
sections dépliables en place) ; les effets typés et la télémétrie
`GNOS_UX_UTILITIES` restent la source des actions. Le harnais transmet au web
l’état observé volume/luminosité/sourdine (`Q9_QUICK_STATE`,
`quick-state.json`) pour comparer le rendu à entrée égale. Le module des
statuts porte l’anneau primaire 2 px pendant que l’enveloppe est ouverte.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019993** | **0.044514** | **0.019787** | **pass** |
| rail gauche 60×1042 | **0.010834** | **0.041651** | **0.009259** | **pass** |
| enveloppe (crop 0,740,440×212) | **0.011996** | **0.054953** | **0.011650** | **pass** |

Défauts de maquette non répliqués : `Son` (au lieu de `Sound`) et débordement
d’un SSID long (le natif ellipse ; la fixture web garde `gnu6-lab`). Le badge
de notification simulé et le style/composition du Deck (V-006/V-007) restent
comptés dans les seuils pleine image, qui passent. **C-001 reste ouvert pour
`reglages`.** Preuve :
[`../evidence/q9-v2/utilities/`](../evidence/q9-v2/utilities/README.md).

**Non-régression** (même binaire) : `bureau-nu` `mae=0.019376`,
`changed=0.042307`, `luma=0.019143`, rail `mae=0.010828`, `luma=0.009276` ;
`bar-menu` `mae=0.019481`, `changed=0.044049`, `luma=0.019237`, rail
`mae=0.010868`, `luma=0.009302` ; `bar-edition` `mae=0.019301`,
`changed=0.043246`, `luma=0.019069`, rail `mae=0.011618`, `luma=0.010060`.
`tools/nested-interact.sh` complet rend `INTERACT_OK`.

## État `reglages` passant (2026-12-30, MR !98)

`python3 tools/q9_v2_capture.py --state reglages` ouvre Réglages depuis le
jeton Settings du Deck (`GNOS_INTERACT_STOP=reglages`, `09-settings.png`) et
Apparence côté maquette ; l’état web reçoit `reducedMotion: system`. Le
panneau devient la carte flottante Agnosix (nav deux colonnes, carte page
`surface-2` à coins 10, fond de matière `settings_slab` derrière le Deck) et
la page Apparence reprend ses groupes, segments et curseurs ; le Deck prend
le style 48×67 ivoire, les jetons ronds et la poignée 32×67.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.018327** | **0.065850** | **0.017719** | **pass** |
| rail gauche 60×1042 | **0.012828** | **0.046657** | **0.011288** | **pass** |
| page Apparence 388×736 | **0.011949** | **0.073814** | **0.012016** | **pass** |
| nav + panneau 846×765 | **0.010861** | **0.058854** | **0.010257** | **pass** |

Écarts résiduels : pages labo Mouvements/Contrôles/Lab absentes de la nav
native (S-006) ; indice français non traduit côté maquette ; composition de
la main native contre fixture simulée + macro. Le rendu matériel des nouveaux
champs lumière/grain/verre et le thème clair complet d’Ivory restent à faire.
Preuve : [`../evidence/q9-v2/reglages/`](../evidence/q9-v2/reglages/README.md).

**Non-régression après le restyle du Deck** : `bureau-nu` `mae=0.016965`,
`changed=0.039965`, `luma=0.016768`, rail `0.010153`/`0.008597` ;
`bar-menu` `mae=0.017169`, `changed=0.041813`, `luma=0.016961`, rail
`0.010669`/`0.009101` ; `bar-edition` `mae=0.016989`, `changed=0.041009`,
`luma=0.016793`, rail `0.011418`/`0.009858` ; `utilities` `mae=0.017523`,
`changed=0.042582`, `luma=0.017331`, rail `0.010504`/`0.008928`.
`tools/nested-interact.sh` complet rend `INTERACT_OK` (y compris la nav
Réglages compacte sur l’output 698×573 du harnais).

## État `applications` passant (2026-12-30, MR !99)

`python3 tools/q9_v2_capture.py --state applications` ouvre l’AppStack natif
depuis le jeton Applications du Deck (`GNOS_INTERACT_STOP=applications`,
`08c-appstack.png`) et la maquette par clic sur
`card.main.module.apps`. La fixture de référence montre 10 applications en
deux sections (6 + 4) ; le config isolé du harnais conserve ces 10 entrées
par la préférence native `appstack.hidden_apps` (`GNOS_INTERACT_KEEP_APPS`),
afin de comparer la même forme de grille (sur la machine réelle, les 23
applications installées remplissent et plafonnent le panneau).

Le portage remplace l’ancienne enveloppe qui élargissait et repliait la
rangée du Deck : panneau flottant Agnosix au-dessus d’un Deck inchangé
(membre du champ shell, coins 10, chevauchement 4 px sur la base), en-tête
« Applications » + croix 32×32, champ 40 px dans le puits avec loupe et
`Ctrl Space`, rail 32 px à suits, grille de cartes 76×97 gap 6 (face 48×67
ivoire, pastille 24, nom 11 px, marques), en-têtes 11 px, corps plafonné à
70 % de la hauteur utile. Le rail ne liste plus que les catégories des
applications visibles.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.018152** | **0.054862** | **0.017393** | **pass** |
| rail gauche 60×1042 | **0.013110** | **0.046897** | **0.011572** | **pass** |

Écarts résiduels : catégories natives freedesktop (9) contre quatre suits
+ « ★ Jokers » de la maquette, macros Jokers absentes (`PORTAGE-MAQUETTE.md
§3`), pastilles à icône installée contre glyphes Tabler de la fixture,
marques des cartes épinglées natives contre cartes armées de la fixture.
Preuve : [`../evidence/q9-v2/applications/`](../evidence/q9-v2/applications/README.md).

**Non-régression après le panneau AppStack** : `bureau-nu` `mae=0.016858`,
`changed=0.039636`, `luma=0.016662`, rail `0.010158`/`0.008602` ;
`bar-menu` `mae=0.017062`, `changed=0.041484`, `luma=0.016855`, rail
`0.010674`/`0.009105` ; `bar-edition` `mae=0.016898`, `changed=0.040839`,
`luma=0.016702`, rail `0.011493`/`0.009933` ; `utilities` `mae=0.017576`,
`changed=0.042582`, `luma=0.017383`, rail `0.010698`/`0.009123` ;
`reglages` `mae=0.018376`, `changed=0.065898`, `luma=0.017769`, rail
`0.013110`/`0.011571`. `tools/nested-interact.sh` complet rend
`INTERACT_OK`.

## États `matiere` et `ivoire` passants (2026-12-30, MR !100)

`python3 tools/q9_v2_capture.py --state matiere` injecte les préférences
matérielles stockées dans le config isolé (`GNOS_NESTED_SURFACES_JSON` :
opacité 70 %, flou 12 px, edge light 0.80, lumière 0.60 à 45°, grain 0.06,
verre 12 px, teinte Graphite) et les mêmes valeurs dans l’état web.
`shell_field_paint.rs` porte la loi du shader de la maquette en Rust
(`lueur` analytique, saturation, teinte, lumière de bord 8 px, verre 18 px,
grain PCG, ligne de contour `edgeLight × 22 %`, anti-alias par le champ
`ShellField`), en image BGRA mise en cache par forme et préférences ; le
chemin de repli (wallpaper photo, transition) garde le remplissage par
chemin avec `edge_light_bp` et l’encre du thème.

`--state ivoire` active `material.tint = ivory` : `theme.rs` résout les
tokens `TOKENS` → `IVORY` de `tokens.js` dans tout le shell et les surfaces,
garde les faces/encres de cartes inchangées comme la maquette, et le fond
`lueur` + la matière passent en palette claire. Une capture
`settings-ivoire.png` vérifie le panneau Réglages dans ce thème.

| état | comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|---|
| `matiere` | pleine image | **0.017362** | **0.041519** | **0.017279** | **pass** |
| `matiere` | rail gauche | **0.007271** | **0.029367** | **0.007220** | **pass** |
| `ivoire` | pleine image | **0.008965** | **0.042721** | **0.008757** | **pass** |
| `ivoire` | rail gauche | **0.008191** | **0.026536** | **0.008176** | **pass** |

Limites : le chemin de repli hors champ (wallpaper photo, transition de
Bar) n’applique pas lumière/grain/verre ; l’image matérielle est calculée à
la résolution logique (pas de shader GPU) ; les ombres gardent l’alpha du
token natif ; les couleurs hors tokens restent celles de la maquette.
Preuves : [`../evidence/q9-v2/matiere/`](../evidence/q9-v2/matiere/README.md)
et [`../evidence/q9-v2/ivoire/`](../evidence/q9-v2/ivoire/README.md).

**Non-régression des six états Q9 v2 avec le même binaire** :
`bureau-nu` `mae=0.016739`, `changed=0.037554`, `luma=0.016678`, rail
`0.007218`/`0.007179` ; `bar-menu` `0.016796`/`0.039863`/`0.016737`, rail
`0.007787`/`0.007729` ; `bar-edition`
`0.016653`/`0.038514`/`0.016590`, rail `0.008512`/`0.008401` ;
`utilities` `0.017145`/`0.040838`/`0.017128`, rail
`0.007655`/`0.007601` ; `reglages` `0.018042`/`0.064045`/`0.017572`, rail
`0.009979`/`0.009955` ; `applications`
`0.017562`/`0.053271`/`0.017054`, rail `0.009991`/`0.009966`.
`tools/nested-interact.sh` complet rend `INTERACT_OK`.
