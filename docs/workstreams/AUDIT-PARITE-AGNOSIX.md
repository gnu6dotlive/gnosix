# Audit de parité Agnosix — visuel, réglages croisés, cohérence, micro-interactions

**Date :** 2026-12-29. **Statut :** audit initial, findings ouverts.
**Références :** `gnu6/desk` `docs/MAQUETTE.md` (design Agnosix), `gnosix.ds`
`core/ENVELOPE.md` (SUR-002 à SUR-010), `core/VISUAL.md`, `core/ACCESSIBILITY.md`,
`core/TOKENS.json` ; `gnosix` `docs/workstreams/PORTAGE-MAQUETTE.md`.
**But :** la parité Agnosix ne se réduit pas à une capture. Un écart est retenu
quand il touche le visuel, les comportements, le code ou les invariants ; chaque
finding nomme sa preuve et le gate qui manque aujourd'hui.

## 1. Méthode

1. **Capture appariée** : même état de bureau, web (`/agnosix/`) et natif
   (`gnos-ux-scene --product-scene --review-native-rail` dans Hyprland
   imbriqué, D-Bus privé, `XDG_*` isolés). Les captures de travail du
   2026-12-29 sont dans `.ci-cache/visual-audit/` et
   `.ci-cache/native-interact-20261229-135708-1636086/`.
2. **Balayage des réglages** : chaque concept a un seul propriétaire (profil,
   `SurfacePrefs`, fichier dédié) ; une même valeur doit produire le même
   effet partout, y compris verrouillée.
3. **Micro-interaction** : pour chaque état (repos, survol, appui, focus,
   ouvert, fermé, réduit), on vérifie la règle de mouvement, la source de
   l'état (`SceneEngine`/graine canonique), la continuité et le coût au repos.
4. **Code et invariants** : `cargo xtask native` (58 checks), `cargo xtask ci`
   (43 checks), `i18n.py --check`, et les invariants d'enveloppe SUR-002 à
   SUR-010. Un gate vert ne prouve que le contrat qu'il exerce.

## 2. Findings — visuel et tokens

| id | finding | gravité | preuve |
|---|---|---|---|
| **V-001** | **Palette native hors maquette.** `ProductPalette` (canvas `#0d1218`, accent cyan `#8bdde7`) et `reference_bar` (surface `#131317`, primaire lavande `#c2c1ff`) utilisent encore deux anciennes palettes. La maquette Agnosix pose `bg #111418`, `surface #191d22`, `surface-2 #252b31`, `well #0d1013`, `ink #f7f3ed`, `ink-2 #a1a6ad`, `primary #ff6a00`, `primary-hi #ff8e40`, `alert #f26367`, `warn #f5a524`, `edge #454c54`. | P0 | `product_design.rs`, `reference_bar.rs` ; `desk/src/render/tokens.js` ; captures web/native  **Traité 2026-12-29 (MR !48)** : palette Agnosix sombre + ivoire dans `ProductPalette` et `reference_bar`, anciens bleus remplacés, palette `bar_placement_lab` alignée. |
| **V-002** | **Deux autorités de courbure.** `ProductRadius::CONTROL/PANEL` valent 10/14 px, tandis que `panel_rail::radius()` lit `SurfacePrefs.shape.round_px` (défaut 10, réglable 6..12) pour menus, tuiles, espaces, défilement. Régler « Arrondi » ne change donc qu'une partie des surfaces : violation de SUR-003 (une seule autorité de courbure). | P0 | `product_design.rs:129`, `panel_rail.rs:22-32`, `surface_prefs.rs:775-795`  **Traité 2026-12-29 (MR !49)** : `ProductRadius::control()` suit `panel_rail::radius()` (Arrondi), `ProductRadius::panel()=20`, test d’autorité unique. |
| **V-003** | **Fond de bureau par défaut absent.** La maquette produit affiche un fond chaud (`wp-1..wp-6`, `#8a6a3e`/`#5b4426`/`#b08a55`/`#3d2e1c`/`#2a2016`/`#1b150e`) avec trame de points (`wp-dot`). Le calque bureau natif n'a aucun rendu de repli quand `wallpaper = None` ; en imbriqué sans photo il rend noir uni. | P0 | `desktop_layer.rs:541-557`, `tokens.js`, capture `product-holder.png` vs capture native  **Traité 2026-12-29 (MR !49)** : repli procédural `wp-1..wp-6` + trame `wp-dot` dans `desktop_layer.rs` quand aucune photo utilisateur. |
| **V-004** | **Langage visuel du menu contextuel et du mode édition.** Le menu est un panneau flottant opaque, sans extrusion de l'enveloppe de la Bar, sans état survol/appui des lignes. Le mode édition n'affiche ni anneau sur les modules ni bouton « Terminer » visible (seulement dans le menu). La maquette : menu = enveloppe de la Bar, anneau sur les modules, `+` par zone, « Terminer ». | P1 | `bar_menu.rs`, `bar_edit.rs` ; captures `02-clock-menu.png`, `04-edit-mode.png`, `05-edit-add-menu.png` ; `desk/README.md` § Bar  **Traité 2026-12-29 (MR !50, !55)** : survol/clavier des lignes, anneaux sur les modules, `+` par zone, bouton « Terminer » visible hors menu (pilule cliquable, rôle Button), extrusion du menu depuis le point de la Bar sur le ressort matière ; capture `.ci-cache/nested/interact-20261229-155839-2179382/04-edit-mode.png`. Reste : état appui transitoire (l’action part au press). |
| **V-005** | **Typographie non alignée.** Le natif utilise `Gnosix Reference Sans 01F` et `ProductTextStyle` 11/14/14/20 px. La maquette : Space Grotesk + IBM Plex Mono, `t-xs 11`, `t-s 12.5`, `t-m 14`, `t-l 16`. Aucun token mono natif. | P1 | `reference_active_window.rs:27`, `product_design.rs:154-169`, `tokens.js`  **Traité 2026-12-29 (MR !52)** : Space Grotesk embarqué en quatre instances statiques renommées `Gnosix Product Sans` (OFL, `derivation.json`), échelle 11/12,5/14/16 et police produit appliquée à `text()`, `line()`/`wrapped()` et aux cartes du Deck. |
| **V-006** | **Composition du Deck par défaut.** La maquette produit montre les cartes d'applications (face ivoire, icône colorée, nom) et la poignée de cache, plus le groupe de commandes rond. Le natif par défaut (profil sans pins) ne montre que trois contrôles modules et aucune poignée ; les formes de cartes, piles et cache restent absentes (`PORTAGE-MAQUETTE.md §3`). | P1 | capture web `product-holder.png`, capture native `01-startup.png` ; `deck/modules.rs`  **Traité partiellement 2026-12-29 (MR !51)** : faces ivoire, nom tronqué, bord chaud et pastilles rondes des modules ; restent la poignée de cache et la composition par défaut sans pins. |
| **V-007** | **Icônes et états visuels de la Bar.** Les modules natifs sont des icônes/captions dans un rail opaque de 60 px ; la maquette a un rail plus fin, des états actifs/occupés et des faces de module dédiées, avec l'enveloppe qui porte la Bar. | P1 | `reference_bar.rs`, `bar_popout_view.rs`, captures comparées |

## 3. Findings — réglages croisés et cohérence

| id | finding | gravité | preuve |
|---|---|---|---|
| **S-001** | **Le verrou de disposition ne verrouille pas tout.** `bar_layout_locked` bloque le glisser, Maj+flèches et les entrées d'édition du menu contextuel, mais `Reglages > Bar > Modules` appelle toujours `bar_edit` (`ModuleGroup`, `ModuleOrder`) sans consulter ce verrou : le même état autorise ou refuse le déplacement selon le chemin. | P0 | `scene_runtime/bar_menu.rs`, `bar_keys.rs`, `bar_drag.rs` vs `settings_pages.rs:591-705`, `scene_runtime/settings_host.rs:151-207`  **Traité 2026-12-29 (MR !49)** : `bar_layout_locked` ferme aussi Réglages › Bar › Modules (`bar_writable=false`, reçu `GNOS_UX_SETTINGS_BAR_LOCKED`), testé. |
| **S-002** | **Concepts répartis entre plusieurs magasins.** La disposition des modules vit dans le profil (`BarPreferenceOverrides.modules`), l'ordre de cession dans `SurfacePrefs.bar_fit`, le verrou dans `SurfacePrefs.bar_layout_locked`, la courbure dans `SurfacePrefs.shape` mais aussi dans `ProductRadius` fixe. Les surfaces combinées (Bar, Deck, Réglages) lisent plusieurs sources sans table de propriété unique. | P0 | `in-gnu-os-settings-read-model`, `surface_prefs.rs`, `product_design.rs` **Matrice livrée 2026-12-29 (MR !58)** : `REGLAGES-PROPRIETE.md` nomme pour chaque concept le magasin propriétaire, l’écriture, les lecteurs et la page ; les magasins distincts (profil pour la disposition de la Bar, `SurfacePrefs` pour les surfaces, `deck.json` pour les épingles, `LockConfig` pour le verrou) sont assumés et documentés. |
| **S-003** | **Deux produits dans un binaire — build d'essai explicite depuis 2026-12-29.** `component-lab` conditionne les pages/surfaces de réglages, `--review-native-rail` est refusé sans cette feature, et `xtask` construit `gnos-ux-scene` de production sans `component-lab`. Un target explicite `build-gnos-ux-scene-trial` (`component-lab,r12,r13,indicator`) est désormais qualifié par `cargo xtask native` ; reste ouverte la décision de sortir la native rail de `component-lab` pour que le build de production et l'essai soient le même produit. | P1 | `xtask/src/checks.rs` (BUILD_TARGETS), `scene_runtime.rs`, `gnos-ux-gpui/Cargo.toml`  **Traité 2026-12-29 (MR !54)** : target explicite `build-gnos-ux-scene-trial` dans `xtask`, testé ; reste la décision de sortir la native rail de `component-lab`. |
| **S-004** | **Réglages sans test d'effet croisé.** Les tests de pages vérifient des listes de lignes et des actions ; aucun test ne vérifie qu'une valeur réglée dans une page se retrouve identique dans le rendu, une seconde page, le redémarrage et le retour au défaut. | P1 | `settings_pages.rs` tests, absence de matrice réglage → rendu **Chaîne prouvée pour Arrondi 2026-12-29 (MR !58)** : test page Avancé → `ProductRadius::control_for` → save/parse → page → défaut, plus aller-retour `SurfacePrefs` et rejet de valeur hors bornes ; les autres réglages restent à couvrir. **Étendue 2026-12-29 (MR !60)** : chaîne page → rendu → rechargement → défaut testée aussi pour Cadre (`border_thickness_for`, `border_rounding_for`, `hole_corner_for`), marge/retrait du Deck (`deck::gap_for`/`pad_for`), congé/champ de coque et ressort de matière (`spring_config`). |
| **S-005** | **Dépendances de contrôles non systématisées.** Certains réglages désactivent/grissent leurs dépendants (ex. force du voile sans voile, distance bulle hors mode compagnon), d'autres non (arrondi vs rayons fixes). Aucun inventaire `setting -> dépendances -> surfaces affectées -> invariant` n'existe. | P1 | `surface_prefs.rs`, `settings_pages.rs`, `desk/src/render/settings.js` **Inventaire livré 2026-12-29 (MR !58)** : `REGLAGES-PROPRIETE.md` liste les dépendances ; ressort custom/nommé et liste de miniatures testés ; la distance de la bulle de dictée reste toujours affichée (ouvert). **Distance de dictée traitée 2026-12-29 (MR !59)** : contrôle seulement pour la bulle compagnon (forme 0), ligne `Value` en lecture seule pour les formes 1 et 2, testé sur les trois formes. |
| **S-006** | **Réglages de la maquette non encore portés.** Les pages Fenêtres, Mouvements, Contrôles et plusieurs contrôles de la maquette n'existent pas encore côté natif ; la parité des réglages n'est donc pas atteinte même quand les valeurs sont stockées. | P1 | `PORTAGE-MAQUETTE.md §8` |

## 4. Findings — micro-interactions, animation et mouvement

| id | finding | gravité | preuve |
|---|---|---|---|
| **M-001** | **Le menu contextuel n'a aucune micro-interaction.** Ouverture/fermeture instantanées, lignes sans survol ni appui, pas d'extrusion depuis la Bar. Dans le test imbriqué, le tableau de bord s'ouvre encore au survol **derrière** le menu ouvert (`GNOS_UX_DASHBOARD state=opening` pendant le menu). | P0 | `bar_menu.rs`, log `.ci-cache/native-interact-20261229-135708-1636086/logs/scene.out`  **Traité 2026-12-29 (MR !50, !55)** : menu modal (ferme les panneaux au survol), lignes survol/clavier, ouverture au clavier, extrusion sur ressort matière avec mouvement réduit ; télémétrie et captures imbriquées. |
| **M-002** | **Mode édition sans retours d'état.** Les `+` sont peints sans état survol/appui ; les modules n'ont pas d'anneau d'édition ; le survol des modules continue d'ouvrir les panneaux pendant l'édition. | P1 | `bar_edit.rs`, capture `04-edit-mode.png`  **Traité 2026-12-29 (MR !50, !55)** : anneaux d’édition, `+` avec état survol, panneaux de survol suspendus en édition ; « Terminer » visible clique et quitte le mode. |
| **M-003** | **Clavier incomplet sur les nouveaux overlays.** Pas de `Maj+F10`/touche Menu pour ouvrir le menu, pas de navigation flèches/Entrée dans ses lignes ; le `+` n'est pas atteignable au clavier. La maquette et `ACCESSIBILITY.md` exigent rôle, nom, état et focus. | P0 | `bar_keys.rs`, `bar_menu.rs` (pas de `bar_menu_key`), `desk/src/render/main.js:1140-1150`  **Traité partiellement 2026-12-29 (MR !50)** : `Maj+F10`/ContextMenu, flèches, Entrée/Espace, Échap sur le menu ; les `+` et « Terminer » restent pointeur (Échap sort de l’édition). **Fermé 2026-12-29 (MR !57)** : le mode édition est au clavier — Tab/Maj+Tab (et flèches) parcourent les trois `+` puis « Terminer », Entrée/Espace ouvre le menu d’ajout ou termine, Échap ferme ; anneau de focus peint, rôle Button et libellés accessibles ; reçus `focus=slot0..done` vérifiés par `tools/nested-interact.sh` (`yd key`). |
| **M-004** | **Mouvement non rattaché aux contrats.** Les ouvertures de panneaux utilisent `spring_step` mais le menu et l'édition n'ont aucune transition déclarée ; aucune preuve de continuité (SUR-004/SUR-007), aucune vérification de mouvement réduit, d'interruptibilité ni de « zéro redraw au repos » sur ces nouveaux chemins. | P1 | `product_shared_envelope.rs`, `bar_menu.rs`, `bar_edit.rs` ; `gnosix.ds/core/VISUAL.md`  **Traité pour le menu 2026-12-29 (MR !55)** : `MenuReveal` sur ressort matière (ADR-001), mouvement réduit → endpoint, interruption continue, zéro redraw une fois posé, tests SUR-004/SUR-007/SUR-009 ; l’édition n’a pas encore de transition déclarée. **Complété 2026-12-29 (MR !59)** : le mode édition a sa propre `bar_edit_reveal` (même `MenuReveal` sur le ressort matière, opacité de la couche, mouvement réduit → endpoint, remise à zéro à la sortie) ; zéro redraw une fois posé. |
| **M-005** | **Focus et pressions non unifiés.** Les lignes de menu et les `+` n'utilisent pas les primitives `ProductPalette`/`ProductControlState` ni les états `control_accessibility` ; deux langages d'interaction cohabitent (ancien rail Material et primitives produit). | P1 | `bar_menu.rs:260-300`, `product_design.rs:300-470` **Traité 2026-12-29 (MR !61)** : lignes du menu, `+` et « Terminer » peints avec `ProductPalette`, `ProductTextStyle`, `ProductRadius::control()` et `ProductControlState` ; la sémantique passe par `control_accessibility` (Selected pour la sélection clavier/survol du menu, Default sinon, focus inerte car la navigation clavier reste celle du menu et du mode édition). Captures imbriquées : `02-clock-menu.png`, `04-edit-mode.png`. |

## 5. Findings — code, gates et invariants Agnosix

| id | finding | gravité | preuve |
|---|---|---|---|
| **C-001** | **Aucune preuve de parité visuelle automatisée.** Pas de fixture Q9 v2 pour les surfaces ouvertes, pas de diff perceptuel ni de seuil nommé ; les captures sont manuelles et vivent dans `.ci-cache` (ignoré). | P0 | `PORTAGE-MAQUETTE.md §11`, `docs/scene-states.md` (desk) **Outil livré 2026-12-29 (MR !56)** : `tools/parity_diff.py` (métriques `mae`/`changed`/`luma`, seuils nommés, rapport `gnosix.parity-report.v1`), tests `tools/test_parity_diff.py`, manifeste `Q9-PARITE-V2.md` ; les paires web/natif restent à capturer et passer. |
| **C-002** | **Harnais imbriqué désormais versionné (2026-12-29), reste à câbler comme gate.** `tools/nested-smoke.sh` et `tools/nested-interact.sh` créent un Hyprland isolé (`start-hyprland`, D-Bus privé, collateurs XDG séparés), attendent READY/HEALTHY, vérifient les calques, cliquent avec `ydotool`, capturent et restaurent le curseur ; sorties dans `.ci-cache/nested/`. Pas encore dans `cargo xtask native` (une session Hyprland parente est requise). | P1 | `tools/NESTED.md`, `tools/nested-smoke.sh`, `tools/nested-interact.sh`  **Traité 2026-12-29 (MR !53)** : `tools/nested-smoke.sh`, `tools/nested-interact.sh`, `tools/NESTED.md` versionnés ; reste le câblage comme gate (session Hyprland parente requise). |
| **C-003** | **Invariants d'enveloppe non exercés sur les nouvelles surfaces.** SUR-002 (composer d'abord, peindre une fois), SUR-003 (courbure unique), SUR-004 (état repos reconstruit), SUR-007 (axes sans résidu) ne sont pas testés pour `bar_menu` ni `bar_edit`. | P0 | `gnosix.ds/core/ENVELOPE.md`, `bar_menu.rs`, `bar_edit.rs`  **Traité partiellement 2026-12-29 (MR !55)** : SUR-003 (courbure unique testée), SUR-004/SUR-007/SUR-009 (endpoint, continuité, repos sans redraw) testés pour `bar_menu`/`bar_edit` ; SUR-002 « composer d’abord » reste à formaliser. **SUR-002 formalisé 2026-12-29 (MR !59)** : test que les rectangles `slots` + `Done` (composition pure unique) ne se chevauchent jamais et restent dans le viewport pour les quatre côtés ; la couche peinte ne fait que dessiner ces rectangles. |
| **C-004** | **Transactions d'interaction encore hors `SceneEngine`.** Le portage utilise `SceneEngine::mutate`/`world_pose` pour les frames, mais les transactions d'attention/panneaux restent la machine produit ; l'invariant « une loi de scène » n'est pas encore prouvé pour ces interactions. | P1 | `PORTAGE-MAQUETTE.md` note d'électrification (2026-12-29) |
| **C-005** | **Ce que les gates verts prouvent.** `cargo xtask native` 58/58, `cargo xtask ci` 43/43, `i18n` 526/526 sont verts ; ils ne prouvent ni le rendu, ni la cohérence inter-réglages, ni les micro-interactions. | info | sorties locales du 2026-12-29 |

## 6. Ordre de traitement proposé

1. **Socle visuel (P0)** : source unique de tokens Agnosix (palette sombre + ivoire,
   rayons, traits, typographie), branchée sur `reference_bar`, `product_design`
   et `panel_rail` ; test d'invariant « une seule autorité de courbure » ;
   fond de bureau par défaut avec les tokens `wp-*`.
2. **Réglages croisés (P0)** : S-001 (verrou de Bar partout), S-002 (table de
   propriété des concepts), S-003 (matrice build standard / build d'essai),
   S-004/S-005 (tests réglage → rendu → redémarrage → défaut).
3. **Bar et Deck (P1)** : V-004/V-006/V-007, M-001/M-002/M-003/M-005 —
   enveloppe du menu et du mode édition, anneau de module, « Terminer »,
   cartes d'application, poignée de cache, états survol/appui/focus.
4. **Micro-interactions (P1)** : contrats de mouvement par surface (durée,
   courbe/ressort, interruption, mouvement réduit, zéro redraw), puis
   télémétrie imbriquée avant/après.
5. **Gates (P0/P1)** : versionner le harnais imbriqué, ajouter Q9 v2 et un
   contrôle de parité par surface, puis seulement promouvoir les surfaces.

Chaque correction doit refermer un finding avec : test hermétique, capture
native imbriquée, télémétrie, et si possible comparaison web/natif. Un finding
ne se ferme pas parce qu'un gate vert existe : il se ferme quand le gate
mesure l'invariant nommé.
