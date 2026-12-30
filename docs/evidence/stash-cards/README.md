# Tiroir de cache en cartes (V-006, ADR-020) — capture imbriquée (2026-12-30)

**Commande :**

```bash
GNOS_INTERACT_SIZE=916x1042 tools/nested-interact.sh <gnos-ux-scene>
```

Le scénario complet range deux `weston-terminal` dans `special:stash`, ouvre
le tiroir par la poignée, vérifie les deux cartes titrées
(`GNOS_UX_STASH_DRAWER state=open count=2 … cards=[{0 …};{1 …}]`), capture
`14b-stash-drawer.png`, glisse la carte 0 sur la carte 1 (réordonnancement
`state=reorder from=0 to=1`, capture `14c-stash-reordered.png`), restaure la
carte 0, puis vérifie le glisser d’une carte hors du tiroir.

- `14b-stash-drawer.png` : une carte, face ivoire 48×67 à coins initiale/suite,
  pastille colorée, titre sous la carte (tiroir soudé au Deck par le champ).
- `14c-stash-reordered.png` : deux cartes côte à côte dans la grille de 200 px,
  titres visibles (`/tmp - fish`, `~/Projects/.w…`), ordre inversé après le
  glisser.
- `scene-receipts.log` : reçus `GNOS_UX_STASH` / `GNOS_UX_STASH_DRAWER`
  (format `cards=[…]`) et sorties `STASH_OK`, `STASH_DRAG_OK`, `INTERACT_OK`.

**Tests** : `product_stash` (`the_drawer_keeps_stash_order_and_restores_one_entry`
couvre la grille 2 colonnes, le repli sur une deuxième ligne, la largeur une
colonne, les cibles de glisser et les hauteurs de face 48/67/84 px par forme).
Suite `gnos-ux-gpui --lib --features component-lab` : **1110 passés, 1 ignoré**.
