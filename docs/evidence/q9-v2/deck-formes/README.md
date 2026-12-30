# Q9 v2 — paire `deck-formes` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-formes \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active côté natif (`GNOS_NESTED_SURFACES_JSON`, `deck_look`) et côté
maquette (`prefs`) la forme tarot (`cardForm: tarot`), la face sombre
(`cardFace: dark`), la taille 48 px, la composition en rangée
(`composition: row`) et les modules en cartes (`moduleForm: cards`).

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.008559** | **0.039879** | **0.008092** | **pass** |
| rail gauche 60×1042 | **0.007478** | **0.028503** | **0.007440** | **pass** |

Ce qui a été implémenté pour cette paire :

- `surface_prefs.rs` ajoute `DeckLookPrefs` (`CardForm` tuile/carte/tarot,
  `CardFace` ivoire/sombre, `DeckComposition` rangée/éventail, `ModuleForm`
  jetons/cartes, taille 36–72 px, arc/rotation/élévation de l’éventail,
  échelle des modules, languette de nom et sa hauteur) avec bornes et
  validation JSON ;
- `deck.rs` en dérive `DeckLook` (dimensions `cardDims` de la maquette :
  tuile `s×s`, carte `s×round(1.4s)`, tarot `s×round(1.75s)` ; jeton module
  `round(min(s, h)×scale)` plancher 32 px ; modules cartes à la taille de la
  carte) et paramètre `deck_width_spaced_with_look`,
  `deck_layout_spaced_with_look` et `deck_shape_spaced_with_look` ; la
  géométrie du Deck (hauteur, poignée de cache, drag, vague, champ de coque)
  lit le look courant ;
- `deck_dock.rs` peint les trois formes : coins 12 px pour la tuile, 5 px
  sinon ; face sombre `#252b31` / bord `#454c54` / encre `#f7f3ed` / rouge
  `#ffb4ab` hors tuile ; tuile sans nom ni coins, pastille transparente à
  64 % avec l’icône à 70 % ; carte à jouer et tarot avec pastille colorée
  52 %, initiale et couleur (♦ Internet, ♠ Développement/Jeux, ♥ Média,
  ♣ Système/Bureau/Utilitaires) dérivées des catégories de l’entrée ;
  nom du tarot en capitales 8 px sous un filet ; modules en cartes 48×84 en
  mode tarot avec leur nom (Dictation, Settings, Applications) et icône
  Tabler `apps` pour l’AppStack ;
- tests unitaires : mapping des formes/tailles/modules, disposition des
  modules cartes, suits par catégories, rotation/élévation de l’éventail
  et hauteur de languette.

**Limites documentées :** la fixture web de référence porte 7 cartes
(6 applications + Focus mode) contre les 5 applications réelles de la
fixture native, et les noms échantillons diffèrent (`Files`, `Terminal`, …) ;
la paire mesure donc aussi cet écart de composition connu (V-006/V-008).
La face tenue (glisser) garde encore son fantôme générique.

**Non-régression (même binaire) :** voir `../deck-tuiles/README.md` et
`../deck-eventail/README.md` ; les huit états Q9 v2 antérieurs passent.
