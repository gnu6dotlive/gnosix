# Q9 v2 — paire `deck-hover` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-hover \
  --scene /mnt/sandbox/builds/cargo/release/gnos-ux-scene --out <abs-out>
```

Le natif déplace le pointeur sur une carte du Deck (`GNOS_UX_DECK_HOVER`),
vérifie la vague (`GNOS_UX_DECK_WAVE state=settled amount=1.000 hovered=…`)
et capture `01i-deck-hover.png`. La paire utilise `--reduced-motion` côté
natif comme la maquette (`reducedMotion: always`) et `sheet_dwell_ms = 2000`
dans les préférences isolées : la fiche de carte native (DECK-01D, 450 ms)
n’a pas d’équivalent maquette et n’entre pas dans la capture.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.020034** | **0.048674** | **0.019620** | **pass** |
| rail gauche 60×1042 | **0.007442** | **0.029159** | **0.007404** | **pass** |

**Ce qui est vérifié :** la vague du Deck (montée à `amount=1.000`, carte
survolée à `scale=1.500`, voisines 1.328 / 1.048) et la languette de nom
(`shape.tab`, hauteur 26 px) sont bien présentes et passent la comparaison
avec la maquette.

**Limites documentées :**

- Les cartes natives par défaut sont les applications installées
  (`GParted`, `Ghostty`, `Micro`, …) tandis que la fixture de la maquette
  montre ses exemples (`Files`, `Terminal`, `Editor`, …) : la comparaison
  porte sur la géométrie de la vague et de la languette, pas sur l’identité
  des applications. Le luma est proche du seuil pour cette raison.
- La fiche au survol (DECK-01D, `sheet_dwell_ms`) est un comportement natif
  propre, absent de la maquette actuelle ; elle est neutralisée par la
  préférence dans cette paire et reste à arbitrer côté maquette/produit.
