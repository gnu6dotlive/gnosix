# Q9 v2 — paire `deck-contexte` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-contexte \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active la forme **Selon la place** (`module_form: context`) avec
un seuil de 30 centièmes (`ctx_share_bp: 30`, `ctxShare: 0.3`) : six
éléments de main et cache (5 cartes + la poignée) prennent plus de 30 % de
la bande du Deck, la forme résolue est donc le menu.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.011729** | **0.029105** | **0.011478** | **pass** |
| rail gauche 60×1042 | **0.007193** | **0.028679** | **0.007153** | **pass** |

- `deck::look_for_context(prefs, crowd, band)` calcule la forme résolue comme
  la maquette (`crowd × (carte + écart) > bande × ctx_share`) ; le rendu et
  la géométrie lisent le look résolu stocké dans `SceneHost`.
- Tests unitaires : `module_forms_menu_and_context_choose_the_token_row`
  (5 cartes → menu, 2 cartes → jetons, seuil 30 %).

**Limite :** même fiche texte que `deck-menu` ; le seuil est relu à chaque
frame depuis `surfaces.json`.

**Non-régression :** les autres états Q9 v2 restent passants.
