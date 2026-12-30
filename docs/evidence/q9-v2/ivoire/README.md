# Q9 v2 — paire `ivoire` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state ivoire \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active le thème clair « Ivory » (`tint: ivory` dans
`surfaces.json` côté natif via `GNOS_NESTED_SURFACES_JSON`, `matTint: ivory`
côté maquette) avec les autres préférences matérielles par défaut.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.008965** | **0.042721** | **0.008757** | **pass** |
| rail gauche 60×1042 | **0.008191** | **0.026536** | **0.008176** | **pass** |

Ce qui a été implémenté pour cette paire :

- `theme.rs` porte les deux thèmes de `gnos6/desk/src/render/tokens.js`
  (`TOKENS` sombre, `IVORY` clair) : `theme::rgba` remplace l’import GPUI et
  résout chaque couleur token (BG, surface, surface-2, well, encres,
  primaire, alertes, ombres umber…) vers le thème actif, en préservant
  l’alpha ; les faces de cartes restent ivoire `#f7f3ed` et leur encre
  `#111418` dans les deux thèmes, comme dans `TOKENS.ivory` ;
- `SceneHost::render` et le calque bureau posent le thème depuis
  `surface_prefs.material.tint == Tint::Ivory` avant de construire les
  éléments ; `Tint::Ivory.palette()` est aligné sur `surface #f4efe6` /
  `surface-2 #e4ddd0`, `Tint::Slate` sur `surface-slate #0d1218` ;
- le fond de bureau par défaut et la matière du shell prennent la palette
  `lueur` claire de la maquette (`wp-1..6` clairs, trame
  `rgba(60,48,30,.08)`), l’encre du thème (`#1b1a20`) et la teinte
  `surface` claire ; le cache d’image matérielle et le cache du fond
  bureau incluent le thème ;
- capture supplémentaire `settings-ivoire.png` : le panneau Réglages natif
  en thème Ivory (navigation, carte de page `surface-2`, contrôles et
  curseurs) pour vérifier que les surfaces hors bureau suivent le thème.

**Limites documentées :** les couleurs hors tokens (icônes d’applications,
faces ivoire des cartes, tuiles sombres) restent celles de la maquette ;
l’alpha des ombres reste celui du token natif ; le tableau de bord et les
autres surfaces restent à couvrir par des paires Q9 dédiées si leur rendu
change.

**Non-régression :** voir `../matiere/README.md` (les six états Q9 v2
passent avec le même binaire ; `bureau-nu` luma 0.016678, `bar-menu`
0.016737, `bar-edition` 0.016590, `utilities` 0.017128, `reglages`
0.017572, `applications` 0.017054).
