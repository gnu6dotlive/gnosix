# Q9 v2 — état `utilities` : enveloppe conforme, pleine image résiduelle (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state utilities \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le harnais `tools/nested-interact.sh` ouvre les utilitaires par clic gauche sur
les statuts (`GNOS_INTERACT_STOP=utilities`), écarte le pointeur, attend le
repos de l’extrusion et la détection de luminosité, puis capture
`07-utilities.png`. La maquette ouvre la même enveloppe en cliquant
`.bar .module[data-module=quick-settings]` ; `q9_web_capture.cjs` applique
auparavant `Q9_QUICK_STATE` (volume, luminosité, sourdine observés par le natif
dans `scene.out`, écrits dans `quick-state.json`) pour comparer le rendu à
état d’entrée égal.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| enveloppe au-dessus du Deck (crop 0,740,440×212) | **0.013943** | **0.059069** | **0.013552** | **pass** |
| rail gauche 60×1042 | **0.013739** | **0.047793** | **0.012098** | **pass** |
| pleine image 916×1042 | 0.020232 | 0.045027 | 0.020021 | **fail** (`luma > 0.02` de 0.000021) |

L’enveloppe quick-settings Agnosix elle-même est alignée sur la maquette :
hull 327×260 à 12 px du contenu, contenu 303×236 (`ENVELOPE_PAD 12`), 7 lignes
de 32 px espacées de 2 px, en-tête de section et interrupteur en deux moitiés
de 150,5 px (Wi-Fi, Bluetooth, Son), lignes Volume/Luminosité avec boutons
−/+ de 32 px à 179/271 px et valeur 48 px, interrupteurs 34×20 à piste
`#0d1013`/`#30373e` et bouton `#ff6a00`/`#717a83`. Le crop de l’enveloppe
montre l’accord des rangées Ne pas déranger, Wi-Fi, Bluetooth, Son, Alimentation.

**Écarts résiduels et décision :**

- la pleine image reste 0.000021 au-dessus du seuil `luma` : ce résidu est hors
  enveloppe (le crop enveloppe passe) et vient du Deck connu **V-006/V-007**
  (composition et style des cartes) plus le recouvrement de l’enveloppe par le
  Deck dans la maquette (l’enveloppe web est transparente et le Deck la
  recouvre ; le natif peint l’enveloppe du champ au-dessus du Deck, comportement
  conservé) ;
- la maquette laisse le libellé `Son` (clarification anglaise non traduite) et
  laisse un SSID long déborder sa moitié de ligne ; le natif affiche `Sound` et
  tronque le SSID avec ellipse (défauts de maquette non répliqués) ;
- **C-001 reste ouvert** pour la pleine image de `utilities` (et pour
  `reglages`) tant que V-006/V-007 ne sont pas alignés ; le rendu de
  l’enveloppe est prouvé par le crop.

**Non-régression (même binaire) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `bureau-nu` | 0.019376 | 0.042307 | 0.019143 | 0.010828 | 0.009276 |
| `bar-menu` | 0.019481 | 0.044049 | 0.019237 | 0.010868 | 0.009302 |
| `bar-edition` | 0.019301 | 0.043246 | 0.019069 | 0.011618 | 0.010060 |

Le harnais complet `tools/nested-interact.sh` rend `INTERACT_OK`.
