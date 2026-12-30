# Q9 v2 — paire `utilities` 916×1042 passante (2026-12-30)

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
| pleine image 916×1042 | **0.019993** | **0.044514** | **0.019787** | **pass** |
| rail gauche 60×1042 | **0.010834** | **0.041651** | **0.009259** | **pass** |
| enveloppe (crop 0,740,440×212) | **0.011996** | **0.054953** | **0.011650** | **pass** |

Ce qui a été aligné pour cette paire :

- l’enveloppe quick-settings Agnosix remplace l’ancien panneau : hull 327×260
  à 12 px du contenu, contenu 303×236 (`ENVELOPE_PAD 12`), 7 lignes de 32 px
  espacées de 2 px, en-tête de section et interrupteur en deux moitiés de
  150,5 px (Wi-Fi, Bluetooth, Son), lignes Volume/Luminosité avec boutons
  −/+ de 32 px à 179/271 px et valeur 48 px sur 14 px semi-gras, interrupteurs
  34×20 à piste `#0d1013`/`#30373e` et bouton `#ff6a00`/`#717a83`, sections
  dépliables en place ;
- les effets typés et la télémétrie `GNOS_UX_UTILITIES` sont conservés (les
  lignes Volume/Luminosité demandent ±5) ;
- le module des statuts porte l’anneau primaire 2 px pendant que l’enveloppe
  est ouverte, comme le module focalisé de la maquette ;
- harnais : arrêt `utilities`, sortie `UTILITIES_CAPTURE_OK`, état observé
  aligné côté web par `Q9_QUICK_STATE`.

**Écarts résiduels documentés :** la maquette laisse le libellé `Son`
(clarification anglaise non traduite) et laisse un SSID long déborder sa
moitié de ligne ; le natif affiche `Sound` et ellipse le SSID (défauts de
maquette non répliqués, le SSID web reste celui de la fixture `gnu6-lab`). Le
badge de notification simulé côté maquette et le style/composition des cartes
du Deck (**V-006/V-007**) restent comptés dans les seuils pleine image, qui
passent.

**Non-régression du panneau (même binaire)** : `bureau-nu` `mae=0.019376`,
`changed=0.042307`, `luma=0.019143`, rail `mae=0.010828`, `luma=0.009276` ;
`bar-menu` `mae=0.019481`, `changed=0.044049`, `luma=0.019237`, rail
`mae=0.010868`, `luma=0.009302` ; `bar-edition` `mae=0.019301`,
`changed=0.043246`, `luma=0.019069`, rail `mae=0.011618`, `luma=0.010060`.
`tools/nested-interact.sh` complet rend `INTERACT_OK`.
