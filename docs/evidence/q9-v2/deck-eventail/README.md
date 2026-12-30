# Q9 v2 — paire `deck-eventail` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-eventail \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active la composition en éventail (`composition: fan`, arc 0,6,
rotation 9°, élévation 12 px) avec la forme carte à jouer 48×67 et la
face ivoire.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.018254** | **0.038476** | **0.018172** | **pass** |
| rail gauche 60×1042 | **0.007452** | **0.028551** | **0.007413** | **pass** |

Ce qui a été implémenté pour cette paire :

- `deck/wave.rs` calcule pour la main éventail la rotation
  `fan_rot × arc × t` (radians, signe de la maquette : carte de gauche
  anti-horaire, de droite horaire), l’élévation `fan_lift × arc × (1 − t²)`
  et expose `DeckShape.rotations` ; les modules et le cache restent droits ;
  les bornes de la forme englobent les coins tournés ;
- GPUI n’offre pas de rotation de boîte : `deck_dock.rs` peint les faces,
  bords, ombres et pastilles tournés des cartes de l’éventail dans un
  `canvas` (`PathBuilder` de rectangles arrondis tournés) sous les libellés
  et icônes, alignés sur le centre de chaque carte ; le chemin DOM existant
  reste utilisé pour la rangée et les modules ;
- la largeur, la vague (portée et levée paramétrées par la taille de carte)
  et les tests de vague suivent le look ; test unitaire de symétrie des
  rotations, des levées (0 / 5,4 / 7,2 / 5,4 / 0), des bornes tournées et
  de l’immobilité des modules.

**Limites documentées :** la fixture web porte 7 cartes contre 5 natives
(écart de composition déjà suivi en V-006/V-008) ; les libellés et icônes
des cartes tournées restent peints à l’horizontale (seules les faces,
bords et pastilles tournent) — écart résiduel mesuré dans les métriques.

**Non-régression (même binaire) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `bureau-nu` | 0.017855 | 0.037828 | 0.017748 | 0.007452 | 0.007413 |
| `bar-menu` | 0.018026 | 0.040214 | 0.017919 | 0.007816 | 0.007759 |
| `bar-edition` | 0.017956 | 0.039060 | 0.017844 | 0.008779 | 0.008670 |
| `utilities` | 0.018403 | 0.041333 | 0.018339 | 0.007909 | 0.007856 |
| `reglages` | 0.018588 | 0.063736 | 0.017979 | 0.010417 | 0.010394 |
| `applications` | 0.018144 | 0.053138 | 0.017490 | 0.010226 | 0.010202 |
| `matiere` | 0.018474 | 0.041767 | 0.018345 | 0.007232 | 0.007180 |
| `ivoire` | 0.008563 | 0.042837 | 0.008290 | 0.008147 | 0.008132 |
