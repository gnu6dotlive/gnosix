# Q9 v2 — paire `bar-edition` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state bar-edition \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre le menu du module Clock par clic droit, passe au menu de la Bar
et choisit « Edit layout » dans `tools/nested-interact.sh`
(`GNOS_INTERACT_SIZE=916x1042`, `GNOS_INTERACT_STOP=bar-edition`), puis écarte
le pointeur et laisse le ressort d’édition se poser (1,6 s). La maquette suit
le même chemin DOM (`barmenu.bar` puis `barmenu.edit`) et écarte le pointeur.
`q9_v2_capture.py` fige l’horloge avant la capture native et attend le début
d’une minute si nécessaire, pour que le natif et l’état web restent dans la
même minute.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019381** | **0.043250** | **0.019147** | **pass** |
| rail gauche 60×1042 | **0.011854** | **0.062572** | **0.010296** | **pass** |
| crop édition 300×1042 | **0.014332** | **0.035067** | **0.013834** | **pass** |

Ce qui a été aligné pour cette paire :

- les trois `+` sont des enfants du flux de la Bar (40 px comme les modules),
  un par zone après les modules de la zone : les deux spacers se partagent la
  longueur restante, ce qui place la fenêtre active à 343,9–430,2 et le groupe
  de fin à 708–986, avec le `+` de fin à 992–1032, comme la maquette ;
- anneaux d’édition : 1 px `well-edge` (`#30373e`) à l’intérieur des modules,
  sans décalage ni orange ; `+` : contour `well-edge` 1 px, glyphe `plus`
  22 px en primaire ;
- suppression de la pastille « Done editing » flottante (absente de la
  maquette) ; la sortie d’édition passe par Échap ou par la ligne
  « Done »/« Terminer » du menu d’ajout du `+`, comme le catalogue web ;
- harnais : arrêt `bar-edition`, sortie d’édition par Échap, horloge figée
  avant la capture native.

**Non-régression (même binaire après ces changements) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `bureau-nu` | 0.019285 | 0.042131 | 0.019053 | 0.011022 | 0.009475 |
| `bar-menu` | 0.019490 | 0.044025 | 0.019245 | 0.010676 | 0.009107 |

Le harnais complet `tools/nested-interact.sh` (menu, verrou, édition, ajout,
Réglages, cache, glisser-déposer) rend `INTERACT_OK`.
