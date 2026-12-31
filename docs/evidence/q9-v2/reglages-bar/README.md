# Q9 v2 — paire `reglages-bar` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state reglages-bar \
  --scene /mnt/sandbox/builds/cargo/release/gnos-ux-scene --out <abs-out>
```

Le natif ouvre Réglages depuis le module Settings du Deck, navigue vers la
page **Bar** (`GNOS_INTERACT_STOP=reglages-bar`, capture `09f-settings-bar.png`).
La maquette ouvre Réglages et la page `bar` (`[data-page="bar"]`).

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.016704** | **0.059244** | **0.016091** | **pass** |
| rail gauche 60×1042 | **0.007497** | **0.029095** | **0.007460** | **pass** |
| page Réglages 388×736 | **0.017355** | **0.071556** | **0.017598** | **pass** |
| nav + panneau 846×765 | **0.012405** | **0.056911** | **0.011881** | **pass** |

**Ce qui a été porté :**

- **Groupe Modules** : les 11 modules de la maquette dans son ordre
  (`Workspaces`, `Active window`, `Tray`, `Clock`, `Quick settings`,
  `Notifications`, `Clipboard`, `Session`, `Dictation`, `Settings`,
  `Applications`) avec, sur deux lignes, le segment de place
  `Bar`/`Deck`/`Off`, le segment de zone `Start`/`Centre`/`End`, les flèches
  haut/bas et l’aide « Always there: it moves, it is never taken off. » sur
  les modules requis. Les lignes suivent la géométrie mesurée de la maquette
  (pitch 72 px, ligne de modules sans aide 70 px, avec aide 88 px, segments
  146/172 px, débordement des flèches clippé comme dans la maquette).
- **17 contrôles SurfacePrefs** : `Spread`, `Bar side`, `Bar thickness`
  (curseur 40–72 px), `Display` (`On hover`/`Always`), `Reserve its space`,
  `Delay before hiding` (0–2000 ms), `Module panels` (`One envelope`/`One per
  module`), `Open a panel`, `Hover delay` (0–800 ms), `Panels snap to the
  corner`, `Snap distance` (0–120 px), `Panel glide`, `Modules as bumps`,
  `Direct manipulation`, `Budding modules`, `Drops`, `Cube animation`
  (`Lid`/`Spin`/`None`). Les dépendances désactivent les curseurs (halo,
  snap, survol) et les options requises/indisponibles grisent `Off`/`Deck`.
- **Persistance** : `SurfacePrefs.bar` (`BarPrefs`, enums
  `BarSpread`/`BarRevealMode`/`BarPanelsMode`/`BarPanelOpenMode`/`LogoAnim`),
  bornes validées, round-trip `surfaces.json` testé.
- **Actions de modules** : `ModulePlace`, `ModuleZone` et `ModuleOrder`
  écrivent la disposition `BarModuleLayout` du profil ; `DeckModulePin`/
  `DeckModuleOrder` restent l’ordre du Deck ; `LiveControl::BarSide` passe
  par le profil. Le verrou de disposition ferme toujours ces éditions.
- **Budget SUR-012** : ADR-031, plafond **272 contrôles** (Bar +17, Avancé
  +3, ancienne Bar −1), test du ratchet ajusté.
- Tests : `the_bar_page_ports_the_mockups_modules_group_and_controls`,
  `module_place_and_zone_actions_edit_the_profile_layout_directly`,
  `the_bar_and_extrusion_preferences_keep_the_mockups_defaults_and_bounds`.

**Limites documentées :**

- Les champs `SurfacePrefs.bar` sont persistés et affichés ; leur
  consommation complète par le rendu de la Bar (épaisseur, révélation,
  délai, panneaux, snap, glide, bosses, manipulation directe, bourgeons,
  gouttes, animation du cube) reste à brancher côté shell. `Bar side` est
  câblé au profil (`LiveControl::BarSide`).
- Le placement `Deck` d’un module de Bar arbitraire n’a pas de porteur
  natif : l’option est rendue mais `ModulePlace(_, 1)` renvoie `None` sans
  mentir ; `Clipboard` (labo, sans module natif) s’affiche en `Off` avec
  zone/flèches inactives.
