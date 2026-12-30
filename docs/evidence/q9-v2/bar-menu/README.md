# Q9 v2 — paire `bar-menu` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state bar-menu \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre le menu du module Clock par clic droit dans
`tools/nested-interact.sh` (`GNOS_INTERACT_SIZE=916x1042`,
`GNOS_INTERACT_STOP=bar-menu`, attente 1,6 s et pointeur écarté du module),
la maquette ouvre le même menu par clic droit sur `.bar
.module[data-module=clock]`. Les deux images sont capturées en 916×1042 à la
même minute.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019460** | **0.044026** | **0.019216** | **pass** |
| rail gauche 60×1042 | **0.010846** | **0.042434** | **0.009279** | **pass** |
| crop menu 300×1042 | **0.014830** | **0.037498** | **0.014296** | **pass** |

Ce qui a été aligné pour cette paire :

- géométrie de la Bar Agnosix dans le calcul des placements, du routage
  pointeur et des reçus (`bar_padding` 10, `bar_gap` 6 au lieu des constantes
  de la référence) ;
- menu de module Agnosix : contenu 166×158 ancré au centre du module,
  enveloppe +12 px, en-tête 18 px SemiBold, 4 lignes 32 px espacées de 2 px
  (`Modules settings`, `Bar menu`, `Move to the Deck`, `Remove`), icônes
  `settings`, `layout-sidebar`, `cards`, `x` ; l'action `Bar menu` ouvre le
  menu de la Bar, `Move to the Deck` retire le module de la Bar et le reçu
  nomme le résultat ;
- anneau primaire 2 px (`inset 0 0 0 2px var(--primary)`) sur le module dont
  le menu est ouvert, comme le `:focus-visible` de la maquette ;
- contour du champ shell : trait de 1 px `ink` à 7,92 % sur l'arête (au lieu
  des bandes d'ombre peintes dans le vide) ;
- horloge bureau : 36,4 px, espacement des glyphes 0,364 px (0,01 em),
  interligne date 16 px ;
- harnais imbriqué : `click_nested` converge sur le curseur du compositeur
  imbriqué et la fenêtre hôte est garée sur une zone libre du grand écran,
  hors des zones d'entrée du gnosix live de l'hôte.

**Non-régression `bureau-nu` après ces changements (même binaire) :**
pleine image `mae=0.019255`, `changed=0.042145`, `luma=0.019023` (**pass**) ;
rail `mae=0.010330`, `changed=0.043522`, `luma=0.008775` (**pass**).

**Écarts résiduels :** la composition de la main (applications installées vs
fixtures de la maquette), le badge de notification simulé côté maquette,
la quantification ±1 des dégradés du fond et la rasterisation des polices.
Le harnais complet `tools/nested-interact.sh` (menu, verrou, édition,
ajout, Réglages, cache, glisser-déposer) rend `INTERACT_OK`.
