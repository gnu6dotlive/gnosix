# Q9 v2 — fond `lueur` exact et capture stabilisée (2026-12-29)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --scene <gnos-ux-scene> --out <abs-out>
```

Deux changements mesurés sur la même scène 916×1042 :

1. **Fond de bureau natif** : `agnosix_wallpaper_image` rastérise la formule
   CSS `lueur` de la maquette (`radial-gradient(60% 70% at 18% 30%, …)`,
   `radial-gradient(50% 60% at 80% 70%, …)`,
   `radial-gradient(40% 40% at 55% 20%, …)`, `linear-gradient(160deg, …)`,
   trame `22×26` à `rgba(0,0,0,.18)`), en BGRA dans un `RenderImage` mis en
   cache par taille. Les échantillons de fond sont à ±1 niveau de la
   maquette (test `the_default_ground_matches_the_mockup_pools_and_dot_weave`).
2. **Capture stabilisée** : `tools/nested-smoke.sh` attend 1,2 s après
   l'apparition de la couche avant `grim` ; auparavant la capture tombait
   pendant le fondu d'entrée (fond à ~63 % de sa luminosité finale).

**Résultats pleine image :**

| état | mae | changed | luma | verdict |
|---|---|---|---|---|
| avant (horloge élargie, fond linéaire, capture immédiate) | 0.0843 | 0.7838 | 0.0894 | fail |
| fond exact seul, capture immédiate | 0.0922 | 0.9945 | 0.0969 | fail |
| **fond exact + capture stabilisée** | **0.0256** | **0.1357** | 0.0257 | **fail** (luma) |

Seuils : `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02`.
Le rail seul reste `mae=0.0486`, `changed=0.9639`, `luma=0.0504`.

Le fond est désormais fidèle (±1 niveau) ; le `luma` résiduel vient de la
composition différente en bas de capture (cartes d'applications installées
vs main d'exemple de la maquette, modules de Bar) et de l'horloge 12 h
contre la maquette en-GB 24 h. **C-001 reste ouvert.**
