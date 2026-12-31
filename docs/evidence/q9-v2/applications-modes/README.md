# Q9 v2 — paire `applications-modes` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state applications-modes \
  --scene /mnt/sandbox/builds/cargo/release/gnos-ux-scene --out <abs-out>
```

Le natif ouvre l’AppStack, focalise le champ, tape `@` via
`ydotool` (`GNOS_UX_APPSTACK state=proposal ... intent=proposing`) et capture
`08d-appstack-modes.png`. La maquette ouvre l’AppStack, tape `@` dans
`.asfield input` et attend que `.asprop` soit visible.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.013155** | **0.036467** | **0.012937** | **pass** |
| rail gauche 60×1042 | **0.007387** | **0.029143** | **0.007348** | **pass** |

**Correction portée (APPSTACK-UX-02 / 01C) :**

- Pendant la proposition (`@`), la proposition est **tout le corps du
  panneau** : la grille et le rail sont masqués (`tiles=[]`, `rail=None`) et
  l’enveloppe épouse la feuille au lieu de garder la grille 6 colonnes
  (646×906 px → **316×416 px** sur la sortie 916×1042, comme la maquette).
  Largeur = `SEARCH_MIN` 288 + 2×14 px de marge ; hauteur = 2×14 + 32 + 6 +
  40 + 6 + (9×32 + 8×2) = 416 px. `SEARCH_MIN` passe de 280 à 288 px pour la
  largeur mesurée du champ de la maquette.
- Les lignes de modes remplissent la colonne du contenu sans encadré
  intermédiaire (plus de feuille 12 px ni de `MODE_PAD` 6 px), espacées de
  2 px, hauteur 32 px, largeur pleine (288 px).
- Le mode par défaut **Name** n’affiche plus ni `@n` ni `default` : seul le
  libellé est peint, les autres modes portent `@c`, `@k`, … (`mode_shortcut`).
- Tests : `typing_at_proposes_the_modes_and_hugs_the_sheet`,
  `the_proposal_replaces_the_grid_while_it_stands`,
  `the_proposal_panel_hugs_the_sheet_and_restores_the_grid`,
  `only_non_default_modes_show_their_at_shortcut` (suite `gnos-ux-gpui`
  1203 passés, 1 ignoré).

**Limite :** aucune ; la proposition est peinte et mesurée comme la maquette.
