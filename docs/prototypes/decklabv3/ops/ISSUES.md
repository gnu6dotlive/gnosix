# Registre des problèmes — decklab

**Date :** 2026-12-10. **Publié le 2026-12-10** (décision `Q-12` B) : chaque `DL` a son issue sur `gnu6dotlive/gnosix`,
label `decklab` (#45–#63). Ce registre reste la source ; l'issue en est la projection. **Source machine :** `data/issues.json`.

Un identifiant `DL-NNN` est stable : il ne change plus, même si le titre change. `I1`–`I8` sont les
signalements de l'opérateur ; les autres sont **trouvés par l'audit** et le disent.

## Tableau

| ID | Signal | Titre | Type | v2 | v3 | Tranche | Statut |
|---|---|---|---|---|---|---|---|
| **DL-001** | I1 | Retirer les onglets de l'enveloppe de la Bar | refonte | OBSERVÉ | OBSERVÉ | 8l | done (8l) |
| **DL-002** | I2 | Une surface ouverte au survol ne se ferme pas quand le pointeur s'éloigne | bogue | ABSENT | OBSERVÉ | 8i | done (8i) |
| **DL-003** | I3 | AppStack, Contrôles et Réglages ne se ferment pas sur un clic sur le bureau | bogue | OBSERVÉ | OBSERVÉ | 8i | done (8i) |
| **DL-004** | I4 | Retirer le trait séparateur entre les jetons et les cartes d'application | refonte | OBSERVÉ | ABSENT | 8l | done (8l) |
| **DL-005** | I5 | Revoir l'habillage de simulation ; une seule sortie par défaut | refonte | OBSERVÉ | OBSERVÉ | 8k | done (8k, 8s) |
| **DL-006** | I6 | Refonte des composants : boutons, bordures, puces, interrupteurs, glissières | refonte | OBSERVÉ | OBSERVÉ | 8r | done (8r) |
| **DL-007** | I7 | Les jetons se déplacent et se réordonnent sans l'anneau, et passent du Deck à la Bar | manque | OBSERVÉ | OBSERVÉ | 8j | done (8j) |
| **DL-008** | I8 | Le retuilage doit se voir avant que la carte touche le sol | bogue | OBSERVÉ | OBSERVÉ | 8m | done (8m) |
| **DL-009** | — | Textes « Attend : » périmés dans les Réglages | dette | ABSENT | OBSERVÉ | 8t | done (8t) |
| **DL-010** | — | AppStack : recherche, catégories, modes de la v2 | manque | OBSERVÉ | QUALIFIÉ | 8n | done (8n) |
| **DL-011** | — | Contrôles : macros, commandes et recherche de la v2 | manque | OBSERVÉ | ABSENT | 8o | done |
| **DL-012** | — | Notifications : règles par application, actions, groupement | manque | ABSENT | QUALIFIÉ | 8p | done (8p) |
| **DL-013** | — | Formes de cache de la v2 | manque | OBSERVÉ | ABSENT | 8q | done |
| **DL-014** | — | Modes de carte : rejoindre ou lancer | manque | OBSERVÉ | PARTIEL | 8q | done |
| **DL-015** | — | Deux labos, deux titres, un seul servi : la confusion est possible | dette | OBSERVÉ | OBSERVÉ | 8k | done (8k) |
| **DL-016** | — | Le nombre de contrôles de la QA dépend de la graine | dette | ABSENT | OBSERVÉ | 8t | done (8t) |
| **DL-017** | — | Pas de script de CI locale ni de conteneur figé | dette | ABSENT | OBSERVÉ | 8t | done (8t) |
| **DL-018** | — | Pas de comparaison visuelle ni d'instantané de l'arbre d'accessibilité | dette | ABSENT | OBSERVÉ | 8t | done (8t) |
| **DL-019** | — | La v3 n'est pas servie ; `deck.lab.local` sert encore la v2 | dette | OBSERVÉ | OBSERVÉ | 8k | done (8k) |
## Les signalements, un par un

Chaque entrée donne : la reproduction (page et geste), la cause avec sa classe et ses références, le
critère d'acceptation, et la tranche proposée. Une cause `OBSERVÉ` a été reproduite ici le 2026-12-10 ;
une cause `QUALIFIÉ` est lue dans le code, avec `fichier:ligne`.

### DL-001 — Retirer les onglets de l'enveloppe de la Bar

**Signalement :** I1. **Type :** refonte. **Statut :** done (8l). **Tranche :** 8l. **Issue :** #45.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** Ouvrir un module de la Bar (survol ou clic) et lire la rangée d'onglets de l'enveloppe.

**Cause (QUALIFIÉ).** L'enveloppe affiche la rangée d'onglets quand `prefs.barPanels === 'envelope'` (défaut). La v2 nommait ses onglets « Tableau » et « Utilitaires » ; la v3 « Agenda » et « Réglages rapides ». Le réglage « Un par module » existe déjà.

**Références.** `v3:src/render/bar.js:24` · `v3:src/render/main.js:63` · `v3:src/render/settings.js:75` · `v2:src/i18n.js:131`.

**Critère d'acceptation.** Par défaut, aucune rangée d'onglets ; chaque module ouvre son panneau. Si l'enveloppe reste, ses onglets sont un choix explicite. Le clavier, l'ARIA (tablist/tabpanel) et la mesure suivent ; la QA couvre les deux modes.

### DL-002 — Une surface ouverte au survol ne se ferme pas quand le pointeur s'éloigne

**Signalement :** I2. **Type :** bogue. **Statut :** done (8i). **Tranche :** 8i. **Issue :** #46.

**Versions :** v2 ABSENT · v3 OBSERVÉ.

**Reproduction.** Amener le pointeur au bord de l'écran pour révéler la Bar, survoler le module Session (l'enveloppe s'ouvre), puis déplacer le pointeur au centre et attendre 2,7 s. La v3 garde l'enveloppe et la Bar ; la v2 (même geste) referme.

**Cause (OBSERVÉ).** `barFrame` ne retient la Bar que pour un focus clavier (`:focus-visible`). Le focus au pointeur (7k) programme `.focus()` sur le module et Chromium le marque `:focus-visible` : `focusIn` reste vrai, donc `target=1` et l'enveloppe ne se ferme jamais. Observé : `fv:true` après le départ du pointeur, `env:true`, `barShow:1`. En v2, la politique `leave` referme (observé `bar:null`).

**Références.** `v3:src/render/view.js:333` · `v3:src/render/view.js:336` · `v3:src/render/main.js:409` · `v3:src/render/main.js:176` · `v2:src/ui/05-bar.js:39`.

**Critère d'acceptation.** Une enveloppe ouverte au survol se ferme après `barHideMs`, focus au pointeur ou non ; seule une touche (focus clavier réel) la retient. Un test QA survole, s'éloigne et vérifie la fermeture ; le focus rendu reste correct.

### DL-003 — AppStack, Contrôles et Réglages ne se ferment pas sur un clic sur le bureau

**Signalement :** I3. **Type :** bogue. **Statut :** done (8i). **Tranche :** 8i. **Issue :** #47.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** Ouvrir l'AppStack (carte Applications ou Ctrl+Espace), le panneau Réglages (carte Réglages) ou la page Contrôles, puis cliquer sur le bureau vide. La surface reste ; Échap la ferme et rend le focus.

**Cause (QUALIFIÉ).** Le gestionnaire `click` de la v3 ne traite que `[data-entity]` ; aucun `pointerdown` ne ferme une surface hors de sa cible. Échap passe par la pile `surfaceStack`. La v2 applique une politique par surface (`policyPress`) mais ses défauts AppStack/Contrôles/Réglages sont `persist`.

**Références.** `v3:src/render/main.js:340` · `v3:src/a11y/a11y.js:71` · `v2:src/ui/00-core.js:53` · `v2:src/ui/03-surfaces.js:167`.

**Critère d'acceptation.** Un clic hors d'une surface la ferme (au moins les surfaces transitoires et le panneau du Deck, conformément à DECK-PANEL-01) ; le clic fait aussi son propre travail ; le focus revient à l'origine ; Échap garde son ordre. La QA couvre chaque surface.

### DL-004 — Retirer le trait séparateur entre les jetons et les cartes d'application

**Signalement :** I4. **Type :** refonte. **Statut :** done (8l). **Tranche :** 8l. **Issue :** #48.

**Versions :** v2 OBSERVÉ · v3 ABSENT.

**Reproduction.** Regarder le Deck de la v2 : deux `.sep` séparent la main de la cache et les jetons des modules. La v3 n'en dessine aucun (0 `.sep`).

**Cause (QUALIFIÉ).** La v2 insère des items `sep` dans la liste du Deck, dimensionnés et dessinés ; la v3 aligne cartes, cartes-modules et cache sans séparateur.

**Références.** `v2:src/ui/02-deck.js:24` · `v2:src/ui/02-deck.js:28` · `v2:src/ui/02-deck.js:112`.

**Critère d'acceptation.** Décider ce qui remplace le trait (rien, un espace nommé, ou un trait de matière) et l'appliquer à la v2 d'archive ou à la v3 selon la décision ; aucun séparateur ne réapparaît par accident dans la v3.

### DL-005 — Revoir l'habillage de simulation ; une seule sortie par défaut

**Signalement :** I5. **Type :** refonte. **Statut :** done (8k, 8s). **Tranche :** 8k, 8s. **Issue :** #49.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** Comparer les deux labos : la v2 montre un inspecteur latéral (six préréglages, réglages vivants) et démarre avec deux sorties ; la v3 n'a que l'en-tête et le relevé, et démarre aussi avec deux sorties.

**Cause (QUALIFIÉ).** La v3 a supprimé l'inspecteur avec la réécriture ; son seul habillage est `h1` + `#ro`. La graine crée `main` et `side` ; la QA et la page Affichage supposent deux sorties.

**Références.** `v2:template.html:412` · `v2:src/ui/10-inspector.js:61` · `v3:template.html:234` · `v3:src/render/seed.js:25`.

**Critère d'acceptation.** Une seule sortie au démarrage ; la page Affichage permet d'activer la portrait (et « aucune ») ; la QA paramètre le nombre de sorties. L'habillage de simulation est décidé : rien, une page Labo dans les Réglages, ou un inspecteur.

**Implémentation 8s (2026-12-10, QUALIFIÉE).** `Q-06` C et `Q-17`. Une barre latérale fine à droite de la scène (`v3:template.html:364`), hors des sorties : les vérifications de `decklab.checks()` (une peinture, deux fois par seconde, seulement ouvertes ; `v3:src/render/main.js:2002`) et six préréglages (`v3:src/lab/presets.js:12`) : Gnosix, Master, Bar en haut (v2), Bar toujours là, Cache par app, Panneaux au clic (v3), appliqués d'un coup (`v3:src/render/main.js:2031`), la langue, le mouvement réduit, « Ne pas déranger » et les listes gardés ; celui en vigueur marqué. Réglages › Labo, sous À propos (`v3:src/render/settings.js:174`) : le mouvement réduit (système ou toujours), l'aide, Réinitialiser, Copier et le JSON. Les réglages et le côté de la Bar sont gardés d'une session à l'autre, une valeur fausse jetée. F6 passe du shell à la barre latérale. Limites : Tuiles, Éventail, Tarot ; le modificateur et les guides de la v2. La sortie unique est faite en 8k.

### DL-006 — Refonte des composants : boutons, bordures, puces, interrupteurs, glissières

**Signalement :** I6. **Type :** refonte. **Statut :** done (8r, revue visuelle acceptée le 2026-12-10). **Tranche :** 8r. **Issue :** #50.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** Comparer les contrôles des Réglages et de l'enveloppe aux contrats gnosix.ds et à caelestia.

**Cause (QUALIFIÉ).** Interrupteur 34×20 à pastille, segmenté à fond plein et sélection pilule, bouton primaire plein, glissière native `accent-color` : une grammaire proche de Material 3. caelestia ajoute StateLayer, radiusMorph et Material Symbols. gnosix.ds demande Anthracite/Shell White + Orange/Vert/Bleu, Space Grotesk, une seule autorité de courbure, pas de trait de shell indépendant.

**Références.** `v3:src/render/tokens.js:4` · `v3:template.html:77` · `v3:template.html:132` · `v3:template.html:143` · `ds:core/TOKENS.json:1` · `cael:shell/components/controls/ButtonBase.qml:1`.

**Critère d'acceptation.** Une direction visuelle choisie ; les composants ne tirent que des jetons ; les paires de contraste, les cibles 24/32 px et la cohérence des rayons sont mesurées ; aucune transition CSS.

**Implémentation 8r (2026-12-10, QUALIFIÉE et revue visuellement acceptée par l'opérateur).** La langue générale « Matière et congé » creuse le segmenté et l'interrupteur, relève le bouton primaire, façonne les puces en grains et remplace le contour de focus par un congé lumineux. Fenêtres, Mouvements et Contrôles prennent la voix Instrument. Anthracite + Orange Signal ; rayons 6/6/20 px ; toutes les couleurs et courbures fixes passent par `tokens.js`. Mesures : 149 tests Node, 920/920, 919/919, 920/920 ; polices résolues dans Chromium ; `check_ops` vert. Captures revues : `85-controls.png` et `84-rule-calc.png`.

### DL-007 — Les jetons se déplacent et se réordonnent sans l'anneau, et passent du Deck à la Bar

**Signalement :** I7. **Type :** manque. **Statut :** done (8j). **Tranche :** 8j. **Issue :** #51.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** v2 : saisir un jeton de module ; la défausse et son anneau apparaissent (observé), et le jeton ne peut être déposé ni sur un bureau ni sur la Bar. v3 : presser et maintenir une carte-module ; rien ne se lève (observé), et aucun déplacement Deck↔Bar n'existe.

**Cause (OBSERVÉ).** En v2, tout objet saisi ouvre la défausse (anneau) et `targetAt` renvoie `null` pour un module hors du Deck : il ne peut que se réordonner. En v3, `pointerdown` exige `.deck .card` avec `data-kind="card"` ; `deckmodule` est exclu, et les types `module` (`within: bar`) et `deckmodule` (`within: deck`) ne partagent pas de contenant.

**Références.** `v2:src/ui/07-gesture.js:54` · `v2:src/ui/07-gesture.js:102` · `v2:src/ui/03-surfaces.js:209` · `v3:src/render/main.js:479` · `v3:src/scene/kinds.js:7`.

**Critère d'acceptation.** Décider le modèle (un type `module` à contenant Deck|Bar, ou deux types avec une transaction de déplacement). Les modules se déplacent et se réordonnent sans anneau ; seul l'anneau des cartes/fenêtres reste ; Deck→Bar et retour sont une transaction ; la scène, `KINDS`, `tx`, la QA et le shell (DECK-MOD-01) suivent.

**Fait (2026-12-10, 8j).** `Q-07` B : deux types et `module.convert` ; `module.place` réordonne ; le geste porte le module dès le jeu de clic, sans anneau ; QA « tranche 8j » et `tests/modules.test.js`. La place est gardée par sortie (`decklabv3.modules`) ; Réglages › Deck la rétablit. Vérification : 919/919 (2026), 918/918 (7), 919/919 (99).

### DL-008 — Le retuilage doit se voir avant que la carte touche le sol

**Signalement :** I8. **Type :** bogue. **Statut :** done (8m). **Tranche :** 8m. **Issue :** #52.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** v2 : lâcher une carte de la main sur le bureau et échantillonner les fenêtres existantes, le vol et la nouvelle fenêtre ; v3 : le même geste, en échantillonnant les rectangles à t+0, +30, +160 et +260 ms.

**Cause (OBSERVÉ).** v3 OBSERVÉ : la fenêtre est ouverte à la libération ; les fenêtres existantes se retuilent à la première image (~30 ms, w1 542→268 px), la nouvelle reste cachée, le vol dure 320 ms ; rien ne bouge après l'atterrissage. v2 OBSERVÉ : le vol dure ~350 ms ; à t+350 la nouvelle fenêtre w7 apparaît et w2 se retuile (371→183 px) au même instant ; à t+0, +40, +100 et +200 rien n'a bougé. La v2 attend donc l'atterrissage, ce que l'opérateur décrit.

**Références.** `v3:src/render/main.js:600` · `v3:src/render/main.js:603` · `v3:src/motion/motion.js:167` · `v2:src/ui/07-gesture.js:180`.

**Critère d'acceptation.** Le retuilage des fenêtres existantes commence à la libération et se voit avant l'atterrissage (immédiat ou sur une motion déclarée de 120–160 ms) ; la nouvelle fenêtre n'apparaît qu'à l'atterrissage ; la QA mesure les deux instants.

### DL-009 — Textes « Attend : » périmés dans les Réglages

**Trouvé par l'audit.** **Type :** dette. **Statut :** done (8t). **Tranche :** 8t. **Issue :** #53.

**Versions :** v2 ABSENT · v3 OBSERVÉ.

**Reproduction.** Lire `WAITS` dans `settings.js` : la page Langue dit encore que la v3 n'est qu'en français, la page Applications que l'AppStack attend.

**Cause (QUALIFIÉ).** Les tranches 8b et 7g ont livré ces fonctions sans mettre à jour les textes d'attente. Ils ne sont plus affichés (les pages ont un corps réel), mais restent une affirmation fausse dans le code.

**Références.** `v3:src/render/settings.js:35` · `v3:src/render/settings.js:37`.

**Critère d'acceptation.** Chaque entrée de `WAITS` décrit ce qui manque encore ; un contrôle de la QA ou de `check_ops.py` signale une attente qui contredit une capacité ✅.

**Implémentation 8t (2026-12-10, QUALIFIÉE).** Les entrées de Langue (la région, la disposition du clavier) et de Comportement (les délais du maintien, de la saisie et du dépôt, fixes dans le labo) n'étaient jamais affichées : elles le sont, sous les réglages réels de leurs pages, et disent ce qui manque encore. Un test node (`tests/settings.test.js`) refuse une entrée qu'aucune page n'affiche et une page en construction sans entrée ; le repli « Contrôles sans table » (jamais atteint dans le labo, il affichait « Attend : undefined » en test) est retiré.

### DL-010 — AppStack : recherche, catégories, modes de la v2

**Trouvé par l'audit.** **Type :** manque. **Statut :** done (8n). **Tranche :** 8n. **Issue :** #54.

**Versions :** v2 OBSERVÉ · v3 QUALIFIÉ (8n).

**Reproduction.** Comparer les deux AppStack : la v2 cherche, filtre par catégorie et propose des modes ; la v3 liste les applications absentes avec deux boutons d'armement.

**Cause (QUALIFIÉ).** `renderAppStack` ne dessine qu'une liste plate. Le shell revendique la recherche, les modes et les catégories (STATUS).

**Références.** `v2:src/ui/04-panels.js:21` · `v2:src/ui/04-panels.js:23` · `v3:src/render/view.js:441`.

**Critère d'acceptation.** Recherche au clavier, catégories et modes dans l'AppStack ; les noms et les cibles suivent ; la QA couvre l'ouverture, la recherche et l'armement depuis un résultat.

**Implémentation 8n (2026-12-10, QUALIFIÉE).** La parité est écrite avant le code (`ROADMAP.md`, N1–N12). `v3:src/appstack/search.js` porte du shell les modes `@`, le score flou et les sections ; `v3:src/render/view.js:536` dessine tout le catalogue en cartes, avec le rail des quatre couleurs de la v2, la marque « armée » (« ouverte » par réglage, `Q-13`) et les actions de carte ; `main.js` (`stackKey`, `startStackDrag`, `launchFromStack`) porte les gestes et le clavier. La QA « tranche 8n » couvre chaque invariant ; la section 7g est réécrite sur le nouveau modèle. Le désarmement par glisser dans l'AppStack (v2), d'abord empêché par `Q-02` A, est rendu par `Q-14` : un réglage activé par défaut garde l'AppStack ouvert à l'appui sur la main.

### DL-011 — Contrôles : macros, commandes et recherche de la v2

**Trouvé par l'audit.** **Type :** manque. **Statut :** done (8o). **Tranche :** 8o. **Issue :** #55.

**Versions :** v2 OBSERVÉ · v3 ABSENT.

**Reproduction.** Comparer les pages Contrôles : la v2 a des macros (jokers), des commandes et une recherche dans la table ; la v3 a la table, l'enregistrement et les écarts.

**Cause (QUALIFIÉ).** La table de la v3 est une seule source pour les touches, la page et le bloc signé, mais elle ne connaît que des actions simples.

**Références.** `v2:src/ui/06-actions.js:40` · `v3:src/controls/controls.js:1`.

**Critère d'acceptation.** Décider si les macros entrent dans la table (action composée, pas à pas) ou restent hors du labo ; si elles entrent, la signature et les écarts les couvrent.

**Implémentation 8o (2026-12-10, QUALIFIÉE).** `Q-16` : comme la v2, joker compris. Les macros sont des actions de la table (`kind: 'macro'`), refusées si une étape est inconnue ou est une macro (`v3:src/controls/controls.js:179`) ; leur ligne est un seul `exec` sans repli. Jouées pas à pas (`runMacro`, `v3:src/render/main.js:1755`), éditées dans Réglages › Contrôles avec les commandes et les lanceurs (`v3:src/render/settings.js:254`), cherchées dans la table (`filterTable`). Le joker est une carte de la main, clé `joker:<macro>` : clic, fiche, dépôt sur le bureau. Les raccourcis des lanceurs, commandes et macros agissent dans le labo (`runAction`). `tests/macros.test.js` et la QA « tranche 8o » (O1–O10). Les reçus de la v2 restent absents de la v3.

### DL-012 — Notifications : règles par application, actions, groupement

**Trouvé par l'audit.** **Type :** manque. **Statut :** done (8p). **Tranche :** 8p. **Issue :** #56.

**Versions :** v2 ABSENT (corrigé le 2026-12-10 : la v2 dit elle-même « Attend : les règles par application », `v2:src/i18n.js:150`) · v3 QUALIFIÉ (8p) · shell QUALIFIÉ.

**Reproduction.** Le centre de la v3 n'a que « Ne pas déranger », « Tout effacer » et une liste ; le shell a des règles par application (la v2, non).

**Cause (QUALIFIÉ).** `notify.js` gère une liste unique ; les préférences par application et les actions dans une notification ne sont pas modélisées.

**Références.** `v3:src/notify/notify.js:1` · `v3:src/render/bar.js:55`.

**Critère d'acceptation.** Règles par application (afficher, silencieux, toast), actions et groupement ; le shell reste la référence (STATUS : service `org.freedesktop.Notifications`).

**Implémentation 8p (2026-12-10, QUALIFIÉE).** La parité est écrite avant le code (`ROADMAP.md`, P1–P9), d'après le shell (`gnos-notifications`), puisque la v2 n'a rien de cela. `v3:src/notify/notify.js` : `admit`, `toastable`, `pairActions`, `invokeAction`, `groupNotices`, `dismissGroup` ; le centre groupé dans `bar.js`, les actions sur le toast, la page Réglages › Notifications. `tests/notify-rules.test.js` reprend les cas du shell ; la QA « tranche 8p » couvre chaque invariant.

### DL-013 — Formes de cache de la v2

**Trouvé par l'audit.** **Type :** manque. **Statut :** done (8q). **Tranche :** 8q. **Issue :** #57.

**Versions :** v2 OBSERVÉ · v3 ABSENT.

**Reproduction.** La v3 n'a qu'une pile ; la v2 offre `pile`, `perApp`, `sleeve`, `spines`, `row`.

**Cause (QUALIFIÉ).** La cache de la v3 est une seule carte empilée avec un compte ; le dessin de la poche existe déjà.

**Références.** `v2:src/ui/02-deck.js:44` · `v3:src/render/view.js:264`.

**Critère d'acceptation.** Choisir les formes à porter (au moins `pile` et `perApp`), les exposer dans Réglages › Deck, les mesurer et les couvrir par la QA.

**Implémentation 8q (2026-12-10, QUALIFIÉE).** `Q-15` : « Un paquet » ou « Une pile par app », chaque pile avec sa fiche ; `sleeve`, `spines`, `row` non portés. `v3:src/scene/stash.js:17` (`stashPiles`, la logique de `stashItems` de la v2) ; la transaction topologique `stash.piles` (`v3:src/tx/tx.js:255`) ; `syncStash` et `stashFor` (`v3:src/render/main.js:1502`) ; la fiche d'une pile (`v3:src/render/view.js:593`) ; le contrôle vivant « cache : ses piles suivent sa forme ». `tests/stash.test.js` et la QA « tranche 8q » (S1–S8).

### DL-014 — Modes de carte : rejoindre ou lancer

**Trouvé par l'audit.** **Type :** manque. **Statut :** done (8q). **Tranche :** 8q. **Issue :** #58.

**Versions :** v2 OBSERVÉ · v3 PARTIEL.

**Reproduction.** La fiche de la v3 offre Ouvrir / Nouvelle fenêtre ; la v2 a un mode par carte (rejoindre l'instance existante ou lancer).

**Cause (QUALIFIÉ).** `act` ouvre toujours ; il ne choisit pas entre rejoindre une fenêtre existante et en créer une.

**Références.** `v2:src/ui/06-actions.js:1` · `v3:src/render/main.js:357`.

**Critère d'acceptation.** Un mode par carte (ou une règle par application) décide rejoindre/lancer ; la fiche et le clic gauche le suivent ; la QA couvre les deux.

**Implémentation 8q (2026-12-10, QUALIFIÉE).** La décision J1 de la v2, telle quelle : le mode appartient à l'app (toutes ses cartes, repris à l'armement), rejoindre par défaut, Maj+clic lance. `joinTarget` (`v3:src/render/main.js:1538`) suit l'ordre de `joinOrLaunch` ; la fiche montre deux éléments radio qui la gardent ouverte (`v3:src/render/view.js:143`) ; la marque « + » d'une carte en mode lancer. QA « tranche 8q » (C1–C4).

### DL-015 — Deux labos, deux titres, un seul servi : la confusion est possible

**Trouvé par l'audit.** **Type :** dette. **Statut :** done (8k). **Tranche :** 8k. **Issue :** #59.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Reproduction.** `decklabv2.html` affiche « decklabv2 » et reste le fichier servi par `deck.lab.local` ; `decklabv3.html` affiche « decklabv3 ». Les captures de l'opérateur venaient de la v2.

**Cause (OBSERVÉ).** Les deux pages se ressemblent ; le titre est le seul marqueur. La v2 est gelée (D6) mais reste la référence servie.

**Références.** `v2:template.html:6` · `v3:template.html:234`.

**Critère d'acceptation.** Un seul labo quotidien, nommé et annoncé ; l'autre est marqué archive (titre, bandeau, lien) ; la QA ou le déploiement ne peut plus confondre les deux.

### DL-016 — Le nombre de contrôles de la QA dépend de la graine

**Trouvé par l'audit.** **Type :** dette. **Statut :** done (8t). **Tranche :** 8t. **Issue :** #60.

**Versions :** v2 ABSENT · v3 OBSERVÉ.

**Reproduction.** `QA_FUZZ_SEED=2026` donne 737/737 ; `QA_FUZZ_SEED=7` et `99` donnent 736/736, sans échec.

**Cause (HYPOTHÈSE).** `live()` ajoute un contrôle par ligne de `decklab.checks()` ; une ligne de profil de rail peut manquer quand une Bar est entièrement cachée à la fin du fuzz. Le total varie donc d'une unité. Aucun contrôle n'échoue.

**Références.** `v3:qa/run.cjs:29` · `v3:qa/run.cjs:1093`.

**Critère d'acceptation.** Le total est stable (une ligne toujours présente, ou un total annoncé par section) ; `STATUS.md` et `QA-STRATEGY.md` donnent les totaux observés.

**Implémentation 8t (2026-12-10, QUALIFIÉE).** La cause est confirmée dans le code : `view.checks()` n'ajoutait « contour régulier côté Bar » que si la Bar avait un profil. Les lignes sont désormais les mêmes à chaque appel (une ligne sans rien à mesurer est là, sans erreur). En chemin, deux contrôles « paint » échouaient quand la minute tournait : la largeur de l'horloge changeait avec ses chiffres, et sa taille mesurée est une topologie. L'horloge a des chiffres à chasse fixe (`tabular-nums`) : sa largeur ne bouge plus, la Bar non plus. Une sortie allumée mesure son horloge tout de suite, plus au tic suivant.

### DL-017 — Pas de script de CI locale ni de conteneur figé

**Trouvé par l'audit.** **Type :** dette. **Statut :** done (8t). **Tranche :** 8t. **Issue :** #61.

**Versions :** v2 ABSENT · v3 OBSERVÉ.

**Reproduction.** La chaîne est trois commandes manuelles ; `tools/ci-container.sh` n'existe pas dans ce worktree.

**Cause (OBSERVÉ).** Le chemin du navigateur est codé en dur (avec un argv de secours), la graine est une variable d'environnement, et rien n'exécute build + tests + QA + `check_ops.py` d'un seul tenant.

**Références.** `v3:qa/run.cjs:6`.

**Critère d'acceptation.** Un script décrit (et, quand l'opérateur l'autorise, écrit hors de `src/`) exécute build, tests, QA sur trois graines et `check_ops.py`, avec un code de sortie unique ; les dépendances sont figées ou conteneurisées.

**Implémentation 8t (2026-12-10, QUALIFIÉE).** `tools/ci.sh` exécute build, tests node, QA sur 2026, 7 et 99 et `check_ops.py`, avec un seul code de sortie et un résumé par étape ; il affiche les versions de node, python, Playwright et Chromium. Le navigateur et Playwright se passent par `DECKLAB_CHROME` et `DECKLAB_PLAYWRIGHT` (lus aussi par `qa/run.cjs`), les sorties par `DECKLAB_QA_OUT`. Limite : pas de conteneur, les versions sont notées, pas figées.

### DL-018 — Pas de comparaison visuelle ni d'instantané de l'arbre d'accessibilité

**Trouvé par l'audit.** **Type :** dette. **Statut :** done (8t). **Tranche :** 8t. **Issue :** #62.

**Versions :** v2 ABSENT · v3 OBSERVÉ.

**Reproduction.** La QA écrit des captures (`qa-out/*.png`) mais ne les compare jamais ; aucun instantané ARIA n'est conservé.

**Cause (QUALIFIÉ).** Les contrôles sont géométriques et sémantiques, pas perceptuels ; une régression de rendu ou de nom accessible peut passer.

**Références.** `v3:qa/run.cjs:28`.

**Critère d'acceptation.** Décider d'une baseline (pixels ou structure ARIA) et de sa tolérance ; sinon, l'écrire comme limite dans STATUS et RISKS.

**Implémentation 8t (2026-12-10, QUALIFIÉE).** `Q-18` : la baseline est l'arbre ARIA. La QA ouvre un labo neuf dans son propre contexte et compare exactement l'arbre de la sortie, de la fiche d'une carte, de l'AppStack, des Réglages et de la barre latérale à `qa/aria/*.yml` (l'heure normalisée) ; un écart échoue et écrit l'arbre vu à côté des captures ; `QA_ARIA_UPDATE=1` réécrit la baseline, à relire avant de la committer. Les pixels ne sont pas comparés (limite écrite dans `STATUS.md` et `RISKS.md`).

### DL-019 — La v3 n'est pas servie ; `deck.lab.local` sert encore la v2

**Trouvé par l'audit.** **Type :** dette. **Statut :** done (8k). **Tranche :** 8k. **Issue :** #63.

**Versions :** v2 OBSERVÉ · v3 OBSERVÉ.

**Avancement (2026-12-10).** `deck.lab.local` sert `decklabv3.html` (labctl apply + verify). Restent pour 8k : un contrôle de pile qui l'affirme, la v2 marquée archive.

**Reproduction.** La pile `lab-decklab` servait `docs/prototypes/decklabv2.html` ; la page v3 n'existe que dans le worktree.

**Cause (OBSERVÉ).** Le déploiement n'a pas été repointé vers la v3 ; c'est une décision d'opérateur, pas un défaut du labo.

**Critère d'acceptation.** Décider le labo servi ; si la v3, la pile sert `decklabv3.html`, le titre et le lien le disent, et un contrôle de la pile le vérifie.

