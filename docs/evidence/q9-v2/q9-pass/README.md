# Q9 v2 — paire `bureau-nu` 916×1042 passante (2026-12-29)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --scene <gnos-ux-scene> --out <abs-out>
```

La capture native est ramenée à la taille de référence 916×1042 : la fenêtre
hôte du Hyprland imbriqué (classe `aquamarine`) est redimensionnée par
`hl.dsp.window.resize` avant que la scène se stabilise. `LC_TIME=en_GB.UTF-8`
aligne la région native sur la langue `en` de l’état figé (24 h, date
« Tuesday 29 December »). La capture attend ensuite 1,2 s avant `grim`.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.020046** | **0.052008** | **0.019857** | **pass** |
| rail gauche 60×1042 | **0.010233** | **0.043426** | **0.008677** | **pass** |

**Écarts résiduels :** la composition de la main (applications installées
vs fixtures de la maquette), le badge de notification simulé côté maquette,
et la quantization des dégradés du fond (écart ±1 niveau). Les fonds, la
matière du shell, la géométrie de la Bar Agnosix et l’horloge sont alignés
(voir `docs/workstreams/AUDIT-PARITE-AGNOSIX.md`, V-007 et C-001).
