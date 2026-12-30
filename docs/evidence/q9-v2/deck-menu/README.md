# Q9 v2 — paire `deck-menu` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-menu \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active la forme **Bouton + menu** des modules
(`module_form: menu`, `moduleForm: "menu"`), jetons serrés au repos et
groupes en espace (`deck_groups: space`).

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.011729** | **0.029105** | **0.011478** | **pass** |
| rail gauche 60×1042 | **0.007193** | **0.028679** | **0.007153** | **pass** |

- Les trois modules ne sont plus qu’un jeton rond ivoire « Modules »
  (glyphe `category`, ADR-018), placé dans la rangée ; les modules restent
  épinglés dans leur ordre et leur fiche s’ouvre par clic.
- Vérifié en Hyprland imbriqué (`GNOS_INTERACT_STOP=deck-menu`,
  `GNOS_NESTED_SURFACES_JSON='{"deck_look":{"module_form":"menu"}}'`) :
  `GNOS_UX_DECK menu=[…]` ; clic sur le jeton → `GNOS_UX_DECK_SHEET
  state=open trigger=press key=modmenu
  items=[module:gnosix.dictation;module:gnosix.settings;module:gnosix.appstack]`,
  capture `01c-deck-menu-sheet.png`, second clic → `state=closed
  reason=press`, `DECK_MENU_OK`.
- **Limites :** la fiche liste les modules en lignes texte (sans icônes) ;
  la dispersion des jetons ne suit pas encore la proximité du pointeur.

**Non-régression :** les autres états Q9 v2 restent passants (preuves dans
leurs dossiers et dans `docs/workstreams/Q9-PARITE-V2.md`).
