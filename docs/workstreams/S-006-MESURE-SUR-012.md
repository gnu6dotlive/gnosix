# S-006 — Mesure SUR-012 et ADR-025 (Mouvements, Contrôles, Labo)

**Statut : acceptée par l’opérateur le 2026-12-30 (ADR-025) — plafond
23 pages / 253 contrôles, Mouvements puis Contrôles, pas de page Labo
produit.** Le document fixe la mesure avant implémentation, comme l’exige
SUR-012 (une surface nouvelle nomme la décision utilisateur qu’elle remplace
et son coût est compté) ; le registre pur `motion_contracts` est livré en
premier, la page Mouvements et la page Contrôles suivent.

## 1. État natif mesuré (faits par défaut)

Commande de vérification : test
`settings_pages::tests::settings_controls_hold_their_ratchet` (les lignes
comptées sont `Choice`, `Toggle`, `Stepper`, `Segment`, `Slider`).

| Page | Contrôles comptés |
|---|---:|
| Appearance | 9 |
| Power | 2 |
| Language and region | 2 |
| Lock | 11 |
| Notifications | 3 |
| Bar | 1 |
| Deck | 13 |
| Surfaces | 29 |
| Behaviour | 24 |
| Dictation | 2 |
| Advanced | 11 |
| Windows | 16 |
| **Total (21 pages)** | **123** |

Le plafond en vigueur est **21 pages / 123 contrôles** (ADR-018), donc la marge
est **0**. La lecture du test et `PAGES` confirme 21 pages produit.

## 2. Maquette : pages produit restantes

`~/Projects/desk/src/render/settings.js` découpe les pages en catégories :
`SET_CATS` liste 24 pages avec `lab`, 23 sans `lab`. `navPages(pages, lab)`
retire `lab` quand le labo est fermé, et le commentaire de `labPage` dit
« Page du labo seul : elle n’existera pas dans le shell ». La maquette produit
compte donc **23 pages**. Le natif en a 21 : il manque exactement
**Mouvements** (`motion`) et **Contrôles** (`controls`) côté produit ; la page
**Labo** n’est pas une page produit, le labo natif restant `component-lab`.

### 2.1 Mouvements (`page === 'motion'`)

Source : `defaultContracts()` dans `~/Projects/desk/src/motion/motion.js` et
`flightContracts()` (exclut les contrats de layout). Mesure Node du registre
par défaut : **12 contrats de vol** affichés (sur 14 déclarés ; `desktop.layout`
et `bar.envelope` sont des contrats de layout hors page).

Chaque contrat affiche 3 contrôles dans la maquette : **Durée** (curseur
60–1200 ms pas 10), **Trajet** (segment Droit / En arc), **Bascule** (segment
Aucune / Retournée / Basculée / Pliée) ; s’y ajoute **Retuilage au lancement**
(curseur 0–200 ms pas 10). Les boutons « Rétablir » par contrat (si override)
et le reset sont des actions, pas des contrôles comptés.

**Impact Mouvements = 1 + 12 × 3 = 37 contrôles comptés** (13 `Slider`, 24
`Segment`), soit **22 pages / 160 contrôles**.

Contrats par défaut mesurés :

| de → vers | durée | trajet | bascule |
|---|---:|---|---|
| desktop.window → deck.stash.card | 340 | arc (±40) | fold |
| deck.stash.card → desktop.window | 340 | arc (−40) | fold |
| desktop.window → held.window | 260 | straight | fold |
| desktop.window → held.card | 260 | straight | fold |
| held.window → desktop.window | 300 | straight | fold |
| held.window → deck.stash.card | 260 | straight | none |
| deck.* → desktop.window | 320 | straight | flipY |
| appstack.card → desktop.window | 320 | straight | flipY |
| held.card → desktop.window | 300 | straight | flipY |
| held.card → bar.ws | 260 | arc (±30) | none |
| held.card → deck.* | 240 | straight | none |
| * → * | 260 | straight | none |

### 2.2 Contrôles (`page === 'controls'`)

Source : `defaultRegistry()` dans `~/Projects/desk/src/controls/controls.js`.
Mesure Node : **81 actions**, **79 raccourcis** liés, **2 macros**
(`macro.focus-mode` 4 étapes, `macro.morning` 3 étapes), **2 commandes**,
**3 lanceurs** (lignes de repli), **2 actions libres** (`cmd.screenshot`,
`macro.morning`). État initial : bloc signé intact, aucun écart.

Proposition de comptage cohérente avec le ratchet existant (les boutons
d’action — Jouer, Exécuter, Supprimer, Nouvelle macro/commande, Importer,
Réécrire, Rétablir, filtre de recherche — ne sont pas comptés, comme les
boutons d’action des pages existantes) :

| Contrôles proposés sur Contrôles | Nombre | Variante |
|---|---:|---|
| Raccourcis (enregistreur de combinaison, 1 par liaison) | 79 | `Shortcut` (nouvelle, comptée) |
| Joker dans le Deck (1 par macro) | 2 | `Toggle` |
| Sélecteurs d’action (ajout d’étape ×2, nouveau raccourci ×1) | 3 | `Choice` |
| Champs texte (noms de macros ×2, noms de commandes ×2, lignes de commandes ×2, replis de lanceurs ×3) | 9 | `TextField` (nouvelle, comptée) |
| **Total Contrôles** | **93** | |

Pour information, la page maquette rend au total **193 éléments interactifs**
(79 × 2 boutons de raccourci, 18 éléments macros, 9 commandes, 3 lanceurs,
1 simulation de retouche, 1 filtre, 1 nouveau raccourci, 1 reset) ; les
boutons et le filtre ne sont pas des réglages persistants.

**Impact Contrôles = 93 contrôles comptés** (79 `Shortcut`, 2 `Toggle`,
3 `Choice`, 9 `TextField`).

### 2.3 Plafond demandé

**23 pages / 253 contrôles** sur les faits par défaut = 123 + 37 (Mouvements)
+ 93 (Contrôles). Nouveaux kinds de ligne comptés : `Shortcut`, `TextField`
(en plus de `Choice`, `Toggle`, `Stepper`, `Segment`, `Slider`). La page
Labo n’est pas ajoutée au produit.

## 3. Autorités et invariants à porter avant les pages

### 3.1 Mouvements — moteur de contrats de vol

- **Registre pur** (`motion_contracts.rs` ou équivalent) : port de
  `motion.js` — `PLACES`, `defineContract`/`checkContract` (lieux valides,
  `dur > 0`, `turn`/`path` connus, `turnAt` dans (0,1), `ease`, `reduced`,
  propriétés autorisées sans fondu), `resolveContract` (le plus spécifique
  gagne, overrides par clé appliqués puis revalidés ; un override cassé est
  refusé en entier), `reducedContract` (`snap` → aucun vol ; `short` → durée
  /3, sans bascule ni arc). Tests unitaires de chaque invariant avant l’UI.
- **Persistance** : overrides dans `surfaces.json` (nouveau champ
  `SurfacePrefs.motion`, absent = défauts) ou magasin dédié si l’opérateur
  préfère ; écriture atomique existante, reset par contrat et global.
- **Consommation réelle** : chaque durée/trajet/bascule affiché doit être lu
  par le chemin natif correspondant (lancements/vols, Deck/cache, tenue de
  carte, AppStack, Bar) ; pas de contrôle sans effet. Les contrats sans
  équivalent natif restent affichés en lecture ou sont explicitement listés
  comme non consommés dans le reçu/rapport tant que le moteur ne les porte
  pas.
- **Page** : `PageId::Motion` (Shell), lignes `Slider`/`Segment` identiques à
  la maquette, groupes par contrat (`from → to`), reset par override, libellé
  « Retuilage au lancement » ; reduced motion immédiat ; Q9
  `reglages-mouvements` à figer.

### 3.2 Contrôles — table de raccourcis signée et table des macros

- **Registre typé** : port de `controls.js` (actions `dispatch`/`shell`/
  `launch`/`command`/`macro`, groupes, binds, validation `registryErrors` :
  action connue, pas deux fois la même combinaison, macro sans macro
  imbriquée, pas de commande vide), parse/format des combinaisons, détection
  des conflits et des actions libres.
- **Bloc signé et dérive** : écrire un bloc `# gnosix:begin rev=N sha256=…`
  / `# gnosix:end` dans `hyprland.conf` est une mutation de configuration
  persistante de l’hôte : l’ADR devra fixer l’autorisation (bloc géré Gnosix
  avec accord explicite, ou fichier séparé sourcé) et ne jamais écraser une
  retouche manuelle sans import/rewrite explicite. État lu par `hyprctl
  binds -j` et comparaison `owned/adopted/external/conflict/missing`, reçus
  de chaque écriture relue.
- **Table des macros** : `macros.rs` passe de `DEFAULTS` statique à une table
  persistée éditée par la page (noms, étapes, Joker dans le Deck, création/
  suppression) partagée avec V-008 (macro exécutée par le chef V-008) ;
  commandes/libellés de repli des lanceurs ; l’exécution reste confiée aux
  autorités existantes (lancement, workspace, DND) avec étapes
  indisponibles sautées et comptées.
- **Super du labo** : reste hors produit (la maquette le marque labo seul).
- **Page** : `PageId::Controls` (Shell), groupes de raccourcis, fiche d’état
  du bloc, écarts, reçus, section Macros, Commandes, Lanceurs, recherche ;
  Q9 `reglages-controles` à figer.

### 3.3 Labo

La page `lab` de la maquette est explicitement hors shell (`navPages` la
retire hors labo, `labPage` le dit). Le labo natif reste `component-lab` ;
aucune page produit ni contrôle de plus.

## 4. Décision retenue (ADR-025, 2026-12-30)

L’opérateur a retenu l’option recommandée : plafond **23 pages / 253
contrôles** sur les faits par défaut, pages **Mouvements** puis
**Contrôles** en catégorie Shell, pas de page Labo produit. Les autorités
sont portées avant chaque page : le registre pur `motion_contracts` est
livré ; la page Mouvements (overrides persistés, actions, Q9) puis
Contrôles (registre de raccourcis, bloc signé, macros/commandes) suivent.
`SETTINGS_CONTROLS_RATCHET` vaut 253 ; la page **Mouvements** est livrée
(22 pages / 160 contrôles) le 2026-12-30 ; **Contrôles** reste à livrer.

## Décision opérateur 2026-12-30 — bloc signé

Le bloc signé est écrit dans le fichier dédié `~/.config/hypr/gnosix.conf`
(inclus par `hyprland.conf`), sur action explicite uniquement, avec
sauvegarde/rollback et refus d’écraser une retouche manuelle. Jamais
d’écriture directe dans `hyprland.conf`.
