# Contrat de travail — suite documentaire d'industrialisation du labo Deck (decklab)

**Pour :** un agent parallèle. **Donneur d'ordre :** l'opérateur. **Langue des livrables :** français.
**Date :** 2026-12-10.

---

## 1. Mission

Produire une **suite documentaire complète et cohérente** pour industrialiser le travail sur le labo du
bureau Gnosix. Elle couvre :
- les opérations (DevOps) ;
- l'état réel (status) ;
- la feuille de route ;
- une matrice de capacités ;
- un registre des problèmes et des bogues ;
- l'audit du focus ;
- un dossier de refonte des composants ;
- le journal des décisions.

Le but : qu'un travailleur, humain ou agent, puisse reprendre n'importe quelle tranche sans redécouvrir le
contexte.

**Tu ne développes rien.** Tu ne modifies aucun fichier sous `src/`, `tests/`, `qa/`, ni le `template.html`
d'aucun labo. Tu lis, tu exécutes ce qui se vérifie sans rien changer, tu recherches et tu écris des documents.

À la fin, tu rends à l'opérateur **les chemins absolus de chaque livrable** (§ 8).

---

## 2. Où est le travail

| Quoi | Chemin |
|---|---|
| Worktree (le seul où travailler) | `~/Projects/gnosix/.claude/worktrees/decklabv1` |
| Branche | `campaign/decklab-v2-20261209` (remote `origin` = `gnu6dotlive/gnosix`), sans PR |
| Labo actif (v3) | `docs/prototypes/decklabv3/` → page construite `docs/prototypes/decklabv3.html` |
| Labo de référence (v2, **gelé**, décision D6) | `docs/prototypes/decklabv2/` → `docs/prototypes/decklabv2.html` |
| Revues et ADR de la v3 | `docs/prototypes/decklabv3/revue/` (`01-code`, `02-critique-design`, `03-accessibilite`, `04-architecture.md` = ADR et journal des tranches 7a–8h) |
| Parité v2 → v3 | `docs/prototypes/decklabv3/parite-v2.md` |
| Carte des modules v3 | `docs/prototypes/decklabv3/README.md` |
| Le shell réel (Rust/GPUI) | `~/Projects/gnosix` : `AGENTS.md`, `docs/status/STATUS.md` (frontière des affirmations), `NAMING.md` (autorité des noms), `QUESTLOG.md`, `crates/` |
| Contrat de la machine | `~/AGENTS.md` |

**Commandes (depuis `docs/prototypes/decklabv3/`) :**
- construire : `python3 build.py`
- tests : `node --test tests/`
- QA dans un navigateur sans tête : `node qa/run.cjs <dossier-de-sortie>`, avec `QA_FUZZ_SEED=<n>` pour la graine.

Les sorties de la QA vont **hors du dépôt** (un dossier temporaire à toi). Dernier état vérifié :
node 136/136, QA 737/737 (graines 2026, 7, 99).

---

## 3. Règles qui ne se négocient pas

1. Le contrat de chaque dépôt prime : lis `AGENTS.md` (machine et `gnosix`) avant tout.
2. **Aucune attribution.** Aucun nom d'agent, de modèle ou de harnais dans un fichier, un en-tête, une
   métadonnée ou un commit. Pas de « généré par ».
3. **Aucune écriture publique** :
   - pas de commit ni de push ;
   - pas d'issue GitHub, de commentaire ou de PR ;
   - pas de création de dépôt.
   Le registre des problèmes est **local**. Sa publication est une décision de l'opérateur.
4. Pas de `sudo`. Pas de `pkill -f` ni de `pgrep -f`. Aucun parcours de `/` entier.
5. **Aucune entrée automatisée sur la session vivante** (le bureau réel de l'opérateur). Le navigateur sans
   tête du labo est permis.
6. GitHub Actions n'est pas un banc d'essai : on prouve en local.
7. **Les classes de preuve restent distinctes** : OBSERVÉ (exécuté ou vu ici), QUALIFIÉ (lu dans le code
   avec référence `fichier:ligne`), SOURCE-QUALIFIÉ (source externe datée), HYPOTHÈSE. Aucune affirmation
   n'est promue en silence.
8. **Tu ne décides pas.** Toute décision de conception va dans le journal des décisions comme question
   ouverte. Chaque question a 2 à 4 options, les conséquences de chacune et une option recommandée, marquée
   comme telle.
9. Les décisions déjà prises tiennent ; ne les rouvre pas sans fait nouveau. Elles sont dans
   `revue/04-architecture.md` (D1–D6, tranches 7a–8h) et dans `parite-v2.md` (« Décisions prises »). En
   voici l'essentiel :
   - pas de fondu en opacité ;
   - icônes Tabler seulement ;
   - une seule matière, les surfaces sortent par extrusion ;
   - le clic gauche est l'action de la carte, le clic droit ouvre la fiche ;
   - le curseur d'abord, réglable ;
   - Gnosix est un environnement de bureau complet : un choix devient un réglage ;
   - le mot « launcher » est banni ;
   - les « modules » ne sont pas des « widgets ».
10. Garde tes fichiers de travail dans un dossier temporaire à toi, jamais dans le dépôt ; seuls les
    livrables y entrent.

**Sous-agents.** L'opérateur t'autorise à lancer des sous-agents et des recherches en parallèle pour ce
contrat. Donne à chacun un périmètre borné, une liste de fichiers et un format de rendu. Recoupe leurs
résultats avant de les écrire : une affirmation d'un sous-agent non vérifiée reste une HYPOTHÈSE.

---

## 4. Ce que l'opérateur a signalé (à instruire, pas à corriger)

**Attention, fait à vérifier en premier.** Plusieurs captures de l'opérateur viennent de la **v2**, pas de
la v3 :
- le titre affiche « decklabv2 » ;
- les onglets « Tableau » et « Utilitaires » viennent de `decklabv2/src/i18n.js` ;
- les « jetons » à côté des cartes et la barre latérale de réglages sont ceux de la v2.

La v3 est le labo actif ; la v2 est gelée (D6). Pour **chaque** point :
- dis s'il se produit en v2, en v3 ou dans les deux (OBSERVÉ, avec la page et le geste) ;
- dis où il vit dans le code ;
- propose une tranche.

Dis aussi, en question ouverte, quel labo l'opérateur doit utiliser au quotidien, et comment le rendre
évident : un titre, un lien, l'archivage de la v2.

| # | Signalement (mots de l'opérateur, résumés) | À instruire |
|---|---|---|
| I1 | Retirer les onglets dans l'enveloppe de la Bar. | Que remplace la barre d'onglets ? Un panneau par module existe déjà comme réglage (`barPanels`). Faut-il supprimer le mode enveloppe ou seulement les onglets ? Conséquences : clavier, ARIA, mesure. |
| I2 | Une surface révélée au curseur ne se cache pas quand il s'éloigne (exemple : le module de session). | Règles d'ouverture et de fermeture au survol, délai, focus clavier qui retient la Bar (`barFrame` dans `src/render/view.js`), le centre tenu (`held`, 8h). Liste des cas où une surface reste et dis si c'est voulu. |
| I3 | L'AppStack, les Contrôles et les Réglages ne se ferment pas sur un clic sur le bureau. | **Audit du focus complet** (§ 6, livrable FOCUS) : fermeture au clic extérieur, Échap, retour du focus, pile des surfaces par sortie, focus au pointeur (7k), conflits entre ces règles. |
| I4 | Retirer le trait séparateur entre les jetons et les cartes d'application. | Où est ce trait (v2 ? v3 ?), ce qu'il signifie, ce qui le remplace (un espace ? rien ?). |
| I5 | Revoir l'interface autour de la simulation (barre latérale, préréglages, etc.). Par défaut, un seul moniteur ; le second désactivé. | Inventaire de l'habillage de la v2 (barre latérale, préréglages, vérifications) et de la v3 (en-tête et relevé seulement). Ce que la v3 doit gagner. Le défaut « une sortie » touche la graine (`src/render/seed.js`), la QA (sections « deux sorties ») et la page Affichage. |
| I6 | Tâche de refonte des composants : boutons, bordures, puces, interrupteurs, glissières. Ils doivent s'éloigner de Material 3 de base et de caelestia-shell. | Livrable REDESIGN (§ 6). |
| I7 | Les jetons (modules Gnosix dans le Deck) se tiennent et se glissent jusqu'à la défausse avec l'anneau circulaire de maintien, réservé aux cartes d'application et aux fenêtres. On doit pouvoir les **déplacer et réordonner sans cet anneau**, et les **glisser du Deck vers la Bar** (et inversement ?). | Modèle des « modules » entre Deck et Bar : genres `deckmodule` et `module`, le contenant (`within`), la défausse. Conséquences sur J10, la scène, la QA et le shell réel (`DECK-MOD-01`). Questions ouvertes pour l'opérateur. |
| I8 | Une carte lâchée se déploie en fenêtre, mais la fenêtre déjà là attend **trop longtemps** avant de se retuiler. Le retuilage doit se voir, proprement, **avant** que la carte « touche le sol ». | Chronologie du vol (`src/motion`, `src/render/flights.js`), aperçu (`openHint`) et moment où le wm applique la disposition. Mesure (OBSERVÉ, images ou timings depuis la QA sans tête) et proposition de séquence. |

Ajoute au registre tout autre problème trouvé en chemin, en le marquant comme trouvé par l'audit.

---

## 5. Recherches (sous-agents conseillés)

**A. Cartographie du code v3.** Pour chaque module de `src/` : son rôle, ses entrées et sorties, ses
invariants, ses tests et ses contrôles de QA. Puis le graphe des imports et les zones sans test.

**B. v2 ↔ v3, comportement par comportement**, pour I1–I8 et les lignes ◐ et ✖ de `parite-v2.md`.

**C. Audit du focus et de la fermeture.**
- Lecture du code : `src/a11y/a11y.js`, les gestionnaires `keydown`, `pointerdown`, `click`, `pointerover`
  de `src/render/main.js`, et `barFrame`.
- Exécution sans tête : scénarios scriptés, captures, l'élément actif après chaque pas.
- Matrice surface × déclencheur (clic extérieur, Échap, perte du survol, ouverture d'une autre surface,
  changement de sortie) × résultat attendu et résultat observé.

**D. Design system.**
- Inventaire des composants du labo et des jetons de design (`src/render/tokens.js`).
- Écarts avec `gnosix.ds` (`~/Projects/gnosix.ds`).
- Ce qui rappelle Material 3 et caelestia-shell (`~/Projects/caelestia`, pour comparer
  seulement).
- Pistes de langage propre à Gnosix : la matière, la carte, le congé.

**E. DevOps.**
- La chaîne locale : build, tests, QA, graines de fuzz, captures, budgets.
- Les règles de commit et de push.
- La définition de « fait ».
- Ce qui manque pour une CI locale reproductible : script unique, conteneur figé (voir
  `tools/ci-container.sh` dans `gnosix`).

**F. Web (SOURCE-QUALIFIÉ, avec dates).** Hyprland (binds, groupes, `follow_mouse`, layer-shell et
`keyboard_interactivity`), WAI-ARIA APG (dialog, disclosure, menu, fermeture au clic extérieur, retour du
focus), conventions des centres de notifications sous Wayland, et références de systèmes de design qui
ne sont ni Material 3 ni caelestia.

---

## 6. Livrables

Tous dans `docs/prototypes/decklabv3/ops/` (dossier à créer), en Markdown, avec des données lisibles par
une machine dans `ops/data/`.

| Fichier | Contenu |
|---|---|
| `00-INDEX.md` | Le point d'entrée : chaque document, à quoi il sert, qui le met à jour, quand. |
| `STATUS.md` | L'état réel daté : ce qui marche (OBSERVÉ), les chiffres des tests et de la QA, les limites connues, les écarts avec le shell réel. |
| `ROADMAP.md` | Tranches proposées (8i et suivantes) : objectif, dépendances, critères d'acceptation, risques, taille relative. L'ordre est une **proposition** ; il dépend des décisions ouvertes. |
| `CAPABILITY_MATRIX.md` + `data/capabilities.json` | Capacité × (v2, v3, shell réel) × état (✅ ◐ ✖ ⇄) × preuve (test, contrôle de QA, `fichier:ligne`). Absorbe `parite-v2.md` sans la supprimer et dit lequel fait foi. |
| `ISSUES.md` + `data/issues.json` | Le registre : identifiant stable (`DL-NNN`), type (bogue, manque, refonte, dette, question), version touchée, reproduction, cause (classe de preuve), critère d'acceptation, tranche proposée, statut. I1–I8 y entrent d'abord. |
| `FOCUS-AUDIT.md` | La matrice du § 5 C, les conflits trouvés, un modèle cible du focus et de la fermeture (règles écrites, testables). |
| `REDESIGN-BRIEF.md` | I6 : inventaire, diagnostic (ce qui fait « Material 3 » ou « caelestia »), principes, 2 ou 3 directions de langage visuel, ce qui doit être décidé, et comment le mesurer (contraste, cibles, cohérence des jetons). |
| `DEVOPS.md` | La chaîne locale pas à pas ; un script unique proposé (décrit, **pas écrit dans `src/`**) ; branches, commits sans attribution, push explicite ; définition de « fait » ; captures ; graines ; budgets ; ce qui bloque l'automatisation. |
| `QA-STRATEGY.md` | Couches de test (node, QA, fuzz, contrôles vivants), couverture par capacité, zones sans test, contrôles instables connus et leur cause (exemple : l'horloge, réglé en 8h). |
| `DECISIONS.md` | Journal : les décisions prises (renvoi à leur source), puis les **questions ouvertes** numérotées (Q-NN), chacune avec options, conséquences et recommandation. Elles sont ordonnées pour que l'opérateur y réponde une à une. |
| `RISKS.md` | Les risques : technique, perte de temps, divergence entre le labo et le shell, dette. Pour chacun : probabilité, impact, parade. |
| `SOURCES.md` | Chaque source externe : titre, URL, date de consultation, ce qu'elle établit. |
| `tools/check_ops.py` | Vérifie la cohérence de la suite : identifiants uniques, renvois valides (une issue citée existe, une capacité citée existe, un chemin `fichier:ligne` existe), JSON conforme. C'est le **seul** code permis, sous `ops/tools/`, en Python standard. Il doit passer. |

---

## 7. Définition de « fini »

- Chaque signalement I1–I8 a une entrée complète dans `ISSUES.md`, avec la version touchée OBSERVÉE.
- Chaque affirmation porte sa classe de preuve ; aucune référence de code n'est sans `fichier:ligne`.
- `python3 ops/tools/check_ops.py` passe ; le build, les tests et la QA ont été relancés, et leurs chiffres
  sont dans `STATUS.md`.
- `DECISIONS.md` liste les questions ouvertes dans l'ordre où les poser.
- Aucun fichier hors de `docs/prototypes/decklabv3/ops/` n'a changé : `git status` le montre.
- Aucune attribution : un `grep -riE 'claude|anthropic|openai|gpt|generated by|co-authored'` sur `ops/`
  ne rend rien.

---

## 8. Rendu final à l'opérateur

Un message court qui contient :
1. **La liste des chemins absolus** de chaque livrable (un par ligne).
2. Trois à six lignes de synthèse : ce qui est le plus urgent et pourquoi.
3. Le nombre de questions ouvertes dans `DECISIONS.md` et la première à trancher.
4. Ce qui n'a **pas** pu être vérifié, et pourquoi.
5. La sortie de `git status --short` du worktree.
