# Q9 v2 — recapture après alignement de l'horloge du bureau (2026-12-29)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --scene <gnos-ux-scene> --out /tmp/opencode/q9-new-abs
```

La sortie `--out` est désormais résolue en chemin absolu : `nested-smoke.sh`
exporte ses XDG sous son répertoire de run et Gnosix ignore un
`XDG_STATE_HOME` relatif (il retombait sur `~/.local/state/gnosix/deck.json`).
La taille de sortie du Hyprland imbriqué dépend de la fenêtre que le
compositeur hôte lui donne (ici **676×1005** ; 916×1042 lors de la première
paire) ; les deux captures d'une même course partagent la même taille, mais
les métriques ne sont comparables qu'à taille égale.

**Comparaison à taille et scène égales (676×1005, binaire parite30 vs
candidat)** :

| binaire | mae | changed | luma |
|---|---|---|---|
| `parite30` (avant horloge) | 0.0901 | 0.7671 | 0.0941 |
| candidat (horloge alignée) | **0.0900** | **0.7663** | 0.0943 |

Rail : `mae` 0.0391 → 0.0392, `changed` 0.5952 → 0.6188 (le reste — fond,
composition Deck/Bar — domine ; verdict toujours **fail**). L'écart visuel de
l'horloge du bureau est réduit : elle passe de bas-gauche (72 px, alignée à
gauche) à haut-droite (42 px SemiBold, date 12,5 px sous elle, alignée à
droite, opacité 86 %) comme `.dtclock` de la maquette ; voir `native.png`.
