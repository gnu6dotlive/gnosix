# Réglages — matrice de propriété et dépendances

**Registre :** `AUDIT-PARITE-AGNOSIX.md`, findings **S-002** (concepts répartis),
**S-004** (effet croisé prouvé) et **S-005** (dépendances de contrôles).
**Date :** 2026-12-29.

Un concept a **un seul magasin propriétaire** et **un seul chemin d’écriture**.
Une surface lit ce magasin ; elle ne garde pas une seconde copie du concept.

## 1. Propriété par concept

| concept | magasin propriétaire | écriture | lecteurs / surfaces | page / preuve |
|---|---|---|---|---|
| Modules de la Bar : présence, ordre, zones | profil, `BarPreferenceOverrides.modules` (`BarModuleLayout`) | `write_module_order` (glisser, `bar_keys_move`, menu contextuel, mode édition `+`, Réglages › Bar › Modules) | `reference_bar` (Bar), `bar_drag`/`bar_edit` (édition), Réglages › Bar | Bar · Modules ; `bar_edit`, `bar_menu`, `bar_drag` tests |
| Verrou de disposition de la Bar | `SurfacePrefs.bar_layout_locked` | menu contextuel (ToggleLock), Réglages › Bar | `bar_keys`, `bar_drag`, `bar_menu`, `bar_edit`, Réglages › Bar › Modules | Bar ; S-001 fermé (MR !49) |
| Placement / cession de la Bar (`bar_fit`) | `SurfacePrefs.bar_fit` | Réglages › Surfaces / Bar | `bar_strip`, `bar_travel` | Bar |
| Arrondi des contrôles, rail, menus, overlays | `SurfacePrefs.shape.round_px` (6..12, défaut 10) | Avancé › Matière › Arrondi | `panel_rail::radius_for`, `ProductRadius::control_for`, `ReferenceBar` rail, `bar_menu`, `bar_edit`, `deck_dock`, `settings_view` | Avancé ; test MR !58 (page → rayon → rechargement → défaut) |
| Matière du verre : voile, opacité, teinte, flou | `SurfacePrefs.material` | Avancé › Matière, Surfaces | `product_shell_material`, `product_shell_blur`, `reference_bar` | Avancé / Surfaces |
| Cadre : épaisseur, congé de bord, coins du trou | `SurfacePrefs.shape` (`frame_thickness_px`, `frame_rounding_px`, `joint_fillet_px`, `hole_corner`) | Avancé › Matière / Cadre | `product_bar`, `product_shell_material`, `gnosix-hyprland` | Avancé |
| Marge et retrait des cartes du Deck | `SurfacePrefs.shape.deck_gap_px`, `deck_pad_px` | Avancé › Matière | `deck_dock`, `deck_layout` | Avancé |
| Ressort de la matière (extrusion, menu, panneaux) | `SurfacePrefs.material_spring` (`preset`, `stiffness`, `damping_tenths`, `mass_tenths`) | Avancé › Extrusion | `material_spring_config`, `SharedMotion`, `MenuReveal`, `bar_popout` | Avancé ; test MR !58 |
| Comportement des panneaux (survol, délais, grace, handoff) | `SurfacePrefs.behaviour` | Réglages › Comportement | `popouts`, `bar_travel`, `deck_dock`, `attention` | Comportement |
| Bulle de dictée (forme, distance) | `SurfacePrefs.dictation_bubble`, `dictation_companion_gap_px` | Réglages › Dictée | `dictation_bubble` | Dictée |
| Miniatures de fenêtres (live, période, exclusions) | `SurfacePrefs.thumbnails` | Réglages › Comportement | `product_thumbnails`, `workspaces` | Comportement ; test liste dépendante |
| Onglets du tableau de bord | `SurfacePrefs.dashboard_hidden_tabs` (max 2) | Bar › Tableau de bord | `dashboard_view` | Bar |
| Tuiles Utilities masquées | `SurfacePrefs.hidden_tiles` | Utilities / Surfaces | `utilities` | Surfaces |
| Modules du bureau (horloge, visualiseur) | `SurfacePrefs.desktop_clock`, `clock_scale_pct`, `clock_date`, `clock_seconds`, `desktop_visualiser`, `visualiser_scale_pct` | Réglages › Surfaces / Fond et style | `desktop_layer`, `desktop_modules` | Surfaces |
| AppStack (fermeture au lancement, main, apps ouvertes, masquées) | `SurfacePrefs.appstack` | Deck | `product_appstack`, `product_appstack_view` | Deck |
| Cartes épinglées du Deck | état local `$XDG_STATE_HOME/gnosix/deck.json` (schéma `gnosix.deck.v1`) | Deck (épingler / retirer) | `deck_dock` | Deck |
| Réduction des mouvements | profil `EffectiveProductPreferences.reduced_motion` + portail système (surcharge CLI `--reduced-motion`) | Apparence / portail | `effective_reduced_motion` (tous les ressorts, `MenuReveal`) | Apparence ; ADR-003 |
| Écran de verrouillage (style, voile, horloge, essais) | `gnos-lock::LockConfig` (`lock.json`) | Réglages › Verrouillage + `gnos-lockd` | `gnos-lock`, `gnos-lockd` | Verrouillage |
| Réseau, Bluetooth, Audio, Alimentation, Affichage | fournisseurs temps réel (D-Bus / sysfs) ; aucune copie dans `SurfacePrefs` | actions live (`LiveControl`) | pages de Réglages, OSD | pages live |

## 2. Dépendances de contrôles (S-005)

| contrôle | dépend de | comportement attendu | état |
|---|---|---|---|
| Stiffness / Damping / Mass (Extrusion) | `material_spring.preset` | éditables seulement sur `Regle` (Custom) ; sinon valeurs en lecture seule | testé (MR !58) |
| Liste des applications des miniatures | `thumbnails.live` | masquée quand les miniatures sont coupées | testé (`behaviour_lines`) |
| Réglages › Bar › Modules | `bar_layout_locked` | `bar_writable=false`, reçu `GNOS_UX_SETTINGS_BAR_LOCKED` | testé (MR !49) |
| Distance de la bulle de dictée | `dictation_bubble == 0` (compagnon) | contrôle seulement en mode compagnon ; sinon valeur en lecture seule | testé (MR !59) |
| Rayons des surfaces | `shape.round_px` | une seule valeur (rail, contrôles, menus, overlays) | testé (MR !58) |
| Onglets du tableau de bord | au moins un onglet reste | la 3e case ne se coche pas | testé (`is_valid`) |

## 3. Règles

1. Un concept listé ci-dessus n’a pas de second magasin ; une surface qui a
   besoin d’une valeur la lit par la fonction du tableau (`radius_for`,
   `current`, `product_runtime.preferences()`), jamais par une copie locale.
2. Un contrôle dépendant est grisé ou masqué par la page, et un test hermétique
   le vérifie (MR !58 : ressort custom vs preset nommé).
3. Un changement de réglage prouve sa chaîne **page → rendu → rechargement →
   retour au défaut** : tests MR !58 pour Arrondi et le ressort, MR !60 pour le
   cadre (épaisseur, arrondi, coins du trou), la marge/retrait des cartes, le
   congé, le champ de coque, la page Surfaces (largeur et onglets du tableau
   de bord, OSD, session, horloge, visualiseur, panneau des espaces), la
   matière de la page Apparence (opacités, teinte, flou, masque, coque, opacité
   par surface) et la page Comportement (délais, aim et sa dépendance, appui,
   Deck). Les pages temps réel (réseau, audio, etc.) sont des actions live,
   sans valeur stockée à recharger.
