# Q9 v2 — paire `reglages-advanced` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state reglages-advanced \
  --scene /mnt/sandbox/builds/cargo/release/gnos-ux-scene --out <abs-out>
```

Le natif ouvre Réglages et la page **Advanced** (`GNOS_INTERACT_STOP=reglages-advanced`,
capture `09g-settings-advanced.png`) ; la maquette ouvre la page `advanced`.
La paire injecte dans l’état isolé les préférences de la fixture
`bureau.json` (`shape` 24/8/6/10/18, ressort `souple`, `pousse`/`porte`/
`webgl`) via `GNOS_NESTED_SURFACES_JSON`.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019735** | **0.063905** | **0.019257** | **pass** |
| rail gauche 60×1042 | **0.007533** | **0.029127** | **0.007496** | **pass** |
| page Réglages 388×736 | **0.013617** | **0.070516** | **0.013703** | **pass** |
| nav + panneau 846×765 | **0.010760** | **0.056399** | **0.010158** | **pass** |

**Ce qui a été porté :**

- **Page Avancé conforme à la maquette** : groupes `The matter`,
  `Extrusion`, `The frame` ; 9 curseurs (`Fillet`, `Round`, `Margin around
  the cards`, `Cards’ inset from the edge`, `Stiffness`, `Damping`, `Mass`,
  `Frame thickness`, `Frame rounding`) avec valeurs, fractions et aides de
  la maquette ; 5 segments (`Extrusion style` Push/Stem/Sheet, `The content`
  Carried/Uncovered, `Matter spring` Crisp/Supple/Brisk/Heavy/Custom,
  `Hole corners` Circular/Continuous, `Material rendering` WebGL/SVG).
- **Dépendance S-005** : quand le ressort n’est pas `Custom`, les curseurs
  Stiffness/Damping/Mass restent affichés avec les valeurs du preset
  (380 / 31.2 / 1 pour Supple) et sont grisés/inertes (`disabled`).
- **Champs persistés ajoutés** : `extrude_style`, `extrude_content`,
  `matter_render` dans `SurfacePrefs` (validés, sérialisés, relus) et
  `SurfaceSetting`/`LiveControl::SurfaceChoice` associés ; `MaterialSpring::label`
  aligné sur `Supple`/`Brisk`.
- **Layout** : la page Avancé utilise le layout à lignes flex de la maquette
  (`layout_deck`), avec largeur des segments mesurée en Space Grotesk Medium
  12,5 px (avances par glyphe mesurées dans la maquette) pour que les aides
  se replient aux mêmes largeurs (170 / 181,8 px) et aux mêmes hauteurs.
- **Budget SUR-012** : ADR-031, plafond **272 contrôles** (+3 sur Avancé).
- Tests : `the_advanced_page_offers_the_material_spring_and_dims_preset_values`,
  `settings_pages_name_the_advanced_page_and_its_controls`,
  `the_round_setting_reaches_the_page_the_render_radius_and_survives_a_reload`,
  `the_frame_and_deck_settings_reach_the_render_values_and_survive_a_reload`,
  `the_bar_and_extrusion_preferences_keep_the_mockups_defaults_and_bounds`.

**Limites documentées :**

- Les champs `extrude_style`, `extrude_content`, `matter_render` sont
  persistés et édités ; leur consommation par le moteur d’extrusion et le
  rendu de matière (WebGL/SVG) reste à brancher. Les champs `shape` et
  `material_spring` sont déjà consommés par le shell.
- Les valeurs par défaut natives de `ShapePrefs` restent les constantes
  ADR-001 (30/10/10/25) ; la paire Q9 synchronise les préférences sur la
  fixture de la maquette pour comparer le rendu de la page à valeurs égales.
