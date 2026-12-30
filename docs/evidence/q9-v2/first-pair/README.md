# Q9 v2 — première paire web / natif réelle (2026-12-29)

**Commande :**

```bash
python3 tools/q9_v2_capture.py
```

Elle lance `tools/nested-smoke.sh` sur `gnos-ux-scene` (Hyprland isolé, D-Bus
privé, sortie 916×1042), dérive l'état Q9 `bureau-nu` (layout vide avec une
fenêtre factice sur l'espace 5 non affiché, `en`, horloge figée à la minute
courante, mouvement réduit, `barReveal=always`), capture `#holder` de la
maquette web au même format via `tools/q9_web_capture.cjs` (Playwright,
build `gnu6/desk`), puis mesure avec `tools/parity_diff.py`.

**Rapports :**

- `report.json` (pleine image 916×1042) : **fail** —
  `mae=0.0865`, `changed=0.7807`, `luma=0.0916` (seuils 0.035 / 0.20 / 0.02).
- `report-rail.json` (`--crop 0,0,60,1042`, rail gauche) : **fail** —
  `mae=0.0460`, `changed=0.8512`, `luma=0.0449`.
- Empreintes : `web.png` `c2312bcf…` (état précédent) puis recapture avec Bar
  visible ; `native.png` `b2017460…` ; dimensions identiques 916×1042.

**Écarts réels observés sur la paire :**

- la composition du Deck diffère : la maquette web affiche ses cartes
  d'applications par défaut (Files, Terminal, Editor, Browser, Music, Chat…)
  alors que le natif sans épingles montre ses trois contrôles ronds ; le
  format Q9 v1 ne transporte ni disposition des modules de la Bar ni ordre des
  cartes du Deck (limites documentées, reportées à Q9 v2) ;
- la Bar web montre des modules absents du profil natif de la session isolée
  (cloche Notifications avec badge, débordement « … », tray) et une
  géométrie/ordonnancement différents (piles, zones) ;
- l'horloge de bureau est en haut à droite sur la maquette, en bas à gauche
  sur le natif ; le dégradé de fond diffère (points/gradient) ;
- l'espace de bord et les rayons de cadre diffèrent légèrement.

La paire est donc une **mesure réelle reproductible** ; **C-001 reste ouvert**
tant que les états Q9 v2 (composition Deck/Bar, horloge, fond) ne sont pas
figés des deux côtés et passés sous les seuils.
