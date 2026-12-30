# Q9 v2 — paire `matiere` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state matiere \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état pose les préférences matérielles stockées dans le config isolé du
harnais via `GNOS_NESTED_SURFACES_JSON` (préférence `material` de
`surfaces.json`) et les mêmes valeurs côté maquette dans `state.json` :

| préférence native | valeur | clé maquette | valeur |
|---|---|---|---|
| `shell_opacity_pct` | 70 | `matOpacity` | 0.70 |
| `blur_radius_px` | 12 | `matBlur` | 12 |
| `edge_light_bp` | 80 | `edgeLight` | 0.80 |
| `light_pct` | 60 | `matLight` | 0.60 |
| `light_angle_deg` | 45 | `matLightAngle` | 45 |
| `grain_bp` | 6 | `matGrain` | 0.06 |
| `glass_px` | 12 | `matGlass` | 12 |
| `tint: neutral` | Graphite | `matTint: graphite` | Graphite |

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.017362** | **0.041519** | **0.017279** | **pass** |
| rail gauche 60×1042 | **0.007271** | **0.029367** | **0.007220** | **pass** |

Ce qui a été implémenté pour cette paire :

- `shell_field_paint.rs` porte la loi du shader de la maquette
  (`gnu6/desk/src/render/matter-gl.js` et `material-law.js`) en Rust : fond
  `lueur` analytique (pools radiaux, rampe 160°, trame de points), saturation
  1.2, teinte `surface` à l’opacité `shell_opacity_pct`, lumière de bord
  `light_pct` × direction `light_angle_deg` sur 8 px, verre `glass_px` sur
  18 px (normale du champ de distance signé), grain PCG par pixel
  `grain_bp`, ligne de contour 1 px dans l’encre du thème à
  `edge_light_bp × 22 %`, couverture et ligne anti-aliasées par le champ
  `ShellField` ;
- l’image matérielle est calculée une fois par forme et par jeu de
  préférences (`ShellFieldCache::material_image`, BGRA droit pour l’atlas
  GPUI, pré-multiplication annulée), puis peinte par `paint_image` ; le trou
  reste transparent pour laisser le calque bureau afficher le fond ;
- le chemin de repli (fond photo ou transition de Bar) garde le remplissage
  par chemin et applique au moins la ligne de contour `edge_light_bp` et
  l’encre du thème ;
- tests unitaires : transparence du trou/opacité du shell, formule de la
  ligne de contour et encre, direction de la lumière, déplacement du verre
  limité à la bordure, grain déterministe borné par la préférence.

**Limites documentées :** le chemin de repli hors champ (wallpaper photo,
transition de Bar) n’applique pas lumière/grain/verre ; les cartes du Deck
restent celles de la machine réelle contre la fixture de la maquette ;
l’image est calculée à la résolution logique de sortie (mise en cache, pas
de shader GPU).

**Non-régression (même binaire) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `bureau-nu` | 0.016739 | 0.037554 | 0.016678 | 0.007218 | 0.007179 |
| `bar-menu` | 0.016796 | 0.039863 | 0.016737 | 0.007787 | 0.007729 |
| `bar-edition` | 0.016653 | 0.038514 | 0.016590 | 0.008512 | 0.008401 |
| `utilities` | 0.017145 | 0.040838 | 0.017128 | 0.007655 | 0.007601 |
| `reglages` | 0.018042 | 0.064045 | 0.017572 | 0.009979 | 0.009955 |
| `applications` | 0.017562 | 0.053271 | 0.017054 | 0.009991 | 0.009966 |

Le harnais complet `tools/nested-interact.sh` rend `INTERACT_OK`.
