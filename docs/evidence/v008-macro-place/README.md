# V-008 — macro déposée : le lieu décide de la première fenêtre (2026-12-30)

**Commande :**

```bash
GNOS_INTERACT_STOP=joker-drag tools/nested-interact.sh <gnos-ux-scene>
```

Un Joker (tuile AppStack ★ Jokers) est glissé hors du Deck sur le bureau.
`deck_drop` transmet le lieu du dépôt à `run_macro` (`MacroPlace`) :

- `rail_workspace` active l’espace visé (ou l’espace actif si dépôt hors Bar) ;
- l’étape `wm.ws.N` de la macro est **sautée** (`outcome=Ok detail=place_decides`) ;
- les lancements suivants s’exécutent sur cet espace ; le vol
  `appstack.card->desktop.window` part de la tuile vers la case de fenêtre.

Reçus (`receipts.log`) :

- `GNOS_UX_MACRO_PLACE id=macro.focus-mode ws=Some(0) activated=true`
- `GNOS_UX_MACRO_STEP id=macro.focus-mode index=0 action=wm.ws.3 outcome=Ok detail=place_decides`
- `GNOS_UX_MACRO state=run id=macro.focus-mode name="Focus mode" steps=4 ran=1 skipped=3 gap_ms=160`
- `JOKER_DRAG_OK` ; capture `01h-joker-drag.png`.

**Limite :** dans le bac à sable isolé, les lancements rendent
`launch_SPAWN_FAILED` (pas de systemd utilisateur) et la notification
`dnd_unavailable` ; la place de la première fenêtre et l’étape d’espace
sont vérifiées. Test imbriqué `joker-drag` étendu aux deux reçus
(`GNOS_UX_MACRO_PLACE` et `place_decides`).
