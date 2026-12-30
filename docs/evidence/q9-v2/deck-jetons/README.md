# Q9 v2 — paire `deck-jetons` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-jetons \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active **Selon la place** avec un seuil de 80 centièmes
(`ctx_share_bp: 80`) : la main et la cache restent sous le seuil, la forme
résolue est **Jetons** ; `tok_stack: true` (jetons serrés au repos) et
`deck_groups: groove` (un sillon entre la main et les modules).

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019444** | **0.042848** | **0.019270** | **pass** |
| rail gauche 60×1042 | **0.007187** | **0.028423** | **0.007147** | **pass** |

- Jetons voisins : écart `−0,42 × jeton` au repos, `0,75 × écart` quand une
  surface est ouverte (Settings, AppStack), le `modSpread` de la maquette ;
  le jeton du dessus gagne le clic.
- Sillon : les deux écarts autour du séparateur main/modules passent à
  `(1,3 × congé + 2 × 6 − 1) / 2` ; `DeckLook` en dérive le look courant.
- Tests : `token_stacking_and_group_gaps_follow_the_look`.

**Limites :** la dispersion ne suit pas encore la proximité du pointeur ou
du clavier (seules les surfaces ouvertes l’arment) ; le sillon n’élargit pas
le bord de la cache.

**Non-régression :** les autres états Q9 v2 restent passants.
