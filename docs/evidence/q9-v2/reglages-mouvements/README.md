# Q9 v2 — paire `reglages-mouvements` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state reglages-mouvements \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre Réglages depuis le module Settings du Deck, navigue vers la
page **Motion** (`GNOS_INTERACT_STOP=reglages-mouvements`, capture
`09c-settings-motion.png`), puis clique le segment **Path › Arc** du premier
contrat : le harnais exige
`GNOS_UX_SETTINGS_LIVE surface=MotionPath(0) choice=1 outcome=Ok(())` et
`"path": "arc"` dans `surfaces.json` avant `REGLAGES_MOUVEMENTS_CAPTURE_OK`.
La maquette ouvre Réglages et la page `motion` (`[data-page="motion"]`),
pointeur écarté, mouvement réduit. La note « Page propre au labo » et les
badges `labo` de la maquette sont masqués dans la capture web : ADR-025
fait de Mouvements une page produit (le Labo reste hors shell).

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.018418** | **0.073428** | **0.017937** | **pass** |
| rail gauche 60×1042 | **0.007773** | **0.029095** | **0.007736** | **pass** |
| page Réglages 388×736 | 0.019802 | 0.086631 | 0.020031 | fail (limite) |
| nav + panneau 846×765 | **0.014749** | **0.077410** | **0.014258** | **pass** |

La paire pleine image passe ; le crop de page est à 0.020031, juste au-dessus
du seuil luma 0.02 (l'écart résiduel est dans la ligne de scroll/nav et les
derniers pixels de la page défilante).

**Ce qui a été implémenté pour cette paire (ADR-025) :**

- **`PageId::Motion`** (catégorie Shell, 22 pages) : `Retile on launch`
  (curseur 0–200 ms pas 10) + les **12 contrats de vol** affichés par leurs
  deux bouts, chacun avec **Durée** (curseur 60–1200 ms pas 10, `Slider`),
  **Path** (Droit / En arc, `Segment`) et **Turn** (Aucune / Retournée /
  Basculée / Pliée, `Segment`) — **37 contrôles comptés** ; bouton
  `Rétablir ce contrat` seulement quand un override existe.
- **`SurfacePrefs.motion_retile_ms`** (défaut 140) et
  **`SurfacePrefs.motion: BTreeMap<String, MotionOverride>`** persistés dans
  `surfaces.json` ; validation par `motion_contracts::overrides_valid`
  (clé connue, override valide sur le contrat déclaré) ; une section `motion`
  invalide est ignorée sans perdre les autres réglages.
- **Actions** `SurfaceSetting::{MotionRetile, MotionDuration, MotionPath,
  MotionTurn}` et `LiveControl::MotionReset` : pas ±10 ms borné, choix exact
  du trajet et de la bascule, reset par contrat ; chaque changement écrit
  `surfaces.json`, diffuse `SettingsChanged` et journalise
  `GNOS_UX_SETTINGS_LIVE` (ou `GNOS_UX_MOTION_RESET`).
- **Voix instrument** (maquette `data-voice=instrument`) : libellés, groupes,
  valeurs de curseur et options de segment en Gnosix Product Mono, largeurs
  de segments calculées en mono (7,5 px/glyphe), barre de curseur à graduations
  `edge-light` ; lignes `layout_deck` avec note à hauteur réelle (48 px) et
  groupes de 17 px sur la page Mouvements.
- **Budget SUR-012** : plafond ADR-025 23 pages / 253 contrôles ; état actuel
  **22 pages / 160 contrôles** (123 + 37). Tests :
  `the_motion_page_exposes_the_twelve_flight_contracts_and_retile`,
  `motion_overrides_persist_step_and_reset_through_the_surface_preferences`,
  et les 6 tests `motion_contracts` (défauts, validation, résolution,
  overrides, mouvement réduit, retuilage).
- **Premier vol natif branché** (2026-12-30, même ADR-025) : le dépôt d’une
  carte sur le Deck vole sous le contrat résolu `held.card->deck.*` (ou
  `* -> *` pour une tuile), avec durée/trajet/bascule lus dans
  `SurfacePrefs.motion` (`GNOS_UX_FLIGHT`, preuve
  `docs/evidence/deck-flight/01i-deck-flight.png`). Les autres contrats de
  vol (desktop.window ↔ deck.stash.card, held.window, appstack.card → window,
  bar.ws) et le retuilage restent à brancher.

**Non-régression (même binaire) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `reglages-deck` | 0.0163 | 0.0709 | 0.0158 | 0.0076 | 0.0076 |
| `bureau-nu` | 0.0140 | 0.0388 | 0.0140 | 0.0075 | 0.0074 |
