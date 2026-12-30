# V-009 / ADR-026 — voie shader GPU optionnelle de la matière (2026-12-30)

Capacité explicite : `GNOSIX_MATERIAL_GPU=1` (jamais par défaut ; l’image CPU
en cache reste la référence et le repli). `shell_field_paint/material_gpu.rs`
porte un compute shader wgpu/WGSL (`material_gpu.wgsl`) qui applique la même
loi matière que `material_pixel` (lueur, teinte/opacité, lumière de bord
directionnelle, verre, grain PCG, contour `edge_light × 22 %`, photo lissée),
avec les mêmes conversions premultiplié → BGRA. La géométrie (distance signée
et normale au bord) est préparée par le CPU et envoyée en storage buffer ;
toute absence d’adaptateur ou erreur rend `state=fallback` et le CPU peint.

**Commandes :**

```bash
GNOSIX_MATERIAL_GPU=1 python3 tools/q9_v2_capture.py --state matiere --scene <gnos-ux-scene> --out <out>
GNOSIX_MATERIAL_GPU=1 python3 tools/q9_v2_capture.py --state ivoire  --scene <gnos-ux-scene> --out <out>
```

**Reçus :** `GNOS_UX_MATERIAL_GPU state=used path=shader` (2 fois par
capture) dans `matiere/native-run/.../logs/scene.out` ; `receipts.log`.

**Résultats Q9 (seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02`) :**

| état | mae | changed | luma | verdict |
|---|---|---|---|---|
| `matiere` (GPU) | **0.009920** | **0.031096** | **0.009650** | **pass** |
| `ivoire` (GPU) | **0.006972** | **0.029511** | **0.006621** | **pass** |

**Tests :** `gpu_material_matches_the_cpu_law_or_falls_back` (compare image
GPU et CPU pixel par pixel : écart max ≤ 4/255, moyenne ≤ 0,6/255 ; repli
documenté si aucun adaptateur) et
`gpu_material_is_explicit_opt_in_never_the_default` (`enabled_value(None)` =
faux, seuls `1`/`true`/`on` activent). Le défaut sans variable reste l’image
CPU (chemin inchangé, cache clé `gpu=false`).
