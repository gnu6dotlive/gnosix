# Q9 v2 — paire `reglages-controles` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state reglages-controles \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre Réglages depuis le module Settings du Deck, navigue vers la
page **Contrôles** (`GNOS_INTERACT_STOP=reglages-controles`), capture
`09d-settings-controls.png`, fait défiler jusqu’au premier champ texte
(`shortcut_text_macro_name_0`), clique, tape `Essai`, valide par Entrée :
le harnais exige `GNOS_UX_SHORTCUT_TEXT op=commit field=macro_name:0
value="Essai" changed=true outcome=Ok` et `"name": "Essai"` dans
`surfaces.json` avant `REGLAGES_CONTROLES_CAPTURE_OK`, puis capture
`09e-settings-controls-edited.png`.

Pour la paire Q9, l’état `reglages-controles` amorce le bac à sable isolé
avec la **même paire de fichiers que le fixture de la maquette** :
`hyprland.conf` (l’extrait `USER_CONF` de `controls.js`) et le fichier dédié
`gnosix.conf` contenant le bloc signé du registre par défaut. Le natif lit
ces deux fichiers en lecture seule (`read_shortcuts_host`) pour la carte du
bloc, les écarts et les reçus ; le fichier de l’hôte réel n’est jamais lu ni
écrit par ce test. La maquette masque sa note et ses badges lab-only.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.016036** | **0.060317** | **0.015352** | **pass** |
| rail gauche 60×1042 | **0.007552** | **0.029063** | **0.007514** | **pass** |
| nav + panneau 846×765 | **0.011394** | **0.058164** | **0.010603** | **pass** |
| page Réglages 388×736 | **0.015797** | **0.077102** | **0.015478** | **pass** |

**Haut de page aligné (ADR-025) :**

- `BlockStatus` : carte `#0d1013` « Bloc intact · révision 1 » + `sha256 …`
  (signature lue dans `gnosix.conf`, repli sur `hyprland.conf`).
- `Button` « Simuler une retouche » (non compté).
- `Group` « Écarts avec hyprland.conf », `Counts` (gérés / adoptés /
  externes / conflits / manquants, pastilles colorées), `DriftCard` par
  écart (pastille d’état, ligne `bind = …`, explication, boutons Adopter /
  Garder la vôtre / Libérer) — hauteurs 125 px (conflit) et 109 px (externe).
- `Receipt` « rev. 1 · 79 raccourcis · 1 conflit », `Search` (filtre),
  puis la table par groupe (79 `Shortcut`), les macros, commandes et
  lanceurs (9 `TextField` éditables au clavier) : **93 contrôles** comptés.
- Voix instrument (Gnosix Product Mono) étendue à Contrôles.
- Test `the_controls_page_exposes_the_shortcut_table_and_its_ninety_three_controls`
  étendu : bloc intact, counts 79/1/2, 3 cartes d’écart, reçu, 93 contrôles.
