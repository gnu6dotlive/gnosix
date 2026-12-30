# ADR-025 — Plafond SUR-012 pour S-006 : Mouvements et Contrôles

- **Status:** accepted (2026-12-30, décision de l’opérateur : option
  recommandée « 23 pages / 253 contrôles — Mouvements puis Contrôles »).
- **Changes:** SUR-012 — le plafond passe de **21 pages / 123 contrôles** à
  **23 pages / 253 contrôles** sur les faits par défaut. Les pages seront
  ajoutées dans l’ordre **Mouvements** puis **Contrôles** ; la page Labo
  n’entre pas dans le produit.
- **Mesure :** `docs/workstreams/S-006-MESURE-SUR-012.md`.

## Context

S-006 laisse deux pages produit de la maquette hors du natif : Mouvements
(`page === 'motion'`) et Contrôles (`page === 'controls'`). La maquette
compte 23 pages produit : `navPages(pages, lab=false)` retire `lab`, et
`labPage` précise que la page du labo « n’existera pas dans le shell ».
Le natif compte aujourd’hui 21 pages et exactement 123 contrôles comptés sur
les faits par défaut (marge 0). Chaque page nouvelle exige un ADR SUR-012
qui nomme la décision utilisateur remplacée et son coût mesuré.

## Decision

1. **Plafond : 23 pages / 253 contrôles** sur les faits par défaut.
   Décomposition :
   - **Mouvements** : 12 contrats de vol × 3 contrôles (Durée 60–1200 ms pas
     10 ; Trajet Droit/En arc ; Bascule Aucune/Retournée/Basculée/Pliée) + 1
     retuilage au lancement (0–200 ms pas 10) = **37 contrôles** (13
     `Slider`, 24 `Segment`) → 22 pages / 160 contrôles.
   - **Contrôles** : **93 contrôles** comptés — 79 raccourcis (`Shortcut`,
     nouveau kind compté), 2 bascules « Joker dans le Deck » (`Toggle`),
     3 sélecteurs d’action (`Choice` : 2 ajouts d’étape, 1 nouveau
     raccourci), 9 champs texte (`TextField`, nouveau kind compté : 2 noms de
     macros, 2 noms de commandes, 2 lignes de commandes, 3 replis de
     lanceurs). Les boutons d’action (Jouer, Exécuter, Supprimer, Nouvelle
     macro/commande, Importer, Réécrire, Rétablir, filtre de recherche) ne
     sont pas comptés, comme sur les pages existantes. → 23 pages / 253
     contrôles.
   - **Labo** : pas de page produit, pas de contrôle de plus ; le labo natif
     reste `component-lab` (la maquette retire `lab` hors labo).
2. **Mouvements d’abord.** La page ne peut exposer que des valeurs
   consommées par le moteur : le registre pur `motion_contracts` (port de
   `src/motion/motion.js`) est livré avant la page — `PLACES`,
   `LAYOUT_PLACES`, `checkContract`, `defineContract` (refus d’un doublon ou
   d’un contrat cassé, aucune opacité/fondu), `resolveContract` (le plus
   spécifique gagne ; overrides par clé appliqués puis revalidés, un
   override invalide est refusé en entier), `reducedContract` (`snap` → aucun
   vol ; `short` → durée /3, minimum 60 ms, sans bascule ni arc) et
   `retileDuration` (fin du retuilage 40 ms avant l’atterrissage). Les
   overrides seront persistés dans les préférences de surfaces et lus par
   les chemins de mouvement natifs correspondants ; les contrats sans
   équivalent natif restent en lecture explicite tant que le moteur ne les
   porte pas.
3. **Contrôles ensuite.** La page suppose le registre typé de raccourcis
   (81 actions, 79 liaisons, 2 macros, 2 commandes, 3 lanceurs par défaut),
   la validation (action connue, pas de combinaison double, pas de macro
   imbriquée), le bloc signé `# gnosix:begin rev=N sha256=…` dans
   `hyprland.conf` avec dérive lue par `hyprctl binds -j`
   (`owned/adopted/external/conflict/missing`, import/rewrite d’une retouche
   manuelle jamais écrasée sans accord) et la table des macros éditée,
   partagée avec l’autorité V-008. La mutation de `hyprland.conf` est une
   configuration persistante de l’hôte : elle reste soumise à l’autorisation
   de l’opérateur et l’ADR devra préciser le fichier/bloc géré avant de
   l’écrire. Le Super du labo reste hors produit.
4. **Comptage.** `settings_controls_hold_their_ratchet` passe à 253 et
   comptera les new kinds `Shortcut` et `TextField` avec les kinds existants
   (`Choice`, `Toggle`, `Stepper`, `Segment`, `Slider`). `PAGES` passera à
   22 à la livraison de Mouvements, puis 23 à celle de Contrôles.

## Consequences

- Le module `motion_contracts.rs` et ses tests d’invariants sont livrés en
  premier ; la page Mouvements (persistance des overrides, actions, lignes
  Slider/Segment, i18n, Q9 `reglages-mouvements`) et la page Contrôles
  suivent dans cet ordre, sans autre élargissement du plafond.
- Aucun contrôle n’est ajouté sur les pages existantes ; la page Labo reste
  hors produit.
- `AGENTS.md`, le commentaire du ratchet et les documents de travail
  nomment ADR-025 ; la vérification reste bornée par
  `settings_controls_hold_their_ratchet` et les paires Q9 des nouvelles
  pages.

## Livraison 2026-12-30 — page Mouvements (22 pages / 160 contrôles)

- `PageId::Motion` (Shell, 22 pages) : `Retile on launch` + 12 contrats ×
  (Durée, Path, Turn) = 37 contrôles comptés ; instrument voice (Gnosix
  Product Mono) et lignes `layout_deck` ; Q9 `reglages-mouvements` **pass**
  pleine image (`mae=0.018418`, `changed=0.073428`, `luma=0.017937`), rail
  pass (`0.007773`/`0.029095`/`0.007736`).
- `SurfacePrefs.motion` (`BTreeMap<String, MotionOverride>`) et
  `motion_retile_ms` (défaut 140) persistés/validés dans `surfaces.json` ;
  `SurfaceSetting::{MotionRetile, MotionDuration, MotionPath, MotionTurn}`,
  `LiveControl::MotionReset` ; tests page + préférences + `motion_contracts`.
- Plafond effectif : 22 pages / 160 contrôles ; `SETTINGS_CONTROLS_RATCHET`
  reste 253 pour Contrôles (93 contrôles à venir).
- Reste dans S-006 : page Contrôles (registre de raccourcis, bloc signé,
  table des macros/commandes) et le branchement des overrides sur les vols
  natifs lorsque le moteur de vols sera porté (les contrats sont résolus et
  persistés ; les animations de vol natives n'existent pas encore).

## Livraison 2026-12-30 — premier chemin de vol natif branché

- `motion_contracts.rs` porte le solveur de vol (`Pose`, `Flight`,
  `FlightPose`, `ease`, `face_at`, `Flight::pose_at`) : centres, ease, arc
  perpendiculaire, w/h/rot, phase de bascule à `turnAt`, face/turn ; 7 tests.
- `scene_runtime/deck_flight.rs` branche les overrides sur un chemin natif
  réel : un dépôt sur le Deck (`DropTarget::Insert`) fait voler la carte
  depuis le fantôme tenu jusqu’à sa case sous le contrat résolu
  `held.card->deck.*` (carte) ou `* -> *` (tuile AppStack), avec la durée,
  le trajet et la bascule réglés dans Mouvements ; mouvement réduit :
  `snap` saute, `short` raccourcit. Reçus `GNOS_UX_FLIGHT state=start/settled`.
- Imbriqué `deck-flight` avec override `dur=800 ms, path=arc, turn=flipY` :
  `GNOS_UX_FLIGHT state=start … contract=held.card->deck.* dur_ms=800
  path=Arc turn=FlipY` puis `settled … p=1.000`, `DECK_FLIGHT_OK`, capture
  `docs/evidence/deck-flight/01i-deck-flight.png`.
- Restent à brancher : les autres contrats de vol natifs (`desktop.window ↔
  deck.stash.card`, `held.window`, `held.card -> desktop.window/bar.ws`,
  `appstack.card -> desktop.window`, `deck.* -> desktop.window`) et le
  retuilage (pas de retuilage de fenêtres natif) ; la page Contrôles.

## Livraison 2026-12-30 — autorité pure des raccourcis et du bloc signé

- `crates/gnos-ux-gpui/src/shortcuts.rs` (port pur de `desk/src/controls/controls.js`) :
  - **Registre typé** : 81 actions (12 `Shell`, 62 `Dispatch`, 3 `Launch`,
    2 `Command`, 2 `Macro`) et 79 liaisons par défaut ; `registry_errors`
    refuse action inconnue, combinaison double, macro imbriquée ou étape
    inconnue, commande sans ligne, bind adopté sans sa ligne.
  - **Bloc signé** : `bind_line`, `live_bind`, `block_body`, `signed_block`
    (`# gnosix:begin rev=N sha256=H`), `read_block` (signature vérifiée),
    `hand_edits`, `write_block`, `sync_block` (révision déplacée seulement
    quand le corps change ; une retouche manuelle n’est jamais écrasée),
    `receipt_of` / `add_receipt` (6 derniers reçus).
  - **Dérive** : `parse_binds` (lignes Hyprland), `classify` et `drift_rows`
    (`owned/adopted/external/conflict/missing`), `adopt` / `release`,
    `import_edits` (adopte une liaison ajoutée, libère une retirée, renvoie
    les options du wm), `conflicts_for` (conflits table / fichier).
  - **Clavier** : `key_name_from_code` (`KeyboardEvent.code` → clé Hyprland),
    `chord_label`, `action_label`, `key_name_from_code`.
  - **Parité** : le SHA-256 du corps du bloc par défaut avec la config de test
    est identique à la maquette (`e8c56087…d367`), vérifié par test.
- **Limite** : module pur livré, aucun fichier de l’hôte n’est lu ni écrit.
  La page Contrôles (93 contrôles), la lecture de `hyprland.conf` /
  `hyprctl binds -j` et la mutation du bloc restent soumises à
  l’autorisation de l’opérateur (fichier/bloc géré à préciser) ; le Super du
  labo reste hors produit.

## Livraison 2026-12-30 — persistance du registre de raccourcis

- `shortcuts.rs` : `ActionKind`, `Action`, `BindOrigin`, `Bind` et
  `ShortcutRegistry` sérialisables (serde, défauts du registre) ; `registry_errors`
  aligné sur la maquette (une commande peut avoir une ligne vide).
- `SurfacePrefs.shortcuts: Option<ShortcutRegistry>` (`surfaces.json`, absent =
  table déclarée de 81 actions / 79 liaisons) ; `is_valid` vérifie
  `registry_errors` et une table invalide est ignorée champ par champ sans
  perdre les autres réglages.
- Mutations bornées `SurfacePrefs` : `shortcut_registry`, `reset_shortcuts`,
  `unbind_shortcut`, `rebind_shortcut`, `add_shortcut`, `set_shortcut_name`,
  `set_command_line`, `add_macro_step`, `remove_macro_step`, `new_macro`,
  `new_command`, `delete_custom_action` ; chaque édition est refusée en bloc
  si le registre résultant ne passe plus `registry_errors` (combinaison double,
  macro imbriquée, action inconnue).
- Tests : 2 tests `surface_prefs` (aller-retour JSON, édition refusée en bloc,
  repli sur défauts) + 9 tests `shortcuts` ; aucune lecture/écriture de
  `hyprland.conf` ni de `hyprctl binds -j` (mutation hôte toujours soumise à
  autorisation opérateur).
- Reste : la page Contrôles (23e page, 93 contrôles, kinds `Shortcut` et
  `TextField`), ses actions `LiveControl`, le rendu/layout, le harnais
  imbriqué et Q9 `reglages-controles`.

## Décision opérateur 2026-12-30 — écriture du bloc signé

L’opérateur autorise l’écriture du bloc signé `# gnosix:begin … # gnosix:end`
dans un **fichier dédié `~/.config/hypr/gnosix.conf`**, inclus par
`hyprland.conf`, et jamais directement dans `hyprland.conf`. L’écriture n’a
lieu que sur **action explicite** de l’opérateur, avec sauvegarde et
rollback ; une retouche manuelle du fichier dédié est détectée par la
signature et n’est jamais écrasée sans accord (import ou réécriture). La
lecture de la dérive reste `hyprctl binds -j` ; le Super du labo reste hors
produit.

## Livraison 2026-12-30 — page Contrôles (23 pages / 253 contrôles)

- `PageId::Controls` (catégorie Shell, icône `keyboard`, `PAGES` 23) ;
  `controls_lines` expose exactement **93 contrôles** sur les faits par défaut :
  79 `Shortcut` (table par groupe, clic = retirer la liaison via
  `SurfacePrefs::unbind_shortcut`), 2 `Toggle` (« Joker dans le Deck »,
  persisté dans `SurfacePrefs.shortcut_jokers`), 3 `Choice` (2 ajouts d’étape
  de macro, 1 nouveau raccourci), 9 `TextField` (2 noms de macros, 2 noms de
  commandes, 2 lignes de commandes, 3 replis de lanceurs).
- Nouveaux kinds `SettingsLine::{Shortcut, TextField}` comptés par le ratchet
  (`SETTINGS_CONTROLS_RATCHET` 253) ; rendu/line_height/line_buttons/layout
  dans `settings_panel.rs` et `settings_view.rs`.
- Actions `LiveControl::{ShortcutUnbind, ShortcutAddNext, ShortcutJoker,
  MacroStepAdd, ShortcutsReset}` dans `utilities.rs`, écriture `surfaces.json`,
  `SettingsChanged`, reçus `GNOS_UX_SHORTCUT`.
- i18n fr 666/666 ; test `the_controls_page_exposes_the_shortcut_table_and_its_ninety_three_controls`.
- Limites : les `TextField` sont affichés (pas encore d’édition clavier),
  aucun fichier `hyprland.conf`/`gnosix.conf` n’est lu ni écrit, pas encore de
  harnais imbriqué ni de Q9 `reglages-controles`.

## Livraison 2026-12-30 — édition clavier des TextField, harnais et Q9 Contrôles

- Les 9 `TextField` portent `LiveControl::ShortcutText(ShortcutTextField::*)` :
  clic → saisie clavier (`Backspace`, `Esc` annule, `Entrée` valide, 96
  caractères max) → `SurfacePrefs::{set_shortcut_name, set_command_line,
  set_launcher_command}` + `surfaces.json` + `SettingsChanged` + reçus
  `GNOS_UX_SHORTCUT_TEXT`.
- Harnais imbriqué `reglages-controles` : navigation vers Contrôles, capture
  `09d-settings-controls.png`, défilement au champ `macro_name:0`, saisie
  `Essai`, validation, vérification de `surfaces.json`, capture
  `09e-settings-controls-edited.png`, `REGLAGES_CONTROLES_CAPTURE_OK`.
- Q9 v2 `reglages-controles` capturé (`docs/evidence/q9-v2/reglages-controles/`) :
  pleine image `mae=0.031427` (pass), `changed=0.159314` (pass),
  `luma=0.030200` (fail) ; rail pass (`0.007778`/`0.029000`/`0.007741`) ;
  page et nav en échec — le haut de page natif doit encore reprendre la carte
  du bloc signé, les écarts, les reçus et le filtre de la maquette.

## Livraison 2026-12-30 — haut de page Contrôles et Q9 passant

- Nouvelles lignes non comptées : `BlockStatus`, `Button`, `Counts`,
  `DriftCard`, `Receipt`, `Search` (kinds `block_status`, `button`, `counts`,
  `drift`, `receipt`, `search`) ; le compte reste **93 contrôles** (253 au
  total). Voix instrument (Product Mono) étendue à Contrôles.
- `SurfacePrefs::read_shortcuts_host` lit en lecture seule
  `$XDG_CONFIG_HOME/hypr/hyprland.conf` et `.../gnosix.conf` (repli sur
  `hyprland.conf` pour le bloc) ; la page affiche la carte du bloc signé
  (`# gnosix:begin rev sha256`), le bouton « Simuler une retouche », les
  pastilles des cinq états, une carte par écart (ligne, explication,
  boutons), le reçu et le filtre. Aucune écriture de fichier n’est faite.
- Pour Q9 `reglages-controles`, le harnais amorce le bac à sable isolé avec
  la paire de fichiers du fixture de la maquette (`USER_CONF` +
  `signed_block(default_registry, [])`), jamais la configuration de l’hôte.
- Résultat Q9 : pleine image **pass** (`mae=0.020420`, `changed=0.086880`,
  `luma=0.019175`), rail **pass**, nav+panneau **pass** ; crop page encore
  fail (`luma=0.028305`). Test de page étendu (bloc intact, counts 79/1/2,
  3 écarts, reçu, 93 contrôles).

## Livraison 2026-12-30 — écriture/rollback explicite de gnosix.conf et boutons d’écart

- `SurfacePrefs::write_shortcuts_block` (bouton « Écrire le bloc dans
  gnosix.conf ») : écrit le bloc signé dans le **fichier dédié**
  `$XDG_CONFIG_HOME/hypr/gnosix.conf` (jamais `hyprland.conf`), crée
  `gnosix.conf.bak` avant d’écraser un fichier existant, refuse un bloc
  retouché à la main ou malformé (`blocked=true`, fichier et sauvegarde
  intacts), ne déplace la révision que si le corps change, écriture
  atomique (`.tmp` + renommage), reçu ajouté (`shortcut_receipts`, 6
  derniers, persisté dans `surfaces.json`), save `surfaces.json`.
- `SurfacePrefs::rollback_shortcuts_block` (bouton « Restaurer gnosix.conf ») :
  restaure `gnosix.conf.bak` sur `gnosix.conf`, retire la sauvegarde, ajoute
  un reçu `rollback`.
- Boutons d’écart branchés : `LiveControl::ShortcutAdopt(index)` applique
  `shortcuts::adopt` (la ligne de l’utilisateur entre dans la table comme
  liaison adoptée, le bind de table du même chord est remplacé) et
  `ShortcutRelease(index)` applique `shortcuts::release` ; ces actions
  modifient la table persistée (`surfaces.json`) et demandent ensuite une
  écriture explicite. `LiveControl::ShortcutsWrite` / `ShortcutsRollback`
  portent les deux boutons de bas de page (non comptés).
- Les reçus stockés sont affichés dans la section Reçus (plus récents
  d’abord) ; à défaut le reçu dérivé du bloc lu est montré.
- Test `the_signed_block_writes_backs_up_refuses_hand_edits_and_rolls_back`
  (première écriture rev 1, réécriture inchangée, changement de table →
  rev 2 + `.bak`, refus sur retouche manuelle, rollback, absence de
  sauvegarde refusée). Q9 `reglages-controles` reste **pass** pleine image
  (`mae=0.020419`, `changed=0.086844`, `luma=0.019175`), rail pass ; crop
  page encore fail (`luma≈0.028`).

## Livraison 2026-12-30 — Q9 Contrôles entièrement passant et bouton de retouche actif

- Page Contrôles alignée : titre « The signed block » en `Group`, carte du
  bloc à 54 px dans une ligne de 68 px, polices/tailles de la maquette
  (titre du bloc 14 px gras, sha et horodatage 12.5 px mono), pastilles
  d’état réduites à leur contenu (14 px), padding des cartes d’écart
  compensant la bordure (9/9 px), reçus à 20 px, deux espaceurs de 6 px
  avant « Reçus » et « La table », reçu horodaté `· start`, libellé de
  lanceur « Launch Terminal » traduit (`Launch`), chips de comptage 10 px.
- **Q9 v2 `reglages-controles` : les 4 comparaisons passent** — pleine image
  `mae=0.016036`/`changed=0.060317`/`luma=0.015352`, page 388×736
  `0.015797`/`0.077102`/`0.015478`, nav+panneau `0.011394`/`0.058164`/
  `0.010603`, rail `0.007552`/`0.029063`/`0.007514`.
- **« Simuler une retouche » actif** (`LiveControl::ShortcutsSimulateHandEdit`,
  bouton `alt`) : ajoute `# hand edit` dans le bloc signé de `gnosix.conf`
  (signature cassée, carte « Edited by hand ») ; l’écriture suivante est
  refusée (`blocked=true`) sans toucher au fichier ni à la sauvegarde —
  vérifié dans `the_signed_block_writes_backs_up_refuses_hand_edits_and_rolls_back`.

## Livraison 2026-12-30 — retuilage natif et vol `desktop.window -> deck.stash.card`

- **Retuilage natif (`desktop.layout`, `retile_ms`)** : `motion_contracts`
  porte `LayoutRect` et `Retile::pose_at` (interpolation sous l’ease du
  contrat `desktop.layout`, test `a_retile_slides_its_rect_under_the_layout_contract_ease`).
  `SceneHost::{start_deck_retile, apply_deck_retile, tick_deck_retile}` :
  au dépôt d’une carte sur le Deck, les cartes déjà là glissent de leur
  ancienne case à la nouvelle sur `retile_duration(retile_ms, landing_ms)`
  (140 ms par défaut, toujours 40 ms avant l’atterrissage) ; la forme du
  Deck est interpolée à chaque frame ; mouvement réduit ou retile 0 → saut.
  Preuve imbriquée `deck-flight` : `GNOS_UX_RETILE state=start dur_ms=140
  contract=desktop.layout->desktop.layout cards=7`, `settled frames=23`,
  `DECK_FLIGHT_OK` (`docs/evidence/deck-retile/`).
- **Deuxième contrat de vol natif (`desktop.window -> deck.stash.card`)** :
  `SceneHost::start_stash_flight` sur `DropTarget::Stash` ; source = fantôme
  tenu, cible = poignée de cache ; override Mouvements lu par
  `SurfacePrefs::motion_for`. Preuve imbriquée `stash-flight` avec override
  `dur=700 ms, path=straight, turn=flipX` : `GNOS_UX_FLIGHT state=start …
  contract=desktop.window->deck.stash.card dur_ms=700 path=Straight
  turn=FlipX`, `settled … p=1.000`, `GNOS_UX_STASH state=observed count=1`,
  `STASH_FLIGHT_OK` (`docs/evidence/stash-flight/01j-stash-flight.png`).
- Limite : le retuilage porte sur les cartes du Deck (surfaces composées par
  le shell) ; les fenêtres Hyprland elles-mêmes ne sont pas animées.

## Livraison 2026-12-30 — vols natifs de lancement (`held.card` / `appstack.card` → `desktop.window`)

- `SceneHost::start_launch_flight` (`deck_flight.rs`) sur `DropTarget::Launch`
  dans `deck_drop` : une carte du Deck (hors `class:` / jokers) ou une tuile
  d’AppStack lâchée sur le bureau vole du fantôme tenu vers la zone de
  fenêtre ouverte au point de dépôt (moitié de l’espace, centrée sur le
  pointeur, bornée à l’écran), sous le contrat résolu
  `held.card->desktop.window` ou `appstack.card->desktop.window`, override
  Mouvements lu par `SurfacePrefs::motion_for`, mouvement réduit respecté.
- Test `motion_overrides_persist_step_and_reset_through_the_surface_preferences`
  étendu (les deux contrats de lancement résolus ; override 650 ms / arc /
  flipY relu).
- Preuve imbriquée `launch-flight` (override `held.card->desktop.window`
  dur=650 ms path=arc turn=flipY) : `GNOS_UX_FLIGHT state=start … dur_ms=650
  path=Arc turn=FlipY`, `GNOS_UX_FLIGHT state=settled … p=1.000`,
  `LAUNCH_FLIGHT_OK`, capture `docs/evidence/launch-flight/01k-launch-flight.png`.
- Limite : la cible est la zone de fenêtre ouverte au point de dépôt (le
  shell n’a pas la géométrie de tuilage Hyprland) ; le lancement réel dans
  le bac à sable isolé rend `SPAWN_FAILED` (pas de systemd utilisateur).

## Livraison 2026-12-30 — vol natif `deck.stash.card -> desktop.window`

- `SceneHost::start_stash_restore_flight` (`deck_flight.rs`) : la
  restauration d’une fenêtre de la cache (clic sur la carte du tiroir ou
  glisser hors du tiroir, dans `deck_pointer_up`) vole de la carte du tiroir
  (`product_stash::drawer_card_rect`) vers sa case de bureau (moitié de
  l’espace, centrée sur le dépôt ou au centre) sous le contrat exact
  `deck.stash.card->desktop.window` (arc -40, pliée, 340 ms par défaut) ;
  override Mouvements lu par `SurfacePrefs::motion_for`, mouvement réduit
  respecté. Reçus `GNOS_UX_FLIGHT state=start/settled`.
- Test `motion_overrides_persist_step_and_reset_through_the_surface_preferences`
  étendu : `deck.stash.card->desktop.window` résolu et override `680 ms /
  arc / fold` relu.
- Preuve imbriquée `stash-restore-flight` (override `deck.stash.card->desktop.window`
  dur=680 ms path=arc turn=fold) : `GNOS_UX_STASH state=restore … outcome=Ok`,
  `GNOS_UX_FLIGHT state=start … dur_ms=680 path=Arc turn=Fold arc=-40.0`,
  `GNOS_UX_FLIGHT state=settled … p=1.000`, `STASH_RESTORE_FLIGHT_OK`,
  capture `docs/evidence/stash-restore-flight/01l-stash-restore-flight.png`.
- Reste : `bar.ws` (dépôt sur une case d’espace de travail, qui demande le
  ciblage des workspaces de la Bar et le déplacement de fenêtre Hyprland),
  `held.window`, les résidus V-008/V-009.

## Livraison 2026-12-30 — vol natif `held.card -> bar.ws`

- `BarPointerRouter::workspace_rect_at` / `BarPopoutHost::workspace_rect_at`
  résolvent la case d’espace de la Bar sous le pointeur et son rectangle
  (Left/Right/Top/Bottom).
- `deck_drop` intercepte le dépôt d’une carte à fenêtres sur une case :
  `SceneHost::start_bar_ws_flight` fait voler la carte vers la case sous
  `held.card->bar.ws` (override Mouvements lu, mouvement réduit respecté),
  puis `ProductController::move_application` demande le déplacement de la
  fenêtre vers l’espace observé (`workspace_manager_targets`). Reçus
  `GNOS_UX_FLIGHT` et `GNOS_UX_BAR_WS action=move ws=… outcome=…`.
- Test `motion_overrides_persist_step_and_reset_through_the_surface_preferences`
  étendu (`held.card->bar.ws`, override 520 ms / arc relu).
- Preuve imbriquée `bar-ws-flight` : `GNOS_UX_FLIGHT state=start … contract=
  held.card->bar.ws dur_ms=520 path=Arc turn=None arc=30.0`,
  `GNOS_UX_BAR_WS action=move … ws=0 pid=171406 outcome=ClientTransport`,
  `GNOS_UX_FLIGHT state=settled … p=1.000`, `BAR_WS_FLIGHT_OK`, capture
  `docs/evidence/bar-ws-flight/01m-bar-ws-flight.png`. Dans le bac à sable
  isolé le service d’activation n’est pas actif (`ClientTransport`).
- Reste : `held.window` et les résidus V-008/V-009.

## Livraison 2026-12-30 — V-008 : le lieu du dépôt d’une macro décide

- `macros_host::MacroPlace { ws }` : `deck_drop` calcule la case d’espace de
  la Bar sous le pointeur (via `workspace_rect_at`) ou l’espace actif et le
  transmet à `run_macro`. En exécution : `rail_workspace` active l’espace visé
  (reçu `GNOS_UX_MACRO_PLACE id=… ws=Some(n) activated=true|false`) et chaque
  étape `wm.ws.N` est sautée avec `outcome=Ok detail=place_decides` ; les
  lancements qui suivent s’exécutent sur cet espace.
- Le vol `appstack.card->desktop.window` part de la tuile Joker vers la case
  de fenêtre (`GNOS_UX_FLIGHT`).
- Harnais `joker-drag` étendu : exige `GNOS_UX_MACRO_PLACE` et
  `action=wm.ws.3 outcome=Ok detail=place_decides` ; preuve
  `docs/evidence/v008-macro-place/01h-joker-drag.png`.
- Restent V-008 : pastilles icône/glyphe, marques épinglées/armées ;
  V-009 : shader GPU, ombres/tokens.

## Livraison 2026-12-30 — V-009 : alphas des ombres Ivory

- `theme::resolve_for` : en thème Ivory, les trois jetons d’ombre sombres
  résolvent vers les valeurs `tokens.js` Ivory — `rgba(60,48,30,.22)`
  (`shadow-card`, alpha 0x38), `.30` (`shadow-held`, 0x4d), `.14`
  (`shadow-key`, 0x24) — au lieu de garder les alphas sombres
  0.35/0.45/0.30. Test
  `ivory_shadow_tokens_use_the_mockups_warm_umber_and_alphas`.
- Q9 `ivoire` recapturé : pleine image **pass** (`mae=0.009915`,
  `changed=0.035265`, `luma=0.009527`), rail **pass**
  (`0.008783`/`0.027271`/`0.008779`) ; preuve
  `docs/evidence/v009-ivory-shadows/`.
- Restent V-008 (pastilles icône installée vs glyphes Tabler), V-009 (pas de
  shader GPU, couleurs hors tokens non auditées) et `held.window`.

## Livraison 2026-12-30 — V-008 : glyphes Tabler, couleurs de jeton et alpha

- `deck::stack_view::catalog_app` / `appstack_colour` : les applications
  connues prennent le glyphe Tabler et la couleur de jeton de la maquette ;
  les autres gardent l’icône installée et la couleur hachée (`pip_colour`).
- Correction transversale d’alpha : `PIP_COLOURS[..] | 0xff00_0000`,
  `JOKER_COLOUR | 0xff00_0000` et `entry.colour | 0xff00_0000` mettaient
  l’alpha dans l’octet rouge ; remplacés par `(rgb << 8) | 0xff`
  (`stack_view.rs`, `deck_dock.rs`, `deck_actions.rs`, `deck_flight.rs`).
- Test `known_apps_take_the_mockup_glyph_and_colour_and_unknowns_the_hash`.
- Q9 `applications` **pass** (`mae=0.014887`, `changed=0.044770`,
  `luma=0.013936`, rail `0.007812`/`0.028935`/`0.007777`), `bureau-nu`
  **pass** (`0.015348`/`0.042043`/`0.015255`) ; preuve
  `docs/evidence/v008-appstack-glyphes/`.
