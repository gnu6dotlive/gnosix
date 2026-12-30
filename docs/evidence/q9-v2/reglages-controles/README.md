# Q9 v2 — paire `reglages-controles` 916×1042 (2026-12-30)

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
`09e-settings-controls-edited.png`. La maquette masque les badges labo et
sa note « Dans le labo, Alt tient lieu de Super » (chrome lab-only de la
maquette, pages produit ADR-025).

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.031427** | **0.159314** | 0.030200 | fail (luma) |
| rail gauche 60×1042 | **0.007778** | **0.029000** | **0.007741** | **pass** |
| page Réglages 388×736 | 0.067230 | 0.408239 | 0.065095 | fail |
| nav + panneau 846×765 | 0.034088 | 0.204275 | 0.032496 | fail |

Pleine image : `mae` et `changed` passent, `luma` reste au-dessus du seuil
(0.0302). La page native expose d’abord le bloc signé en note puis la table
par groupe ; la maquette montre en tête une carte « Bloc intact · révision 1 »,
les écarts avec `hyprland.conf`, les reçus et un filtre avant la table — la
mise en page du haut de page reste à aligner. Preuves :
`docs/evidence/q9-v2/reglages-controles/`.

**Ce qui a été implémenté pour cette paire (ADR-025) :**

- `PageId::Controls` (23e page, 93 contrôles : 79 `Shortcut`, 2 `Toggle`,
  3 `Choice`, 9 `TextField`).
- **Édition clavier des 9 `TextField`** : chaque champ porte une action
  `LiveControl::ShortcutText(ShortcutTextField::{MacroName, CommandName,
  CommandLine, LauncherCmd})` ; clic → saisie (`Backspace`, `Esc` annule,
  `Entrée` valide, 96 caractères max) → écriture `surfaces.json`
  (`set_shortcut_name`, `set_command_line`, `set_launcher_command`) +
  `SettingsChanged` + reçus `GNOS_UX_SHORTCUT_TEXT`.
- Reçus du harnais : `SETTINGS_CONTROLS_NAV=384,523`,
  `CONTROLS_MACRO_FIELD=798,927`, `GNOS_UX_SHORTCUT_TEXT op=commit
  field=macro_name:0 value="Essai" changed=true outcome=Ok`,
  `REGLAGES_CONTROLES_CAPTURE_OK`.
