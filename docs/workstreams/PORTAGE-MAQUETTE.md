# Porting the Agnosix mockup to the native gnosix — the surface matrix

**Decision (operator, 2026-12-20; Q10, Q15 in `gnu6/desk` `docs/MAQUETTE.md`).**
Agnosix is the design of the next gnosix. The native shell aligns on the
mockup, surface by surface, on `main`: one merge request per surface, replacing
the old surface behind its proof. This file is the matrix Q10 asks for and
`gnosix` owns it; the design itself stays in `gnu6/desk` (`docs/MAQUETTE.md`).

- **Observed at:** `gnosix` `ee05b409` (2026-12-28, `in-gnu6-core` merged),
  `desk` `b8da933`, `in.gnu6` `af48fea` (`ENGINE-CONFORMANCE-v1`).
- **Classes** are the vocabulary of [`docs/status/STATUS.md`](../status/STATUS.md)
  (PROVEN, QUALIFIED, SOURCE-QUALIFIED, EXPERIMENTAL, OPEN) and are not new
  claims. `—` means no native surface exists yet (or it is not a STATUS claim).
- **Q9 states:** `B` = `bureau.json`, `F` = `deux-fenetres.json`, `S` =
  `deux-sorties.json` (`gnu6/desk` `fixtures/scene-states/`). `—` = not covered
  by the frozen-state format v1 (`docs/scene-states.md`: v1 covers the desktop,
  the Bar, the Deck and the windows; open surfaces, module layout, toasts,
  notifications, OSD and app content are deferred to a later version).

## 1. Engine — P0 (done)

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class |
|---|---|---|---|---|---|---|
| Scene algebra and dynamics | `@gnu6/in` (in.gnu6, pinned); `src/tx/tx.js`, `src/algebra` in the bundle | `crates/in-gnu6-core` (P0, `f97cb491`) | the nine scene laws (`inspect_scene_laws`), `SceneEngine` transactions, analytic spring, hierarchy, lifecycle | `in.gnu6` is the reference; the crate reproduces `ENGINE-CONFORMANCE-v1` (32 TS tests, 7 Rust tests) | n/a | SOURCE-QUALIFIED (tests and clippy in `cargo xtask ci`; not yet wired into `gnos-ux-gpui`) |
| Product contracts | `src/lab/presets.js`, `src/product/*` | `in-gnu-os-settings-core`, `in-gnu-os-desktop-profiles`, `in-gnu-os-settings-read-model`, `gnosix-hyprland` | — (settings/profile contracts, not scene laws) | typed, effect-free contracts; profile store writes through its authority | n/a | PROVEN (profile store), SOURCE-QUALIFIED (settings core, default profile) |

**Wiring (2026-12-29).** `gnos-ux-gpui` depends on `in-gnu6-core`:
- the shared Dock/AppStack envelope advances through `spring_step` with the
  shell's material spring (`SpringConfig`, Advanced › Extrusion, ADR-001);
- every `ProductLayout::frame` commits its scene nodes and relations through
  `SceneEngine::mutate` (scene laws: order permutation, acyclic parent,
  explicit relation kinds), and each child's envelope origin is recomputed
  from its parent's world pose through `world_pose`
  (`product_scene_engine.rs`). Interaction transactions (attention/panel
  toggles) still use the product's own state machine; the "engine law" column
  below stays the target law for the remaining surfaces.

## 2. Bar and modules

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Bar frame: edge, thickness, reveal, travel | `src/render/view.js` (`sideFrame`, topology), `src/topology/rail.js`, `src/render/main.js` | `crates/gnos-ux-gpui/src/product_bar.rs`, `product_bar_settings.rs`, `rail_topology.rs`, `scene_runtime/bar_travel.rs`, `scene_runtime/rail.rs` | Ω (order, poses) + `SceneEngine` transaction for geometry; `spring_step` for travel/reveal | one persistent Bar on any edge of any output; it travels along the frame, modules ride and turn with it; edge, density, thickness, visibility settings | B, S | QUALIFIED | = (the mockup gained the bottom edge in M5) |
| Bar zones: start / centre / end, justified | `src/catalog/modules.js` (`ZONES`), `src/render/bar.js`, `src/render/view.js` (`barRow`, `barGap`) | `product_bar.rs`, `scene_runtime/bar_drag.rs`, `modules.rs` | `SceneEngine` order/injectivity; module order is data, not scene order | three zones, free length shared by spacers; the Bar's modules reorder by drag | B | QUALIFIED | = |
| Overflow panel « … » (BAR-02A) | `src/render/view.js` (`barOverflow`), `index.html` | `overflow_panel.rs`, `overflow_view.rs` | — (layout measure, no scene mutation) | modules that do not fit leave the row for a « … » panel; choosing one opens it; they return when room returns | — | QUALIFIED (Bar) | = (both now) |
| Module edit mode: catalogue, context menu, layout lock | `src/render/bar.js` (edit mode), `src/render/main.js` (`editBar`, `openBarMenu`), `src/render/settings.js` (Bar › Modules) | catalogue Settings › Bar (MODS-01B), drag reorder, **layout lock** (`SurfacePrefs.bar_layout_locked`, drag + Shift+arrows refused `GNOS_UX_BAR_DRAG state=locked`), **context menu** (`bar_menu.rs` : clic droit sur un module ou la Bar → déplacer avant/après, retirer de la Barre, verrouiller/déverrouiller la disposition, réglages de la Barre), **mode édition** (`bar_edit.rs` : `+` par zone ouvrant la liste des modules natifs cachés à ajouter ; `Done`/Échap/verrou le quittent) | `SceneEngine` for the module layout transaction | explicit edit mode, catalogue of native modules, menu, locked layout | `bar-menu`, `bar-edition` | QUALIFIED | = (catalogue, verrou, menu contextuel et mode édition avec « + » par zone) ; **vérification menus extrudés 2026-12-30** : `every_bar_menu_joins_the_shell_field_as_one_piece` (4 côtés × 3 révélations), `every_tray_menu_joins_the_shell_field_as_one_piece`, `the_appstack_panel_joins_the_fused_deck_field`, assertions `GNOS_UX_SHELL_FIELD` du harnais sur `bar-menu`/`deck-menu`/`utilities`/`applications`, preuves `docs/evidence/extruded-menus/` |
| Modules: workspaces, active window, clock, quick settings, session | `src/render/view.js`, `src/render/bar.js`, `src/scene/panels.js`, `src/catalog/modules.js` | `product_workspace_presentation.rs`, `product_bar.rs`, `product_clock.rs`, `product_status_glyph.rs`, `product_status_session.rs`, `session_panel.rs`, `modules.rs` | Ω + `SceneEngine`; `spring_step` for the reactive states | the modules manifest: workspaces, active window, clock, quick settings, session (`gnos-modules/manifests`) | B, S | QUALIFIED | = |
| Tray | `src/render/view.js` (tray, simulated menus) | `product_tray.rs`, `product_tray_*.rs` (real dbusmenu) | — | tray icon per running app that asks for it; the native real menus stay | B | QUALIFIED (Bar) | = (mockup menus are simulated) |
| Notification bell, Settings, Applications as Bar modules | `src/catalog/modules.js` (`native: null`), `src/render/bar.js` | `BarModule::{Notifications, Settings, Applications}` (profile layout), manifests `notifications.toml` / `settings.toml` (bar + deck) / `applications.toml`, `IdleBarEntry` paint + routing + clicks (bell → notification centre, Settings → Settings, Applications → AppStack) | — | the three tokens enter the Bar as modules | — | — | = (2026-12-28) |
| State popouts: network / Bluetooth / battery / audio | Q3: one quick-settings panel opened on the pressed state (`src/scene/panels.js`, `src/render/view.js`) | `utilities_panel.rs` (single panel: toggles, brightness, volume; click on the status icons), `bar_status_popouts.rs` / `bar_popout_host.rs` (host code kept for tests; per-status hover triggers off) | `spring_step` for the panel | a single quick-settings panel opened unfolded on the pressed state; replaces the per-status popouts | — | QUALIFIED (single panel) | = (Q3 : survol n'ouvre plus de popout par statut ; le clic ouvre Utilities ; les listes réseau/appareils de la maquette restent à ajouter) |
| Keyboard on the Bar | `src/render/main.js` (shell focus, ring), accessibility names | `scene_runtime/bar_keys.rs` (partial); STATUS: designed, not built | — | focus, arrows, Enter on the Bar | — | OPEN | web → natif |

## 3. Deck, AppStack, cards

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Deck, magnification wave, drag | `src/render/view.js`, `src/render/deck-layout.js`, `src/scene/drawer.js` | `deck.rs`, `deck/wave.rs`, `deck/wave/*`, `deck/drag.rs`, `deck/modules.rs` | analytic spring (`spring_step`) on deck wave and cards | dock of app cards with magnification; wave and drag | B, F, S | QUALIFIED | = |
| AppStack: recent, A–Z, categories, search | `src/appstack/search.js`, `src/render/view.js` | `product_appstack.rs`, `product_appstack_view.rs`, `product_appstack_search_input.rs`, `product_application_search.rs`, `deck/stack.rs`, `deck/stack_view.rs` | — | the AppStack searches the application catalogue (recent, A–Z, categories, search modes) and launches | A (2026-12-30) | QUALIFIED | **Panneau Agnosix porté 2026-12-30 (MR !99)** : panneau flottant au-dessus du Deck inchangé, en-tête/croix, champ 40 px dans le panneau, rail 32 px à suits, grille 76×97 de cartes 48×67, corps plafonné à 70 % ; Q9 `applications` PASS pleine image (`mae=0.018152`, `changed=0.054862`, `luma=0.017393`), preuve `docs/evidence/q9-v2/applications/`. **Catégories 4 suites + ★ Jokers 2026-12-30** : les neuf catégories freedesktop sont ramenées à ♦ Internet / ♠ Développement / ♥ Multimédia / ♣ Système, Jokers dernier et sélectionnable vide (repli `NoMacros`, autorité des macros absente) ; Q9 `applications` recapturée luma 0.018897. **Macros et Jokers 2026-12-30 (ADR-021)** : table `macros.rs` (Focus mode, Morning), onglet ★ Jokers peuplé (Focus mode puis Morning), Jokers cherchés par nom seulement, tuiles roses avec icône Tabler et `macro_run` ; main par défaut avec Joker ; `JOKERS_CAPTURE_OK`, `JOKER_RUN_OK`. **Délai et glisser Joker 2026-12-30 (ADR-024)** : étapes de macro à 160 ms (`macro_step_gap`, asynchrone, immédiat en mouvement réduit) et Joker saisissable depuis l’AppStack puis déposé sur le bureau pour jouer sa macro (clé `joker:<macro>`, `deck_drop` → `run_macro`), `JOKER_GAP=0,184,364,524`, `JOKER_DRAG_OK`, `docs/evidence/macros-jokers/01h-joker-drag.png`. Restent : pastilles icône installée contre glyphes Tabler, placement de la première fenêtre d’une macro déposée. |
| Jokers (macros) in the AppStack | `src/catalog/catalog.js`, `src/appstack/search.js` | absent | — | a joker is a macro card that acts on the catalogue entry | — | — | web → natif |
| Card action sheet | `src/render/main.js` (`openSheet`, sheet) | `deck/sheet.rs` | — | a card's action sheet (open, new window, pin, stash, arm, …) | — | QUALIFIED | = |
| Stash (drawer, stacks), card forms (tile, playing, tarot), fan, module tokens, name tab | `src/render/view.js`, `src/render/settings.js` (Deck forms), `src/scene/drawer.js`, `src/catalog/modules.js` | `product_stash.rs`, `deck.rs` (`DeckLookPrefs`/`DeckLook`), `deck/wave.rs` (rotations/élévation), `scene_runtime/deck_dock.rs` (tuile/carte/tarot, face sombre, modules cartes, canvas d’éventail, `card_tab`/`tab_h`) | `SceneEngine` for the stash transaction; `diff_scene_lifecycle` for put-away/persist | piles in a drawer, card forms, fan, module tokens and the name tab | `deck-formes`, `deck-eventail`, `deck-tuiles` (2026-12-30) | QUALIFIED | **Formes et éventail portés 2026-12-30 (MR !101)** : Q9 v2 `deck-formes` luma 0.008092, `deck-eventail` 0.018172, `deck-tuiles` 0.004254 ; preuves `docs/evidence/q9-v2/{deck-formes,deck-eventail,deck-tuiles}/`. **Contrôles Réglages et page Deck Agnosix portés 2026-12-30 (ADR-017)** : les douze `SurfaceSetting` du look sont exposés sur la page Deck (segments/curseurs/bascules, dépendances S-005, `reserve_deck` réservé aux fenêtres via `edge_zones_with_deck`), lignes flex `layout_deck`/`deck_row`, page défilante Agnosix ; Q9 `reglages-deck` PASS (pleine image luma 0.018694, page 0.015071). **Modules menu/contexte, jetons serrés et groupes portés 2026-12-30 (ADR-018)** : jeton Modules et fiche `SheetItem::Module`, résolution contextuelle, `tok_stack`, `ctx_share_bp`, `deck_groups` ; Q9 `deck-menu`/`deck-contexte` luma 0.011478, `deck-jetons` 0.019183. **Carte tenue et finitions V-006 2026-12-30** : fantôme de carte tenue forme/face (`held_card`, `DeckDrag` w/h/suite), icônes de la fiche Modules, sillon jusqu’à la cache, dispersion pointeur ; capture `docs/evidence/deck-held/01d-deck-held.png`. **Inclinaison et dispersion clavier 2026-12-30** : carte tenue inclinée par `DeckDrag::point`/canvas tourné (`the_carried_card_leans_into_its_horizontal_speed`, capture `docs/evidence/deck-held/01d-deck-held.png`) ; clavier shell → Deck par Tab (`DeckKeyTarget`, anneau, dispersion des jetons, `DECK_KEYS_OK`, `docs/evidence/deck-keys/`). **Ressort d’approche de `modSpread` 2026-12-30** : `DeckLook::module_spread` fraction 0–1 animée par `spread_approach` (70 ms / tempo, réduction immédiate), écart des jetons interpolé ; reçu `GNOS_UX_DECK_SPREAD` (`value=1.000 frames=55`, retour `value=0.000 frames=54` en imbriqué) et recapture des 15 états Q9 v2 passants. **Tiroir de cache en cartes 2026-12-30 (ADR-020)** : cartes titrées à la forme/face du Deck dans une grille 2 colonnes (face 48×48/67/84, pastille, initiale/suite, titre 2 lignes) en remplacement des rangées ; clic, réordonnancement et glisser hors tiroir adaptés ; `STASH_OK`, `STASH_DRAG_OK`, `INTERACT_OK`, preuve `docs/evidence/stash-cards/`. **Formule de main par défaut 2026-12-30 (ADR-015 amendé)** : six rôles maquette résolus par catégories (FileTools/Filesystem pour Fichiers) avec repli sur les noms usuels, sans doublon ; **ADR-021** : Joker `joker:macro.focus-mode` en septième carte, autorité des macros et Jokers dans l’AppStack (Focus mode/Morning), exécution par étapes ; imbriqué `JOKERS_CAPTURE_OK`, `JOKER_RUN_OK`, `SMOKE_OK`, Q9 v2 15 états passants (`applications` luma 0.0148, `bureau-nu` 0.0091). |

## 4. Windows and workspaces

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Window manager: dwindle / master, tabs, floating, special | `src/wm/wm.js`, `src/render/main.js`, `src/render/settings.js` (Fenêtres) | `crates/gnosix-hyprland`; the rules are projected into Hyprland (Q1) | `SceneEngine` for the target graph; Ω on the scene layout | Hyprland is the compositor authority; the native projects intent into its rules | B, F | — (Hyprland; not a STATUS row) | web → natif (Hyprland) |
| Window ↔ card flights, retile motion | `src/render/view.js` (flights), `src/motion/motion.js` | absent (motion preference only: `motion_preference.rs`) | `spring_step` (analytic); `SceneEngine` targets | flights drawn by gnosix over Hyprland | F | — | web → natif |
| `hyprland.conf` generator (Contrôles) | `src/wm/hyprconf.js`, `src/controls/controls.js`, `src/render/settings.js` (Contrôles, lab) | `gnosix-hyprland` (apply/rollback); no Settings page for the table | — | one table of shortcuts drives the GUI actions and the signed block | — | — | web → natif |
| Typed workspace activation | `src/topology`, `src/render/main.js` | `gnosix-hyprland` activation | — | exact workspace activation through the authenticated scene caller | B, F, S | PROVEN | = |

## 5. Extruded Bar panels and OSD

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Envelope (common or per module) | `src/render/view.js` (envelope), `src/render/settings.js` (Bar › Panneaux) | `crates/gnos-ux-surface/src/envelope.rs`, `product_shared_envelope.rs` | `spring_step`; Ω | the extruded envelope of the Bar, common or per module | — | QUALIFIED | = |
| Session panel | `src/scene/panels.js` (`SESSION`), `src/render/view.js` | `session_panel.rs`, `session_view.rs` | `spring_step` | lock, suspend, log out, reboot, power off through logind; heavy actions held; blockers shown | — | QUALIFIED | = (mockup now has blockers and holding, M2) |
| Quick settings | `src/scene/panels.js` (`QUICK`), `src/render/view.js` | `utilities_panel.rs` (toggles + brightness + volume + status lines Q3), `bar_audio_popout.rs` (audio model/intents), `product_audio*.rs`, `product_network*.rs`, `product_power*.rs`, `product_preferences.rs`, `product_indicator.rs` | — | quick toggles (do not disturb, keep awake, microphone, Wi-Fi, Bluetooth), brightness (backlight, DDC/CI), volume | — | QUALIFIED | Q3 : panneau unique (toggles + lignes réseau/Bluetooth/alimentation + listes Wi-Fi et appareils Bluetooth **cliquables** (5 max ; Wi-Fi : invite de mot de passe Q11 ; Bluetooth : connecter/déconnecter) + luminosité + volume + coupure du son) ouvert au clic sur les icônes d'état ; plus de popouts par statut au survol | web → natif (Q3: panel unfolds on the pressed state; DDC/CI, keep-awake, mic) |
| Dashboard: calendar, media | `src/scene/panels.js`, `src/render/view.js` | `dashboard_panel.rs`, `dashboard_view.rs`, `product_mpris*.rs`, `product_now_playing.rs` | — | calendar and media controls from the Bar's clock | — | QUALIFIED | = |
| Dashboard: resources (CPU, memory, disk) | `src/scene/panels.js` (simulated in the lab, never in the product — M2) | `dashboard_panel.rs` (reads the system) | — | the lab draws simulated resources, never as real; the product omits them | — | QUALIFIED | natif → web (design now in the mockup for the lab) |
| Notification centre | `src/notify/notify.js`, `src/scene/panels.js`, `src/render/view.js` | `notification_centre.rs`, `notification_centre_view.rs`, `product_notification_session.rs` | `diff_scene_lifecycle` (born/terminated notices) | Gnosix is `org.freedesktop.Notifications`, per-application rules, do not disturb | — | PROVEN | = |
| Workspaces manager with live thumbnails | `src/scene/panels.js`, `src/render/view.js` | `product_thumbnails.rs`, `product_workspace_presentation.rs` | — | workspace manager extruded from the Bar; live thumbnails in memory only, never while locked, app deny-list | — | QUALIFIED | = |
| OSD volume | `src/render/view.js` (osd), `src/scene/panels.js` | `bar_osd.rs`, `bar_osd_view.rs`, `product_audio_osd.rs` | `spring_step` | on-screen volume level | B | QUALIFIED | = |
| OSD brightness | `src/render/view.js` (osd) | `bar_osd.rs` | `spring_step` | on-screen brightness level | — | QUALIFIED | = (added to the mockup since) |
| Notification toasts | `src/notify/notify.js`, `src/render/view.js` | `notification_toasts.rs`, `notification_view.rs` | `spring_step`; `diff_scene_lifecycle` | toasts with actions, critical urgency, per-app rules | — | PROVEN | = |
| Dictation bubble | `src/render/dictation.js` | `crates/gnos-ux-gpui/src/dictation_bubble.rs` (DICTATION-UX-02: companion / anchored, placement, stagger) | `spring_step` | the dictation bubble (forms, distance, publisher) | — | — (not a STATUS row; crate tests) | = (the mockup cited the file as absent; it exists — fixed in desk `docs/MAQUETTE.md`) |

## 6. Lock screen

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Lock surface per output (time, date) | `src/render/view.js` (lock) | `crates/gnos-lock`, `gnos-ux-gpui` lock | one surface per output, Ω | a lock surface on each output with time and date | — | QUALIFIED | = |
| Styles: veil / panel / filter | `src/render/settings.js` (Verrouillage), `src/render/view.js` | `gnos-lock` `LockStyle` (config + `LockSetting::Style`), `gnos-lockd` paints veil / panel plaque / filter tint, Settings › Lock › Style du verrou | — | the lock's three paints | — | QUALIFIED | = (Filtre : le flou derrière n'est pas lisible sous ext-session-lock, teinte approchée ; plaque commune Panneau/Filtre) |
| Password entry, errors, attempt policy | `src/render/main.js` (simulated: password, 15 s cooldown after three failures) | `gnos-lock` PAM | — | real authentication is native; the mockup simulates it and never authenticates | — | QUALIFIED | = (simulated in the web) |
| Idle lock | `src/render/main.js` (`idleLock`), `src/render/settings.js` | `gnosix-hyprland` idle lock + settings | — | idle lock with its settings | — | QUALIFIED | = |

## 7. Desktop

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Wallpaper per output, choice | `src/render/main.js` (M1), `src/render/settings.js` (Fond et style) | `desktop_layer.rs`, `settings_pages.rs` (WallpaperAndStyle) | Ω; `SceneEngine` | a wallpaper chosen per output, drawn by gnosix | B, S | QUALIFIED | = (the mockup gained it in M1) |
| Desktop clock, audio visualiser | `src/render/desk-layer.js`, `src/render/settings.js` | `desktop_modules.rs` | `spring_step` for the visualiser; clock is paint | the wallpaper and desktop modules (clock, audio visualiser) on each output | B | QUALIFIED | = (the mockup's visualiser is a paint with no audio source) |
| Desktop dictation element | `src/render/desk-layer.js` / dictation module places (M2) | `desktop_modules.rs` `ModuleKind::Dictation`, `desktop_layer.rs`, `scene_runtime.rs` DICTATION-01 (scene paints it, drag anchor) | `spring_step` | dictation is a module: Deck / Bar / desktop, Deck by default | — | QUALIFIED | = (DICTATION-01) |

## 8. Settings pages

One page list for both is the target. Observed: Agnosix has 20 shell pages
plus 4 lab pages (`src/render/settings.js`: `SET_CATS`, `LAB_PAGES`); the native
`settings_pages.rs` has 20 `PageId`s (with **Avancé** — ADR-001 —; no
**Fenêtres**, **Mouvements**, **Contrôles**) and, since 2026-12-28, six
categories with **Appareils** (Q13). The **Settings** claim in STATUS.md is
QUALIFIED.

| page | web (Agnosix) | native (gnosix) | law / product | Q9 | class | portage |
|---|---|---|---|---|---|---|
| Apparence (Q4: scheme, text scale, reduced motion, then material) | `src/render/settings.js` (M6) | `settings_pages.rs` `Appearance`, `shell_field_paint.rs` (material law), `theme.rs` (Ivory) | product: the fused Appearance page | A, `matiere`, `ivoire` | QUALIFIED (Settings) | web → natif : **matière portée 2026-12-30 (MR !100)** — `edge_light_bp`, `light_pct`/`light_angle_deg`, `grain_bp`, `glass_px`, `blur_radius_px`, `shell_opacity_pct` et le thème Ivory sont rendus par la loi du shader maquette en image mise en cache ; Q9 `matiere` PASS (`mae=0.017362`, `changed=0.041519`, `luma=0.017279`) et Q9 `ivoire` PASS (`mae=0.008965`, `changed=0.042721`, `luma=0.008757`). **Matière sur photo 2026-12-30 (ADR-022)** : la loi matière (flou, teinte, lumière, verre, grain, contour) s’applique aussi à la photo préparée, cache par chemin/taille, creux transparent ; `MATIERE_PHOTO_OK`, `docs/evidence/matiere-photo/`. **Transition de Bar 2026-12-30 (ADR-023)** : les armes du transit sont des membres du champ shell et reçoivent la loi matière (teinte, lumière, verre, grain, contour) avec le cadre ; `bar-travel` `left:bottom` capturé (`docs/evidence/bar-travel/`), tests `bar_travel_members`/cache. Restent : pas de shader GPU, scheme/text scale système ; reduced motion ADR-003 |
| Fond et style | `src/render/settings.js` (M1) | `WallpaperAndStyle` | product: wallpaper and style page | B | QUALIFIED | = |
| Affichage (+ keep/revert, brightness) | `src/render/settings.js` (M6), `src/topology/displays.js` | `settings_pages.rs` `Display`, `gnos-utilities` (`displays.rs`) | `logic of the native display keep/revert` (12 s) | — | QUALIFIED | = |
| Réseau (list) | `src/render/settings.js` (M6) | `Network` | product: the networks in range | — | QUALIFIED | = |
| Bluetooth (paired devices) | M6 | `Bluetooth` | product: paired devices and battery | — | QUALIFIED | = |
| Audio (outputs, mic) | M6 | `Audio` | product: outputs and microphone | — | QUALIFIED | = |
| Alimentation | M6 | `Power` | product: battery, keep awake, idle sleep | — | QUALIFIED | = |
| Mises à jour | M6 (construction, simulated check) | `Updates` | product: "under construction" on both sides | — | QUALIFIED | = |
| Langue et région | M6 (`lang`, `region`, `keyboard`) | `LanguageAndRegion`, `settings_keyboard.rs` | product: shell language (PROVEN); keyboard layout: native GNOSIX-INPUT-02 (full XKB picker, the mockup shows a subset); **Region**: ADR-002 (dates and 24/12 time; stored with the language) | — | PROVEN (Languages) | = (region added by ADR-002, 2026-12-28) |
| Verrou | M6 (partial) | `Lock` | product: lock settings | — | QUALIFIED | = (mockup now has styles, errors, idle) |
| Applications | M6 (default applications per role, Q4) | `Apps` | product: default applications and targets | — | SOURCE-QUALIFIED | web → natif |
| Notifications | `src/render/settings.js` | `Notifications` | product: per-application rules, do not disturb | — | PROVEN | = |
| Bar, Deck, Surfaces, Comportement | M6 | `Bar`, `Deck`, `Surfaces`, `Behaviour` | product: the pages' settings | — | QUALIFIED | = (the mockup's Deck takes the AppStack behaviour; material moved to Appearance) |
| Avancé | M6 | `Advanced` (ADR-001, ADR-005) | product: advanced values — ADR-001 brings the page back (20 pages), ADR-005 re-baselines the ceiling to 105; all 11 native controls landed: Extrusion › material spring (preset + Raideur/Amortissement/Masse) through `in-gnu6-core` `spring_step` on the shared envelope, Matière › Congé (shell-field fillet), Arrondi (rail entries and module tiles, `panel_rail::radius`), Marge autour des cartes and Retrait des cartes du bord (`deck::gap/pad/height`), Cadre › Épaisseur du cadre, Arrondi du cadre and Coins du trou (`ShapePrefs` in `surfaces.json`, `FieldBox`/`ShellBorder` Lamé corners) ; the three extrusion-only render controls stay web-only (ceiling reached at 105) | — | — | web → natif (ADR-001, native complete) |
| Extensions (Modules, Mods) | M6 | `Plugins` | product: modules booted from manifests, mods listed never run | — | SOURCE-QUALIFIED | = |
| À propos (observed services) | M6 (partial: no service is queried) | `About` | product: about page | — | QUALIFIED | = |
| Dictée | M6 | `Dictation` | product: dictation forms, publisher | — | — | web → natif (lab page in the web, shell page in the native) |
| Fenêtres, Mouvements, Contrôles (lab/proposal) | `src/render/settings.js` (lab pages) | `wm_options.rs` / page Fenêtres portée (ADR-006–010) ; `motion_contracts.rs` (ADR-025, registre pur livré 2026-12-30 : 14 contrats, 12 vols, overrides, reduced, retuile) ; page **Mouvements** livrée 2026-12-30 (`PageId::Motion`, 37 contrôles, `SurfacePrefs.motion`/`motion_retile_ms`, Q9 `reglages-mouvements` pass) ; vols natifs `held.card->deck.*`, `desktop.window->deck.stash.card` et `held.card/appstack.card->desktop.window` `, `deck.stash.card->desktop.window` et `held.card->bar.ws` branchés (`deck_flight.rs`, `GNOS_UX_FLIGHT`) + retuilage natif `desktop.layout` sur les cartes du Deck (`GNOS_UX_RETILE`, preuves `docs/evidence/deck-retile/`, `docs/evidence/stash-flight/`) ; autorité pure des raccourcis/bloc signé livrée (`shortcuts.rs`, 9 tests, parité de hash) + persistance `SurfacePrefs.shortcuts` et mutations bornées ; page **Contrôles** livrée 2026-12-30 (`PageId::Controls`, 23 pages / 253 contrôles, kinds `Shortcut`/`TextField`, 9 champs éditables au clavier, harnais `reglages-controles` pass, haut de page aligné (bloc signé, écarts, reçu, filtre), boutique d’écriture/rollback de `hypr/gnosix.conf` + boutons d’écart branchés, « Simuler une retouche » actif, V-008 lieu de dépôt des macros (`MacroPlace`, `place_decides`), V-008 glyphes/couleurs AppStack + alpha des pastilles, V-009 ombres Ivory, Q9 **pass** pleine image 0.0154 / page 0.0155 / nav 0.0106 / rail) | product: the wm options, motion contracts, shortcut table ; ADR-025 : 23 pages / 253 contrôles (22 pages / 160 contrôles livrés), Labo hors shell | `reglages-mouvements` | QUALIFIED (page) | web → natif (Fenêtres et Mouvements portés ; Contrôles à porter ; vols natifs à brancher sur les contrats) |
| Catégorie Appareils (Q13) | M6: `Appareils` (Affichage, Audio, Bluetooth, Alimentation) | categories: Appearance, Connectivity, System, Shell, About | product: category structure | — | QUALIFIED (Settings) | web → natif |
| Comportement de l'AppStack (Deck, Q4) | M6 | `deck` page `appstack_lines` + `SurfacePrefs.appstack` (ADR-004, 2026-12-28) | product: moved into Deck | — | — | web → natif (ADR-004) |

## 9. New surfaces (Q11)

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Polkit prompt | `src/render/main.js` (`openPolkit`, simulated) | absent (external agent) | — | action, requesting application, password; replaces the external agent | — | — | web → natif |
| Screen capture and sharing | `src/render/main.js` (capture zone, share bar, M4) | absent | — | zone / window / output, recording, share indicator, portal xdg request | — | — | web → natif |
| Network prompt | M3 quick settings (password, captive portal) | `utilities_panel.rs` (liste Wi-Fi cliquable, `WifiPassword` → invite « Password for {network} » saisie au clavier, `gnos_network::connect_with_passphrase`), `gnos-network` | — | Wi-Fi password and captive portal, in quick settings | — | — | = (mot de passe ; portail captif simulé côté web seulement) |
| Overview and Alt-Tab | `src/render/main.js` (M4) | absent | — | keyboard selector and overview of workspaces; projected on Hyprland | — | — | web → natif |
| Clipboard | `src/catalog/modules.js` (`home: 'off'`, `labOnly: true`), `src/render/view.js` (panel), `src/scene/panels.js` | absent | `diff_scene_lifecycle` for the history | history, in a panel or module; never offered by the product (lab only) | — | — | web → natif |
| Global launcher | dropped (Q11: the AppStack is the search) | — | — | — | — | — | — |

## 10. Apps, outputs, keyboard, lab

| surface | web (Agnosix) | native (gnosix) | engine law | product law | Q9 | class | portage |
|---|---|---|---|---|---|---|---|
| Bounded apps: Fichiers, Terminal, Éditeur, Galerie | `src/product/*`, `src/render/*-view.js` | native launches the system's apps: `gnosix-application-launch`, `product_launch.rs` | — | the web apps are bounded and virtual; only the window frame, card face and rules port | — | — | web seul (Q2) |
| Account, Licence, Support, portal pages | `src/product/*`, `in.gnu6` (portal) | portal service | — | session and payment belong to the portal | — | — | web seul |
| Lab sample apps | `src/catalog/catalog.js` (lab only) | — | — | faces only | — | — | web seul |
| Second output (simulated) | `src/topology/outputs.js`, `src/render/main.js` | current-session multi-output routing | Ω; `SceneEngine` | outputs in the current session; topology add/remove/reattach | S | PROVEN | = |
| Keyboard regions, focus, names | `src/a11y/a11y.js`, `src/render/settings.js` (opts) | `crates/gnos-ux-surface`, `product_keyboard.rs` | — | keyboard traversal, focus, bounded AT-SPI naming | — | SOURCE-QUALIFIED | web → natif |
| Shortcut table, Super emulation | `src/controls/controls.js`, `src/render/settings.js` (Contrôles, lab) | absent | — | one table of shortcuts; Super emulation is the lab's own | — | — | web → natif |
| Lab panel F6, presets, guides | `src/render/main.js` (`renderSide`, lab) | `component-lab` feature | — | the lab is its own; not ported | — | — | web seul |
| Mobile / touch | out of the mockup (Q7) | — | — | a web-only question, after the port | — | — | — |

## 11. What the Q9 states cover today

The frozen-state format v1 (`gnu6/desk` `docs/scene-states.md`) covers the
desktop, the Bar's rail and modules, the Deck and the windows through three
fixtures: `bureau.json` (default desktop: 5 windows, 2 workspaces, Bar, Deck),
`deux-fenetres.json` (tiling) and `deux-sorties.json` (main + portrait right).

It does **not** yet cover open surfaces (panels, Settings, card sheet, drawer,
AppStack), notifications, toasts, OSD, module layout, or app content. Those
are the Q9 increments the port must add as each surface is ported, and the
pixel-parity proof of a surface rests on them.

## 12. Proposed waves (to validate by the operator)

1. **Settings contracts (no scene):** align the native pages on Q4/Q13 —
   fused Appearance, `Appareils` category, Advanced, region and XKB layout —
   because they are pure contracts (`in-gnu-os-settings-core`) and unblock the
   rest.
2. **Engine wiring:** make `gnos-ux-gpui` use `in-gnu6-core` for scene
   transactions, springs and hierarchy (one crate dependency, the laws stay
   in one place).
3. **Bar / Deck / panels alignment:** replace per-status popouts with the
   single quick-settings panel (Q3), module edit mode and catalogue, card
   forms and stash, dictation bubble.
4. **New surfaces Q11:** polkit prompt, capture and share, overview and
   Alt-Tab, network prompt, clipboard.
5. **Q9 v2:** extend the frozen-state format for open surfaces and toasts,
   then prove pixel parity per surface against the native renderer.
