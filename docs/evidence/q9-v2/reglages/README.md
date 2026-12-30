# Q9 v2 — paire `reglages` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state reglages \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre Réglages depuis le jeton Settings du Deck (arrêt
`GNOS_INTERACT_STOP=reglages`, capture `09-settings.png`, pointeur écarté)
et la maquette clique `.deck [data-entity="card.main.module.settings"]` puis
l’entrée Apparence de la navigation. L’état web reçoit `reducedMotion:
system`, l’unique choix effectif du shell imbriqué sans autorité de profil.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.018327** | **0.065850** | **0.017719** | **pass** |
| rail gauche 60×1042 | **0.012828** | **0.046657** | **0.011288** | **pass** |
| page Apparence 388×736 | **0.011949** | **0.073814** | **0.012016** | **pass** |
| nav + panneau 846×765 (x60,y185) | **0.010861** | **0.058854** | **0.010257** | **pass** |

Ce qui a été aligné pour cette paire :

- Réglages devient le panneau flottant Agnosix : nav deux colonnes (398 px,
  colonnes 191 px, catégories et icônes Tabler, en-tête « Settings » + croix),
  carte de page arrondie 10 px (`surface-2`), sans hull de shell ; sur un
  output étroit la nav passe à une colonne et la page garde 160 px minimum ;
- la page Apparence reprend les sections et contrôles de la maquette :
  Reduced motion (segmenté), note, The matter (Tint Graphite / Product slate /
  Ivory, Opacity 0.84, Wallpaper blur 22 px, Edge light 0.36), The material
  (Light 0, Light direction 315°, Grain 0, Glass 0 px) avec pistes à crans,
  curseurs et valeurs ; la page défile dans sa carte ;
- le panneau reçoit le fond de matière du champ (`settings_slab`, 84 %
  `surface` #191d22) derrière le Deck et sous la carte, la largeur de la
  rainure (rail → 10 px du bord droit, `panel.y - 14` → 10 px du bas) ;
- le Deck prend le style de la maquette : cartes 48×67 ivoire `#f7f3ed`
  (rayon 5, bord 1 px `#a1a6ad`, ombre 0 3 10, pastille 24 px à 22 px, nom
  11 px à 50 px), modules en jetons ronds 32×32 alignés au bas de la rangée,
  poignée de cache 32×67, écart 10 px, rangée centrée avec la réserve de
  poignée (`HANDLE_RESERVE = 42`) ;
- nouvelles préférences de matière persistées dans `SurfacePrefs`
  (`blur_radius_px`, `edge_light_bp`, `light_pct`, `light_angle_deg`,
  `grain_bp`, `glass_px`) et `Tint::Ivory` ; les curseurs règlent la valeur
  par pas (clic gauche/droite) et les segments choisissent l’option exacte.
  Les champs lumière/grain/verre sont stockés et affichés ; leur rendu
  matériel (WebGL/verre) reste une limite connue, de même que le thème clair
  complet d’Ivory.

**Écarts résiduels documentés :** la nav web expose en plus les pages labo
Mouvements, Contrôles et Lab (absentes du natif, S-006) ; la maquette laisse
son indice Reduced motion en français (« Always : les vols… ») alors que le
natif le traduit ; le contenu des cartes du Deck diffère (main installée
contre fixture simulée + carte macro), seuil pleine image tenu.

**Non-régression (même binaire, après le restyle du Deck) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `bureau-nu` | 0.016965 | 0.039965 | 0.016768 | 0.010153 | 0.008597 |
| `bar-menu` | 0.017169 | 0.041813 | 0.016961 | 0.010669 | 0.009101 |
| `bar-edition` | 0.016989 | 0.041009 | 0.016793 | 0.011418 | 0.009858 |
| `utilities` | 0.017523 | 0.042582 | 0.017331 | 0.010504 | 0.008928 |

Le harnais complet `tools/nested-interact.sh` (Réglages › Fenêtres, cadre,
règles, cache, glisser-déposer) rend `INTERACT_OK`.
