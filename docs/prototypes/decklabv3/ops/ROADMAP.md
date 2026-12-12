# Feuille de route — tranches 8i et suivantes

**Date :** 2026-12-10. **Statut :** décidée — les douze questions de
`DECISIONS.md` ont reçu leur réponse le 2026-12-10 ; chaque tranche porte la sienne ci-dessous. Les tailles sont
relatives (S ≈ une session, M ≈ deux ou trois, L ≈ une campagne).

**Ce qui est déjà fait :** tranches 7a–8h (voir `revue/04-architecture.md`). Les tranches ci-dessous
ne rouvrent aucune décision prise.

## Vue d'ensemble

Ordre d'exécution : de haut en bas. 8n → 8p → 8q → 8o suit `Q-11` A. 8i (focus) reste la première :
c'est elle qui rend le labo utilisable au quotidien.

| Tranche | Titre | Dépend de | Taille | Ferme |
|---|---|---|---|---|
| **8i** | Focus et fermeture : une seule autorité | `Q-02`, `Q-03` | M | `DL-002`, `DL-003` |
| **8m** | Chronologie du lancer et du retuilage | `Q-09` | S | `DL-008` |
| **8l** | Enveloppe sans onglets, séparateur décidé | `Q-04`, `Q-10` | S | `DL-001`, `DL-004`, `DL-009` |
| **8k** | Une sortie par défaut ; un seul labo quotidien | `Q-01`, `Q-05` | M | `DL-005`, `DL-015`, `DL-019` |
| **8j** | Modules entre Deck et Bar, sans anneau | `Q-07` | L | `DL-007` |
| **8r** | Refonte des composants | `Q-08` | L | `DL-006` |
| **8n** | AppStack : recherche, catégories, modes | `Q-11` | M | `DL-010` |
| **8p** | Notifications : règles par application | `Q-11` | M | `DL-012` |
| **8q** | Formes de cache, modes de carte | `Q-11` | M | `DL-013`, `DL-014` |
| **8o** | Contrôles : macros et commandes | `Q-11` | M | `DL-011` |
| **8s** | Habillage de simulation (page Labo) | `Q-06` | M | complète `DL-005` |
| **8t** | Outillage : CI locale, textes, totaux, baseline | — | S | `DL-016`, `DL-017`, `DL-018`, `DL-009` |
| **8u** | Rubrique « ★ Jokers » de l'AppStack | `Q-16`, `Q-19` | S | lève la limite de 8o |
| **8v** | Deck : forme des cartes, éventail | `Q-17`, `Q-20` | M | `WAITS.deck` ; préréglages Tuiles, Éventail, Tarot |
| **8w** | Focus et fiches : champ rempli, surfaces à la saisie | `Q-02`, `Q-14` | S | les ◐ de `parite-v2.md` (focus au pointeur, fiches) |
| **8x** | Dictée : la carte du micro et sa bulle | `Q-07`, `Q-21` | M | `WAITS.dictation` ; le ◐ « la carte Dictée » de `parite-v2.md` |
| **8y** | « Master » entier : `follow_mouse`, fenêtres inactives voilées | `Q-17`, `Q-22` | S | la limite de 8s (« Master ») |
| **8z** | Le second écran : forme et côté | `Q-05`, `Q-23` | S | le ◐ « Deux sorties » de `parite-v2.md` |
| **9a** | Le Super du labo et ses tracés | `Q-24`, `Q-25` | M | la limite de 8s (modificateur, guides) |
| **9b** | Les reçus du bloc | — | S | la limite de 8g et 8o (les reçus) |
| **9c** | Aucun liseré de bord : chaque sens a son signe | `Q-26`, `Q-27`, `Q-28` | S | gnosix.ds #1 (forge), D4 amendée |
| **9d** | Le col : l'enveloppe se tient à son module | `Q-29`, `Q-30` | S | gnosix.ds #1, 2 ; une régression de la v3 sur la v2 et le shell |

---

## 8i — Focus et fermeture : une seule autorité

**Décidé (2026-12-10).** Q-02 A (toutes les surfaces ferment au clic extérieur), Q-03 A (seule une touche retient).

**Objectif.** Le pointeur ne retient plus une surface ; un clic extérieur ferme ; Échap agit sur la
sortie qui a le clavier. C'est la tranche qui rend le labo utilisable au quotidien.

**Dépendances.** `Q-02` (quelles surfaces ferment au clic extérieur) et `Q-03` (le survol doit-il
fermer malgré le focus au pointeur). Aucune dépendance de code.

**Critères d'acceptation.**
- `focusBy` (`'ptr'` / `'kb'`) est la seule autorité ; `:focus-visible` ne retient plus la Bar.
- Une enveloppe ouverte au survol se ferme après `barHideMs` même si le pointeur a donné le focus au
  module.
- Un clic hors surface ferme le sommet de la pile de la sortie visée, et le clic fait son travail
  (ou est consommé sur un élément du shell).
- Échap ferme la pile de la sortie qui a le clavier, pas celle du pointeur.
- Un test QA par surface (fiche, enveloppe, AppStack, panneau, toast) et un test pour le conflit de
  sortie.
- Aucun changement de surface pendant un geste.

**Risques.** Toucher au focus au pointeur peut régresser la QA 7k (survol, épinglage, portée). Le
modèle cible doit être écrit avant le code (`FOCUS-AUDIT.md`, § « Modèle cible »).

**Taille : M.**

## 8m — Chronologie du lancer et du retuilage

**Décidé (2026-12-10).** Q-09 A — motion de disposition de 120–160 ms, finie avant l'atterrissage ; durée réglable.

**Objectif.** Le retuilage des fenêtres existantes se voit **avant** que la carte touche le sol, et
la nouvelle fenêtre n'apparaît qu'à l'atterrissage.

**Dépendances.** `Q-09` (immédiat ou motion courte). L'état v3 est déjà bon sur le **moment** ; il
reste à décider si le saut doit être animé.

**Critères d'acceptation.**
- Les fenêtres existantes commencent à se retuiler à la libération (première image) ou sur une motion
  déclarée de 120–160 ms.
- La nouvelle fenêtre reste cachée jusqu'à l'atterrissage du vol (320 ms).
- La QA échantillonne les deux instants et échoue si le retuilage arrive après l'atterrissage.
- Le mode réduit reste une image.

**Risques.** Une motion de disposition peut entrer en conflit avec la règle « un objet, un vol » ;
il faut la déclarer comme une motion de disposition, pas comme un vol d'objet.

**Taille : S.**

## 8l — Enveloppe sans onglets, séparateur décidé

**Décidé (2026-12-10).** Q-04 B — une seule enveloppe sans onglets, contenu suivant le module ; Q-10 C — réglage, espace nommé par défaut, sillon de matière en option.

**Objectif.** Retirer les onglets de l'enveloppe (I1), décider ce qui remplace le trait de la v2
(I4), et corriger les textes d'attente périmés (`DL-009`).

**Dépendances.** `Q-04` (enveloppe sans onglets, un panneau par module, ou suppression), `Q-10`
(rien / espace / trait de matière).

**Critères d'acceptation.**
- Par défaut, aucune rangée d'onglets ; un module ouvre son panneau.
- Le clavier, l'ARIA et la mesure suivent les deux modes si l'enveloppe reste un choix.
- Aucun séparateur ne réapparaît par accident ; la décision est écrite et, si elle touche la v2
  d'archive, appliquée là où elle est visible.
- Les textes « Attend : » ne contredisent plus une capacité ✅.

**Risques.** L'enveloppe est aussi le centre de notifications (`openCentre`) ; retirer les onglets
peut casser l'accès au centre. Le mode « un par module » avait déjà un trou (l'onglet Notifications),
corrigé en 8h ; le vérifier à nouveau.

**Taille : S.**

## 8k — Une sortie par défaut ; un seul labo quotidien

**Décidé (2026-12-10).** Q-01 A (v3 labo quotidien, v2 marquée archive), Q-05 A (une sortie par défaut) ; Q-12 B — `deck.lab.local` sert la v3.

**Objectif.** Démarrer avec une seule sortie, offrir la portrait dans Affichage, et lever la
confusion v2/v3.

**Dépendances.** `Q-01` (quel labo quotidien), `Q-05` (une sortie par défaut).

**Critères d'acceptation.**
- La graine crée une sortie `main` ; `side` s'ajoute par la page Affichage (et peut être « aucune »).
- La QA paramètre le nombre de sorties ; les sections « deux sorties » ne supposent plus la graine.
- Le labo quotidien est nommé et annoncé (titre, bandeau, lien) ; l'autre est marqué archive.
- Si la v3 est servie, la pile `lab-decklab` sert `decklabv3.html` et un contrôle le vérifie ;
  sinon, `DL-019` reste ouvert et `STATUS.md` le dit.

**Risques.** La QA a de nombreuses assertions sur deux sorties ; il faut les rendre paramétriques,
pas les supprimer. La page Affichage n'a pas encore le choix « aucune ».

**Taille : M.**

## 8j — Modules entre Deck et Bar, sans anneau

**Décidé (2026-12-10).** Q-07 B — deux types (module de Bar, module de Deck) et une transaction de conversion ; pas d'anneau pour les modules.

**Objectif.** Les jetons se déplacent et se réordonnent **sans** l'anneau de maintien, et passent du
Deck à la Bar (et retour). L'anneau reste réservé aux cartes d'application et aux fenêtres.

**Dépendances.** `Q-07` (modèle : un type `module` à contenant, ou deux types avec transaction).

**Critères d'acceptation.**
- Un module se saisit, se déplace dans son contenant et change de contenant en une transaction.
- Aucun anneau de maintien ne s'affiche pour un module.
- L'anneau reste pour les cartes et les fenêtres.
- `KINDS`, `within`, `tx`, `view`, la QA et le shell (DECK-MOD-01) suivent ; la scène refuse un
  module dans un contenant inconnu.
- Le clavier peut réordonner un module sans geste.

**Risques.** C'est la tranche qui touche le plus de couches (scène, kinds, tx, rendu, QA). Un modèle
à deux types avec une transaction de déplacement est plus sûr qu'une fusion précipitée ; la décision
doit être prise avant le code.

**Taille : L.**

## 8r — Refonte des composants

**Décidé (2026-12-10).** Q-08 A + C local — « Matière et congé » partout, « Instrument » pour Fenêtres/Mouvements/Contrôles, B garde-fou.

**Objectif.** Sortir les contrôles de la grammaire Material 3 / caelestia (I6), en gardant la matière
et les mesures.

**Dépendances.** `Q-08` (direction A, B ou C). `REDESIGN-BRIEF.md` est le cahier des charges.

**Critères d'acceptation.**
- Une direction ratifiée ; les composants ne tirent que des jetons.
- Les paires de contraste, les cibles 24/32 px et la cohérence des rayons sont mesurées.
- Aucune transition CSS ; le focus est un état de la matière, pas un `outline` ajouté.
- Les contrôles vivants de la QA restent verts ; les pages ne changent pas de taille sans mesure.

**Risques.** Une refonte visuelle large peut casser des contrôles de forme et de mesure ; il faut
procéder par familles (interrupteur, segmenté, bouton, puce, glissière) et garder la QA verte à chaque
pas.

**Taille : L.**

## 8n — AppStack : recherche, catégories, modes

**Décidé (2026-12-10).** Q-11 A — premier des trous de parité.

**Fait (2026-12-10).** N1–N12 tenus et prouvés par la QA « tranche 8n » ; `DL-010` done. Le désarmement par glisser dans l'AppStack (v2), qu'empêchait `Q-02` A, revient par `Q-14` (réglage, activé par défaut).

**Objectif.** Porter la recherche, les catégories et les modes de la v2 (et du shell) dans l'AppStack
de la v3.

**Dépendances.** `Q-11` (ordre de parité). `DL-010`.

**Critères d'acceptation.** Recherche au clavier, catégories, modes ; les noms et les cibles suivent ;
l'armement depuis un résultat reste une transaction ; la QA couvre ouverture, recherche, armement.

**Risques.** L'AppStack est remesurée quand sa liste change (trouvé par le fuzz) ; la recherche
change la liste à chaque frappe, donc la mesure doit rester bornée (paint ou remesure selon la
taille).

**Taille : M.**

**Parité à tenir (relevée le 2026-12-10, avant le code).** La 7g avait remplacé l'AppStack de la v2 par
une liste des applications absentes avec des boutons d'armement : ce n'était pas une décision, 8n
rétablit le modèle de la v2, qui est aussi celui du shell. Chaque ligne est un contrôle de la QA.

| # | Invariant | Source |
|---|---|---|
| N1 | Toutes les applications du catalogue, en cartes ; un clic lance (nouvelle fenêtre ici) et ferme l'AppStack, réglable (`asCloseOnLaunch`, vrai) | `v2:src/ui/06-actions.js:231`, shell D03 |
| N2 | Entrée dans le champ lance le premier résultat (le curseur) ; les flèches déplacent un curseur 2D | `v2:src/ui/04-panels.js:42`, shell D03 |
| N3 | Clic droit / Maj+F10 sur une carte : sa fiche — nouvelle fenêtre, armer partout, armer ici, ou désarmer (J10) | `v2:src/ui/03-surfaces.js:241` |
| N4 | Maintenir une carte la saisit : déposée dans la main elle s'arme, sur le bureau elle se lance ; l'AppStack reste ouverte tant que la carte est dedans, se ferme quand elle en sort | `v2 QA « close on grab »`, shell DECK-01D |
| N5 | Catégories en rail à gauche : Tout d'abord, puis les quatre couleurs (♦ Internet, ♠ Développement, ♥ Multimédia, ♣ Système) qui tiennent une application ; comptes pendant une recherche, catégorie vide grisée ; Maj+Tab depuis la grille | `v2:src/catalog.js:4`, shell APPSTACK-UX-02 |
| N6 | Recherche floue, au nom par défaut ; `@` propose les neuf modes, un choix écrit son préfixe (`@c `…), un mode inconnu ne cherche rien | shell `stack_modes.rs`, `product_application_search.rs` |
| N7 | Recherche vide : la rangée des plus lancées, puis A–Z sous des en-têtes de lettres groupées ; en recherche, ni en-tête ni colonne vide | shell `stack_content.rs` |
| N8 | La marque « armée » sur une carte de l'AppStack ; rien sur ce qui tourne par défaut, un réglage l'ajoute (Q-13) ; le Deck ne montre jamais ce qui tourne | `v2:src/ui/04-panels.js:30`, Q-13 |
| N9 | Un champ rempli garde le clavier contre le pointeur jusqu'à un clic ou Échap (`fieldHold`, vrai) | `v2:src/ui/08-input.js:114` |
| N10 | Échap : retire d'abord le jeton `@…` en cours, sinon ferme ; le texte et la catégorie restent pour la prochaine ouverture | shell `stack_modes.rs`, `v2 S.query` |
| N11 | Masquer une application de l'AppStack (réglage par application) | `v2:src/ui/04-panels.js:168` |
| N12 | La frappe est une transaction de peinture ; la mesure ne se refait que si la grille change de forme | ROADMAP 8n (risque), ADR transactions |

**Reporté :** les Jokers (macros) arrivent avec 8o ; les modes de carte rejoindre/lancer avec 8q.

## 8o — Contrôles : macros et commandes

**Décidé (2026-12-10).** Q-11 A — dernier (macros, le plus risqué).

**Objectif.** Décider et, si retenu, porter les macros (jokers, pas à pas) et les commandes de la v2
dans la table unique de la v3.

**Dépendances.** `Q-11`. `DL-011`.

**Critères d'acceptation.** Une action composée est déclarée dans la table ; le bloc signé et les
écarts la couvrent ; le clavier et les reçus suivent ; sinon, la limite est écrite.

**Décidé (2026-12-10).** `Q-16` : comme la v2, joker compris.

**Fait (2026-12-10).** O1–O10 tenus et prouvés par la QA « tranche 8o » et `tests/macros.test.js` ; `DL-011` done.

**Les faits (OBSERVÉ 2026-12-10).** La v2 : `kind: 'macro'` (`name`, `icon`, `steps`) dans la table
(`v2:src/controls.js:85-88`), jouée pas à pas (`v2:src/ui/06-actions.js:31-48`), éditée dans
Contrôles › Macros et Actions shell (`v2:src/ui/04-panels.js:123-145`, `218-240`), le joker dans la main
(`v2:src/ui/00-core.js:112`, la fiche `v2:src/ui/03-surfaces.js:262-264`, le dépôt
`v2:src/cards.js:91`). La v3 : deux commandes dans la table, sans éditeur ni exécution ; dans le labo,
seuls trois lanceurs agissent, codés en dur.

**Parité à tenir (O1–O9).**

| | Invariant | Source |
|---|---|---|
| O1 | Une macro est une action de la table : `kind: 'macro'`, un nom, une icône, des étapes (des ids d'actions). Deux par défaut : « Mode focus » (espace 3, Terminal, Navigateur, Ne pas déranger ; Super+F1) et « Matin » (espace 1, Navigateur, Fichiers). | `v2:src/controls.js:85` |
| O2 | Sa ligne Hyprland est valide : `exec, gnosix-ctl action macro.<id>`, sans repli. La table refuse une étape inconnue ou une macro dans une macro. | `bindLine`, risque de 8o |
| O3 | Jouer une macro : ses étapes l'une après l'autre, 160 ms entre deux (0 avec le mouvement réduit), et un avis « ★ nom, n étapes ». Une étape que le labo ne simule pas est sautée, et l'avis le dit. | `runMacro` |
| O4 | Contrôles › Macros : le nom, les étapes (retirer une étape, en ajouter une), Jouer, « Joker dans le Deck », Supprimer, Nouvelle macro. Toute modification passe par la table : révision, bloc réécrit. (Les reçus de la v2 : portés en 9b.) | `macrosHTML` |
| O5 | Contrôles › Commandes : le nom, la commande, Exécuter, Supprimer, Nouvelle commande ; la commande des lanceurs est éditable. Changer une commande change le repli `\|\|` du bloc. Exécuter : un programme connu ouvre son app ; sinon, un avis « $ commande » (simulé). | `commandsHTML`, `runCommand` |
| O6 | Dans le labo, les raccourcis de la table agissent pour chaque lanceur, commande et macro, plus seulement trois lanceurs codés en dur. | DL-011 |
| O7 | Le joker est une carte de la main : la clé `joker:<macro>`, commune par défaut pour « Mode focus », avec sa face (l'icône de la macro, le rose des jokers de la v2) et son nom. J10 vaut pour lui comme pour une app. | `00-core.js:112` |
| O8 | Un clic sur le joker le joue. Sa fiche : « Jouer le joker », « Modifier la macro… » (Contrôles, sur la macro), « Désarmer ». Pas de mode rejoindre/lancer. Déposé sur le bureau, la première fenêtre de la macro s'ouvre là, et une étape d'espace est sautée. | `03-surfaces.js:262`, `cards.js:91` |
| O9 | Supprimer une macro retire ses raccourcis et ses jokers. Tout est en français et en anglais ; les cibles et les noms accessibles suivent. | `04-panels.js:228` |
| O10 | La recherche dans la table (v2) : un champ filtre les raccourcis par nom, id d'action ou touches ; un groupe vide se cache ; « Aucun raccourci ne correspond » le dit. Une peinture : la page ne change pas de taille. | `bindsHTML` |

**Limite (écrite, non portée) — levée en 8u (`Q-19`).** La rubrique « ★ Jokers » de l'AppStack de la
v2 n'était pas portée : l'AppStack de la v3 suit le catalogue du shell (8n) ; un joker s'armait depuis
Contrôles. 8u l'ajoute comme une rubrique de plus, hors de « Tout ».

**Risques.** La table est aussi la source du bloc `hyprland.conf` ; une action composée ne doit pas
produire une ligne Hyprland invalide.

**Taille : M.**

## 8p — Notifications : règles par application

**Décidé (2026-12-10).** Q-11 A — deuxième.

**Fait (2026-12-10).** P1–P9 tenus et prouvés par la QA « tranche 8p » ; `DL-012` done. La v2 n'avait pas ces règles : DL-012 est corrigé (v2 ABSENT).

**Objectif.** Rapprocher le centre de la v3 du service du shell : règles par application, actions,
groupement.

**Dépendances.** `Q-11`. `DL-012`.

**Critères d'acceptation.** Une règle par application (afficher, silencieux, toast) ; des actions dans
une notification ; le groupement ; la QA couvre le centre et le toast.

**La référence est le shell, pas la v2** (OBSERVÉ 2026-12-10). La v2 n'a que la liste, « Ne pas
déranger », « Tout effacer » et la suppression ; sa page dit « Attend : les règles par application »
(`v2:src/i18n.js:150`). La v3 a déjà tout cela depuis 8h. Le shell : `crates/gnos-notifications`
(`prefs.rs`, `store.rs`, `model.rs`) et `crates/gnos-ux-gpui/src/notification_centre.rs`.

**Parité à tenir (P1–P9).**

| | Invariant | Source |
|---|---|---|
| P1 | Une règle par application : **Afficher** (défaut, et pour une app sans règle), **Silencieuse** (pas de toast, gardée dans le centre), **Coupée** (pas gardée du tout). | `prefs.rs` `AppRule` |
| P2 | L'urgence (basse, normale, critique) ; une critique passe « Ne pas déranger » si « Les alertes critiques passent » est actif (défaut : actif). Une règle autre qu'Afficher n'a jamais de toast, même critique. | `prefs.rs` `toast_through` |
| P3 | Des actions dans une notification (clé, libellé ; clé vide ou répétée ignorée). Les invoquer ferme la notification, sauf si elle est résidente. | `model.rs` `pair_actions`, `store.rs` N06 |
| P4 | Le centre est groupé par application, dans l'ordre de première apparition des plus récentes. Un groupe replié montre ses trois plus récentes ; déplié, toutes avec leurs actions. Un groupe se ferme d'un coup. | `notification_centre.rs` N15, N16 |
| P5 | Les actions sont aussi sur le toast. | `notification_toasts.rs` |
| P6 | Ce que 8h a fixé reste : le centre est l'onglet Notifications de la Bar ; un toast est une entité de la forme, tenu sous le pointeur ; « Ne pas déranger », « Afficher les toasts », « Durée d'un toast » ; la suppression d'une notification ; le compte sur la cloche. | 8h |
| P7 | Déplier un groupe change la forme : c'est une remesure ; le reste (compte, règle) est une peinture. | N12 de 8n |
| P8 | Le labo ne revendique pas le service : la page dit que le shell reçoit `org.freedesktop.Notifications` et que le labo simule. | risque ci-dessous |
| P9 | Tout est en français et en anglais ; les cibles et les noms accessibles suivent (`aria-expanded` sur un groupe). | 8b, 8r |

**Risques.** Le shell est le service réel (`org.freedesktop.Notifications`) ; le labo ne doit pas
revendiquer plus que sa simulation.

**Taille : M.**

## 8q — Formes de cache, modes de carte

**Décidé (2026-12-10).** Q-11 A — troisième. La forme de la cache : `Q-15`.

**Fait (2026-12-10).** C1–C4 et S1–S8 tenus et prouvés par la QA « tranche 8q » et `tests/stash.test.js` ;
`DL-013` et `DL-014` done.

**Objectif.** Porter les formes de cache utiles (`pile`, `perApp`) et le mode de carte
(rejoindre/lancer).

**Dépendances.** `Q-11`. `DL-013`, `DL-014`.

**Critères d'acceptation.** Les formes sont un réglage, mesurées ; le mode de carte est visible dans
la fiche et le clic gauche ; la QA couvre les deux.

**Les faits (OBSERVÉ 2026-12-10).** La référence est la v2 : le shell n'a pas de cache. La v2 a cinq
formes (`pile`, `perApp`, `sleeve`, `spines`, `row` ; `v2:src/ui/02-deck.js:37-60`), `stashCap` 2–8
(défaut 4) et le mode de carte J1 (`v2:src/ui/06-actions.js:241-258`, la fiche
`v2:src/ui/03-surfaces.js:240-252`, le gestionnaire de cartes `v2:src/ui/04-panels.js:153`).

**Parité à tenir — les modes de carte (C1–C4, décision J1 de la v2).**

| | Invariant | Source |
|---|---|---|
| C1 | Un clic sur une carte suit son mode. **Lancer** : une nouvelle fenêtre. **Rejoindre** (défaut) : la fenêtre de l'app sur cet espace, sinon la plus récente ailleurs, sinon une tirée de la cache (ici), sinon une nouvelle ; sur l'app déjà au focus, sa fenêtre suivante. Maj+clic lance toujours. | `joinOrLaunch` |
| C2 | Le mode appartient à l'app (la v2 le range par app) : toutes ses cartes le portent, une carte armée à nouveau le reprend. Il est une peinture. Une carte en mode lancer porte une petite marque « + ». | `S.armMode`, `02-deck.js:308` |
| C3 | La fiche d'une carte armée montre le mode : deux éléments radio (« Un clic rejoint l'instance », « Un clic lance une instance ») ; les choisir garde la fiche ouverte. | `03-surfaces.js:248-249` |
| C4 | La main ne sait rien de ce qui tourne : pas de liste d'instances dans la fiche ; le mode se lit dans le wm au clic seulement. | J1 |

**Parité à tenir — la cache (S1–S8, `Q-15`).**

| | Invariant | Source |
|---|---|---|
| S1 | Deux formes, un réglage dans Réglages › Deck : « Un paquet » (défaut, la v3 d'avant 8q) et « Une pile par app ». Les trois autres formes de la v2 ne sont pas portées (`Q-15`). | `STASH_FORMS` |
| S2 | Un paquet : une carte, toutes les fenêtres rangées ; sa face est la dernière rangée ; vide, la carte dit que la cache est vide. | v3 7a |
| S3 | Une pile par app : les apps dans l'ordre de leur premier rangement ; au-delà de « Piles au plus » (2–8, défaut 4), `cap − 1` piles d'app puis « + » qui tient le reste. | `stashItems` |
| S4 | Un changement de l'ensemble des piles est une topologie (`stash.piles`) ; un compte ou une face, une peinture. Une fiche d'une pile qui part part avec elle. Le pli vole vers sa propre pile. | `Q-15`, N12 |
| S5 | Chaque pile a sa fiche, qui liste ses fenêtres ; celle de « + », les apps qu'aucune autre pile ne tient. Pas de poche qui s'étale. | `Q-15` |
| S6 | « Piles au plus » n'agit qu'avec une pile par app : ailleurs il est désactivé, non caché (la page est mesurée une fois). | v3 8b |
| S7 | Une pile a un nom accessible : « Cache, <app> » ou « Cache, Autres » ; son compte est sa description. | 8r |
| S8 | Ce que 7a et 8h ont fixé reste : ranger, ressortir, le dépôt d'une carte-fenêtre sur la cache, la mémoire au rechargement. Les piles restent après les cartes-modules. | 7a, 8j |

**Risques.** Les formes de cache touchent le dessin de la poche et la mesure ; commencer par `pile`
et `perApp`.

**Taille : M.**

## 8s — Habillage de simulation

**Décidé (2026-12-10).** Q-06 C — une barre latérale fine (préréglages, vérifications) **et** la page Labo des Réglages.

**Objectif.** Décider ce que le labo gagne comme habillage (rien, une page Labo, ou un inspecteur) et
le construire.

**Dépendances.** `Q-06`. Complète `DL-005`.

**Critères d'acceptation.** La décision est écrite ; si une page Labo, elle est dans les Réglages et
ne duplique pas les réglages existants ; si un inspecteur, il ne capture pas le pointeur et respecte
les surfaces.

**Décidé (2026-12-10).** `Q-17` : les préréglages de la v2 qui ont encore un sens (Gnosix, Master,
et Bar en haut, la v3 ayant le côté de la Bar par sortie), plus des instantanés des réglages de la
v3 ; Tuiles, Éventail et Tarot sont des limites écrites.

**Fait (2026-12-10).** H1–H9 tenus et prouvés par la QA « tranche 8s » et `tests/presets.test.js` ;
`DL-005` done. En chemin : `checkInvariants` ne réécrit plus les arbres qu'il mesure (la barre
latérale vérifie deux fois par seconde ; un espace portrait mesuré dans l'aire principale changeait
de sens de partage) ; le JSON de Labo est posé après la traduction (`tr()` remplace des sous-chaînes).

**Les faits (OBSERVÉ 2026-12-10).** La v2 : un inspecteur à droite de la scène (`v2:template.html:416`)
avec les vérifications vivantes (`v2:src/ui/09b-checks.js:22`, neuf lignes, rafraîchies toutes les
500 ms, seulement ouvertes), six préréglages (`v2:src/ui/00-core.js:60`, appliqués par
`v2:src/ui/10-inspector.js:61` : défauts + valeurs, langue et règles gardées), tous les réglages,
Réinitialiser, Copier le JSON, l'aide ; les réglages sont gardés (`v2:src/ui/00-core.js:68`). La v3 :
l'en-tête et le relevé seulement (`v3:template.html:334`) ; `decklab.checks()` existe pour la QA mais
ne se voit pas ; ses réglages ne sont pas gardés d'une session à l'autre (seuls la langue, les sorties,
le wm, la table, les modules et la disposition le sont).

**Parité à tenir (H1–H9).**

| | Invariant | Source |
|---|---|---|
| H1 | Une barre latérale fine à droite de la scène, hors des sorties : elle ne couvre jamais une sortie ; la scène se met à l'échelle de ce qui reste. | `v2:template.html:416` |
| H2 | Vérifications : les lignes de `decklab.checks()` (celles que lit la QA), ✓ ou ✗ et la première erreur ; le résumé « n en défaut » ou « tout va bien » ; rafraîchies au plus deux fois par seconde, seulement ouvertes. Une peinture : elles ne touchent pas la scène. | `v2:src/ui/09b-checks.js:76` |
| H3 | Préréglages (Q-17) : « Gnosix » (les défauts) et « Master » (disposition master, maîtresse au centre) de la v2 ; « Bar toujours là », « Cache par app », « Panneaux au clic » pour la v3. Un préréglage = les défauts + ses valeurs, appliqués d'un coup (une passe). Il garde la langue et les listes de l'utilisateur : règles de fenêtres, règles de notifications, apps masquées, table des raccourcis, sorties. | `v2:src/ui/10-inspector.js:64` |
| H4 | Le préréglage qui correspond aux réglages courants est marqué (`aria-pressed`) ; sinon aucun. | v3 |
| H5 | Les réglages sont gardés d'une session à l'autre ; une valeur gardée inconnue ou du mauvais type est jetée. | `v2:src/ui/00-core.js:68` |
| H6 | Réglages › Labo, une page du labo seul (jamais dans le shell), sous « À propos » (les cinq catégories du shell restent cinq) : elle ne reprend aucun réglage d'une autre page. Elle porte « Mouvement réduit » (suivre le système, ou toujours), Réinitialiser les réglages (langue et listes gardées), Copier les réglages, leur JSON, et l'aide. | `v2:template.html:420` |
| H7 | « Mouvement réduit : toujours » vaut le réglage du système pour tout le labo (vols, retuilage, macros). | `v2:src/ui/10-inspector.js:110` |
| H8 | L'aide dit les gestes vrais de la v3 ; les raccourcis renvoient à Contrôles, qui en est la source. | `v2:src/i18n.js:6` |
| H9 | Tout est en français et en anglais ; la barre latérale se parcourt au clavier ; ses noms accessibles suivent. | 8i, 8r |

**Limites (écrites, non portées) — en partie levées en 8v.** Préréglages Tuiles, Éventail, Tarot et
les faces sombres de « Bar en haut » : portés en 8v (`Q-20`), avec leurs réglages. « Master » entier (`follow_mouse 2`, les inactives voilées) : porté en 8y (`Q-22`). Le modificateur du labo
(Ctrl+Alt, verrou) et les guides de la v2 : portés en 9a (`Q-24`, `Q-25`). Les réglages de la v2 restent dans
leurs pages (Affichage pour l'écran 2, Langue pour la langue) : Labo ne les duplique pas.

**Risques.** L'inspecteur de la v2 était un outil de mise au point ; le porter tel quel recréerait une
seconde grammaire. Les réglages vivent dans leurs pages ; la barre latérale n'en porte aucun.

**Taille : M.**

## 8t — Outillage

**Objectif.** Rendre la chaîne reproductible et les totaux stables : script unique, trois graines,
`check_ops.py`, textes d'attente, baseline (ou limite écrite).

**Dépendances.** Aucune. `DL-009`, `DL-016`, `DL-017`, `DL-018`.

**Critères d'acceptation.**
- Un script décrit exécute build, tests, QA (trois graines) et `check_ops.py`, avec un code de sortie
  unique.
- Le total de la QA est stable ou annoncé par section.
- Les textes « Attend : » sont vrais.
- Une baseline visuelle/ARIA est décidée, ou la limite est écrite dans `STATUS.md` et `RISKS.md`.

**Fait (2026-12-10).** T1–T6 tenus : `tools/ci.sh` sort en 0, QA 1448/1448 sur les trois graines ;
`DL-009`, `DL-016`, `DL-017`, `DL-018` done. En chemin : l'horloge à chasse fixe, et mesurée dès
qu'une sortie s'allume (deux contrôles « paint » dépendaient de la minute).

**Décidé (2026-12-10).** `Q-18` : la baseline est l'arbre ARIA (rôles et noms des surfaces clés),
comparé exactement à des fichiers versionnés ; les pixels restent une limite écrite.

**Les faits (OBSERVÉ 2026-12-10).** Trois commandes manuelles (build, tests, QA) plus `check_ops.py` ;
le navigateur se passe en argument de `qa/run.cjs`. Le total de la QA varie d'une unité selon la
graine (1349/1350/1349 après 8s) : `view.checks()` n'ajoute la ligne « contour régulier côté Bar »
que si la Bar a un profil, et une Bar cachée entière n'en a pas (`DL-016`, la cause passe de
HYPOTHÈSE à QUALIFIÉ). Les entrées `WAITS` de Langue et Comportement ne sont jamais affichées.

**Parité et contrat (T1–T6).**

| | Invariant | Source |
|---|---|---|
| T1 | `tools/ci.sh` exécute, dans l'ordre, build, tests node, QA sur les graines 2026, 7 et 99, et `check_ops.py` ; un seul code de sortie (0 seulement si tout passe) ; un résumé par étape. Local seulement. | `DL-017` |
| T2 | Le navigateur et Playwright se passent par `DECKLAB_CHROME` et `DECKLAB_PLAYWRIGHT` (ou les arguments) ; les sorties de la QA vont hors du dépôt (`DECKLAB_QA_OUT`). Le script affiche les versions (node, python, Playwright, Chromium). | `DL-017` |
| T3 | `decklab.checks()` donne les mêmes lignes à chaque appel ; une ligne sans rien à mesurer est là, sans erreur. Le total de la QA est le même pour les trois graines. | `DL-016` |
| T4 | Chaque entrée `WAITS` est affichée par sa page et dit ce qui manque encore ; un test node refuse une entrée qu'aucune page n'affiche, et une page en construction sans entrée. | `DL-009` |
| T5 | Baseline ARIA (`Q-18`) : la QA prend, dans un contexte neuf, l'arbre ARIA de la sortie, de la fiche d'une carte, de l'AppStack, des Réglages et de la barre latérale, et le compare exactement à `qa/aria/*.yml` (l'heure normalisée). Un écart échoue et écrit l'arbre vu à côté des captures ; `QA_ARIA_UPDATE=1` réécrit la baseline, à relire avant de la committer. Une baseline absente échoue. | `DL-018` |
| T6 | `STATUS.md` et `QA-STRATEGY.md` donnent les totaux observés ; `RISKS.md` écrit la limite des pixels. | `DL-016`, `DL-018` |

**Limites (écrites).** Pas de conteneur : les versions sont affichées et notées dans `DEVOPS.md`, pas
figées. Pas de comparaison de pixels (`Q-18`).

**Risques.** Le script ne doit pas devenir une CI distante ; il reste local. Le chemin du navigateur
doit rester paramétrable.

**Taille : S.**

## 8u — Rubrique « ★ Jokers » de l'AppStack

**Fait (2026-12-10).** K1–K8 tenus et prouvés par la QA « tranche 8u » et `tests/appstack.test.js` ;
`tools/ci.sh` sort en 0 : node 181/181, QA 1494/1494 sur les trois graines ;
la baseline ARIA de l'AppStack gagne l'onglet « Jokers » (une ligne, relue). En chemin : le nom visible
d'un joker de la main était sa clé (`joker:macro.focus-mode`) quand la carte était assez large pour
le montrer ; c'est maintenant le nom de sa macro.

**Décidé (2026-12-10).** `Q-19` : l'opérateur demande la rubrique (« Joker ») ; elle suit la v2.
Elle lève la limite écrite en 8o.

**Objectif.** Rendre les jokers trouvables et armables depuis l'AppStack, comme dans la v2, sans
toucher au catalogue du shell (8n) : la rubrique est une rubrique de plus, elle n'entre pas dans
« Tout ».

**Dépendances.** `Q-16` (8o : macros, jokers), 8n (l'AppStack).

**Les faits (OBSERVÉ 2026-12-10).** La v2 : la catégorie `jokers` vient en dernier sur le rail, après
les catégories, son libellé précédé de « ★ » (`v2:src/ui/04-panels.js:22`, `:26`) ; elle liste les
macros de la table, filtrées par la recherche sur leur nom, clé `joker:<macro>`
(`v2:src/ui/04-panels.js:13-17`) ; une catégorie vide est marquée, pas retirée ; « Tout » ne liste que
les apps. Activer un joker de l'AppStack joue sa macro (`v2:src/ui/06-actions.js:219`) ; porté dans la
main, il s'arme ; déposé sur le bureau, il se joue (`v2:src/cards.js:83-100`). La v3 : la clé, la
face et `runMacro` existent depuis 8o ; l'AppStack ne liste que les apps.

**Parité à tenir (K1–K8).**

| | Invariant | Source |
|---|---|---|
| K1 | Le rail : « ★ Jokers » en dernier, après « Tout » et les quatre familles ; toujours présent, même sans macro (alors marqué vide, et la grille dit qu'une macro se crée dans Réglages › Contrôles). « Tout » ne liste pas les jokers. | `v2:src/ui/04-panels.js:22` |
| K2 | La rubrique : une tuile par macro de la table, dans l'ordre de la table, sans en-tête de lettre ; la face est celle du joker de la main (l'icône de la macro, le rose des jokers), le nom celui de la macro. | `v2:src/ui/04-panels.js:17` |
| K3 | La recherche : sur le nom, avec le score du shell ; le rail compte les jokers trouvés comme les autres rubriques ; dans un autre mode `@`, un joker ne correspond à rien (il n'a qu'un nom). | `v2:src/ui/04-panels.js:14` |
| K4 | Activer une tuile (clic, Entrée, Entrée dans le champ sur le premier résultat) joue la macro (O3) ; l'AppStack se ferme ou reste comme après un lancement (`asCloseOnLaunch`). | `v2:src/ui/06-actions.js:219` |
| K5 | Les actions d'une tuile (clic droit, Menu, Maj+F10) : « Jouer le joker », « Armer partout » et « Armer ici » ou « Désarmer », « Modifier la macro… ». | O8, N3 |
| K6 | Portée dans la main, la tuile arme le joker à l'endroit du dépôt ; sur le bureau, la macro se joue là (O8) ; lâchée dans l'AppStack, rien. Un joker de la main déposé sur l'AppStack se désarme, et l'avis donne le nom de la macro. | `v2:src/cards.js:83-100` |
| K7 | La marque « armée », le clavier (zones, flèches, Échap), les noms accessibles et l'anglais sont ceux des tuiles d'apps. La baseline ARIA de l'AppStack gagne l'onglet. | N2, N10, `Q-18` |
| K8 | La table fait foi : une macro renommée renomme sa tuile, une macro supprimée la retire, une nouvelle entre. | O9 |

**Limites (écrites).** Les jokers ne comptent pas dans « Fréquentes » (une rubrique de « Tout »).

**Taille : S.**

## 8v — Deck : forme des cartes, éventail

**Fait (2026-12-10).** V1–V10 tenus (`tools/ci.sh` : node 185/185, QA 1538/1538 sur les trois graines), prouvés par la QA « tranche 8v », `tests/deck-layout.test.js` et
`tests/presets.test.js` ; la baseline ARIA de la barre latérale gagne Tuiles, Éventail et Tarot (relue).
En chemin : sur une page de Réglages plus haute que sa place, les rangées se tassaient et leurs
textes se chevauchaient (la page Deck l'a montré) ; une rangée ne rétrécit plus, la page défile. Sur
une carte, un nom affiché prend le pied de la carte et le coin du bas s'efface.

**Décidé (2026-12-10).** `Q-20` : la main est une rangée droite par défaut, comme la v2 et le shell ;
l'éventail est un réglage (« Composition »), qui n'incline que la main. La v3 inclinait toujours
toutes les cartes du Deck : c'était une divergence, elle est levée.

**Objectif.** Porter les formes de carte et la composition de la v2 dans Réglages › Deck, et avec
elles les trois préréglages laissés en limite en 8s (Tuiles, Éventail, Tarot) et les faces sombres de
« Bar en haut ».

**Dépendances.** `Q-17` (les préréglages, 8s), `Q-20`. La page Deck (`WAITS.deck` : « le bord du
Deck et la forme de ses cartes »).

**Les faits (OBSERVÉ 2026-12-10).** La v2 : `cardForm` (tuile, carte, tarot ; défaut carte),
`cardFace` (ivoire, sombre), `cardSize` (36–72 px, défaut 48), `composition` (rangée, éventail ;
défaut rangée), `arc` .6, `maxRot` 9°, `centerLift` 12 px, `magnify` 1.5
(`v2:src/ui/00-core.js:39-40`) ; les dimensions : tuile c×c, carte c×1,4c, tarot c×1,75c
(`v2:src/ui/00-core.js:104-105`) ; l'éventail n'incline que la main (`v2:src/ui/02-deck.js:166-187`) ;
les faces : la carte porte l'initiale et la couleur (♦♠♥♣, ♦♥ rouges) dans deux coins et l'icône au
centre, le tarot y ajoute le nom sous un filet, la tuile est un carré sombre arrondi à l'icône colorée,
sans face (`v2:src/ui/02-deck.js:280-311`) ; la page Deck : forme, composition, face, marge,
grossissement (`v2:src/ui/04-panels.js:368-377`) ; les préréglages (`v2:src/ui/00-core.js:62-66`).
Le shell : la vague soulève les cartes près du pointeur, sans les incliner
(`shell:crates/gnos-ux-gpui/src/deck/wave.rs:565`). La v3 : une seule face (ivoire, pastille, nom),
48×67, et un éventail permanent sur tous les éléments (`v3:src/render/deck-layout.js:20`).

**Parité à tenir (V1–V10).**

| | Invariant | Source |
|---|---|---|
| V1 | La composition : « Rangée » par défaut (aucune inclinaison, aucune élévation), « Éventail » en réglage. L'éventail n'incline et n'élève que les cartes de la main ; les cartes-modules et la cache restent droites. | `Q-20`, `v2:src/ui/02-deck.js:166` |
| V2 | La forme : « Tuile » (c×c), « Carte » (c×1,4c, défaut), « Tarot » (c×1,75c) ; la taille c de 36 à 72 px (défaut 48). Toutes les cartes du Deck prennent ces dimensions (la rangée a un seul pas). | `v2:src/ui/00-core.js:104` |
| V3 | Les faces : la carte garde la face de la v3 (ivoire, pastille, nom) et gagne les deux coins de la v2 (initiale et couleur de sa catégorie, ♦♥ en rouge) ; le tarot y ajoute le nom sous un filet ; la tuile est un carré sombre arrondi à l'icône colorée, sans coins ni nom. Un joker garde sa face (l'icône de sa macro, le rose) dans chaque forme. | `v2:src/ui/02-deck.js:296-311` |
| V4 | La face « Ivoire » ou « Sombre » ; sans effet sur la tuile (le réglage est grisé, comme dans la v2). Les couleurs viennent de `tokens.js` ; les contrastes des faces sombres sont mesurés. | `v2:src/ui/10-inspector.js:94` |
| V5 | Le grossissement de la vague, de 1 à 2,2 (défaut 1,5) ; l'arc, la rotation maximale et l'élévation de l'éventail en réglages, grisés en rangée. | `v2:src/ui/04-panels.js:377`, `10-inspector.js:93` |
| V6 | Changer de forme, de taille ou de composition change la rangée : comme la vague, elle se recalcule à chaque image (un mouvement, pas une renégociation) et les noms des cartes sont remesurés ; le profil suit, et les contrôles vivants (contour régulier, marge, cibles minimales, contenu) restent verts pour chaque combinaison. Les vols (lancer, ranger, sortir de la cache) partent et arrivent aux dimensions courantes. | `CAP-01` |
| V7 | Les préréglages : « Tuiles » (tuile), « Éventail » (éventail : arc .7, 10°, 14 px), « Tarot » (tarot, 44 px, éventail : arc .5, 6°, grossissement 1,35) ; « Bar en haut » gagne les faces sombres. Un préréglage garde la langue et les listes (8s). | `v2:src/ui/00-core.js:62-66`, `Q-17` |
| V8 | Les réglages sont gardés (`decklabv3.prefs`) ; une valeur inconnue est jetée ; le JSON de Réglages › Labo les montre. | 8s H8 |
| V9 | Réglages › Deck agit ; son « Attend : » ne garde que le bord du Deck. Le français et l'anglais ; les noms accessibles des cartes ne changent pas avec la forme (la forme est visuelle). | `WAITS`, T4 |
| V10 | La baseline ARIA des cartes ne change pas (la forme est visuelle) ; celle de la barre latérale gagne les trois préréglages. La QA prouve chaque forme, chaque face et chaque composition sur les trois graines. | `Q-18` |

**Limites (écrites).** La marge et le lissage par préréglage de « Tuiles » (la v3 a une marge de
forme fixe), les formes des modules (`moduleForm`) et le dos des cartes de la v2 ne sont pas portés.

**Taille : M.**

## 8w — Focus et fiches : champ rempli, surfaces à la saisie

**Fait (2026-12-10).** W1–W5 tenus (`tools/ci.sh` : node 185/185, QA 1551/1551 sur les trois graines), prouvés par la QA « tranche 8w ». Aucune décision nouvelle : le réglage, activé par défaut, est `Q-02` tel quel ; « l'AppStack reste ouvert » était déjà `Q-14`.
En chemin : la carte tenue en main (et celle qui sort d'une fenêtre) était un clone sans la forme ni la face du Deck (8v) ; elle les porte maintenant, avec l'arrondi. Le titre « Le curseur » de Réglages › Comportement restait en français ; la QA lit désormais les titres de la page en anglais.

**Objectif.** Fermer les deux ◐ restants de `parite-v2.md` côté focus et fiches : un champ rempli garde
le clavier partout (pas seulement dans l'AppStack), et « Fermer les surfaces quand une carte est saisie »
devient un réglage, comme dans la v2.

**Dépendances.** `Q-02` (la fermeture au clic extérieur, 8i), `Q-14` (l'AppStack reste ouvert sur un
appui de la main).

**Les faits (OBSERVÉ 2026-12-10).** La v2 : `fieldHold` vaut pour tout champ de texte rempli de l'écran
(`v2:src/ui/08-input.js:116`) ; `closeOnGrab` (activé par défaut) ferme, à la saisie d'une carte, toutes
les surfaces sauf celle d'où vient la carte, qui se ferme quand le pointeur en sort ; désactivé, seule la
fiche du Deck se ferme (`v2:src/ui/07-gesture.js:101-120`, Réglages › Comportement
`v2:src/ui/04-panels.js:398`). La v3 : `fieldHold` ne vaut que pour le champ de l'AppStack
(`v3:src/render/main.js:581`) ; un appui sur une carte ferme les surfaces (Q-02), sauf l'AppStack sur la
main (Q-14) ; une tuile portée hors de l'AppStack le ferme (`v3:src/render/main.js:745`) ; aucun réglage.
« L'AppStack reste ouvert » est déjà porté (Q-14, `asKeepOnHand`) : la ligne de `parite-v2.md` est périmée.

**Parité à tenir (W1–W5).**

| | Invariant | Source |
|---|---|---|
| W1 | Un champ de texte rempli garde le clavier contre le curseur, où qu'il soit : la recherche de l'AppStack, la recherche de la table des raccourcis, le nom d'une macro, la ligne d'une commande. Un clic ou Échap le libère ; un champ vide ne retient rien. | `v2:src/ui/08-input.js:116` |
| W2 | Réglages › Comportement : « Fermer les surfaces quand une carte est saisie », activé par défaut (c'est `Q-02` : rien ne change par défaut). | `v2:src/ui/04-panels.js:398` |
| W3 | Désactivé : un appui sur une carte du Deck laisse ouvertes les surfaces de sa sortie (panneau, enveloppe, AppStack) ; seules les fiches se ferment (une fiche appartient à une carte) ; une tuile portée hors de l'AppStack le laisse ouvert. Un appui ailleurs (bureau, fenêtre) ferme comme avant. | `v2:src/ui/07-gesture.js:103` |
| W4 | Activé : la v3 d'aujourd'hui, inchangée (les contrôles de 8i, 8n et Q-14 passent tels quels). | `Q-02` |
| W5 | Le réglage est gardé, en français et en anglais ; `parite-v2.md` dit vrai (« L'AppStack reste ouvert » : Q-14). | 8s H8 |

**Taille : S.**

## 8x — Dictée : la carte du micro et sa bulle

**Fait (2026-12-11).** X1–X10 tenus (`tools/ci.sh` : node 199/199, QA 1584/1584 sur les trois graines), prouvés par la QA « tranche 8x » et `tests/dictation.test.js` (les tests du shell, portés) ; la baseline ARIA de la sortie gagne `button "Dictée"` (relue). Les contrôles de 8j et 8s suivent : la rangée des modules est celle du shell (Dictée, Réglages, Applications) et Réglages › Labo porte deux réglages du labo seul (l'éditeur simulé, le mouvement réduit).
En chemin : sur la carte, quand une fiche, un panneau ou l'AppStack tient déjà le Deck, la bulle prend le coin (deux extrusions se seraient recouvertes) ; l'aide de la forme de la bulle est une note sous sa rangée (trois choix longs écrasaient la colonne du libellé).

**Objectif.** Porter la carte Dictée de la v2 et du shell (le dernier ◐ de la ligne « Cartes-modules du
Deck » de `parite-v2.md`) et la bulle du shell (`DICTATION-UX-02`), que la v2 n'avait pas simulée
(`WAITS.dictation` : « la bulle simulée et ses trois formes »).

**Dépendances.** `Q-07` (les modules entre Deck et Bar, 8j), `Q-21` (le mouvement de la bulle, décidé le 2026-12-11).

**Les faits (OBSERVÉ 2026-12-11).** La v2 : une carte-module `mod:mic` (icône `microphone`, action
`dictation.toggle`) qui bascule l'état et prend la classe `rec` (`v2:src/catalog.js:34`,
`v2:src/ui/02-deck.js:377`) ; un point dans la Bar pendant l'écoute (`v2:src/ui/05-bar.js:81`) ; Super+D
(`v2:src/controls.js:93`) ; Réglages › Dictée : la forme de la bulle, « suit le pointeur » par défaut, « sur
la carte du micro », « dans un coin » (`v2:src/ui/00-core.js:34`, `v2:src/ui/04-panels.js:402`) ; la bulle
elle-même n'existe pas. Le shell : les modules du Deck sont, dans l'ordre, Dictée, Réglages, AppStack ;
seule la Dictée peut quitter le Deck (`shell:crates/gnos-ux-gpui/src/deck/modules.rs:28`, `:65`) ; la carte
montre ce que l'éditeur publie : indisponible (un clic est refusé, un reçu dit pourquoi), au repos, à
l'écoute, en transcription (`shell:crates/gnos-ux-gpui/src/deck/modules.rs:189`) ; la bulle : trois formes,
compagnon par défaut (suit le pointeur), sur la carte, dans le coin ; une sortie à la fois (celle du
pointeur) ; jamais hors de la place libre ; elle s'ouvre vers l'intérieur ; elle ne prend aucun clic ;
une bulle ancrée reste sur la sortie où la dictée a commencé ; sans carte, elle va au coin ; le compagnon
garde ses côtés tant qu'ils tiennent (`shell:crates/gnos-ux-gpui/src/dictation_bubble.rs:103`) ; un
en-tête, un minuteur et le texte, tapé à 45 caractères par seconde au moins, rattrapé en 0,35 s, aussitôt
en mouvement réduit (`shell:crates/gnos-ux-gpui/src/dictation_bubble.rs:228`) ; le point de l'écoute
respire (opacité, 1,4 s) et les parties entrent l'une après l'autre (opacité) (`:245`, `:260`). La v3 :
la page Dictée attend, Super+D est dans la table sans effet, aucune carte.

**Parité à tenir (X1–X10).**

| | Invariant | Source |
|---|---|---|
| X1 | La carte Dictée est une carte-module du Deck, la première des modules (Dictée, Réglages, Applications), icône `microphone` ; elle se porte entre le Deck et la Bar comme les autres (8j) et « Rétablir la place d'origine » la remet. | `shell:…/deck/modules.rs:28`, `Q-07` |
| X2 | Ses états, ceux du shell : indisponible, au repos, à l'écoute, en transcription. À l'écoute et en transcription, la carte est marquée (la classe `rec` de la v2). Indisponible, un clic est refusé et un avis dit pourquoi. Le labo simule l'éditeur (Réglages › Labo : « Un éditeur de dictée est là », activé par défaut). | `shell:…/deck/modules.rs:189`, `v2:src/ui/02-deck.js:377` |
| X3 | Un clic sur la carte, ou Super+D (la table), bascule : au repos → à l'écoute → en transcription (simulée, brève) → au repos. Le texte simulé arrive par morceaux, comme Handy. | `shell:…/deck/modules.rs:240`, `v2:src/controls.js:93` |
| X4 | La place de la bulle est la fonction pure du shell, portée telle quelle (`place`), avec ses tests : compagnon, sur la carte, coin ; Deck en bas, en haut ou de côté. | `shell:…/dictation_bubble.rs:103` |
| X5 | Ses règles : une sortie à la fois (celle du pointeur) ; jamais sur la Bar ni le Deck ; elle s'ouvre vers l'intérieur ; elle ne prend aucun clic ; ancrée, elle reste sur la sortie de départ ; sans carte dans ce Deck, elle va au coin ; le compagnon garde ses côtés tant qu'ils tiennent. | `shell:…/dictation_bubble.rs:9` |
| X6 | Son contenu : le point, l'état, le minuteur, le texte ; la machine à écrire du shell (45 car./s au moins, rattrapage en 0,35 s, aussitôt en mouvement réduit). | `shell:…/dictation_bubble.rs:228` |
| X7 | Son mouvement (`Q-21`) : elle grandit depuis l'endroit où elle se tient, sans fondu ; sur la carte, elle sort de la carte du micro, une matière avec le Deck ; ses parties se découvrent par une découpe dans l'ordre du shell (en-tête, minuteur, texte) et se recouvrent dans l'ordre inverse ; le point respire par l'échelle (1,4 s), immobile en mouvement réduit ; le compagnon suit le pointeur sur un ressort. | `Q-21`, `shell:…/dictation_bubble.rs:260` |
| X8 | Pendant l'écoute, la Bar le montre (le point de la v2, dans l'état du système). | `v2:src/ui/05-bar.js:81` |
| X9 | Accessibilité : la carte dit son nom et son état (`aria-pressed` à l'écoute) ; la bulle annonce l'état, pas chaque lettre ; la baseline ARIA du Deck gagne la carte (relue). | `Q-18` |
| X10 | Réglages › Dictée agit (la forme de la bulle) ; son « Attend : » tombe ; français et anglais ; le réglage est gardé et une valeur inconnue est jetée (8s H8). La QA prouve chaque forme et chaque état sur les trois graines. | `WAITS`, 8s H8 |

**Limites (écrites).** Retirer la carte du Deck (le shell le permet pour la seule Dictée) attend un
retrait de module que la v3 n'a pas ; le module Dictée posé sur le bureau (`places = ["deck", "desktop"]`)
n'est pas porté.

**Taille : M.**

## 8y — « Master » entier : `follow_mouse`, fenêtres inactives voilées

**Fait (2026-12-11).** Y1–Y8 tenus (`tools/ci.sh` : node 200/200, QA 1601/1601 sur les trois graines), prouvés par la QA « tranche 8y » et `tests/hyprconf.test.js` ; la baseline ARIA de la barre latérale suit (l'aide de « Master », relue) ; le test de 8s H3 suit (« Master » de la v2).
En chemin : une option du wm gardée n'était vérifiée que par son type ; une valeur hors des choix de son contrôle est maintenant refusée (`optionOk`). Une exigence de Y5 écrite en premier (le contraste du texte voilé) a été retirée avant le code : le voile baisse le contraste par nature, et la v2 ne la portait pas.

**Objectif.** Lever la limite écrite en 8s : le préréglage « Master » de la v2 règle aussi
`follow_mouse 2` et `dim_inactive` ; la v3 n'a ni l'un ni l'autre.

**Dépendances.** `Q-17` (les préréglages, 8s), `Q-22` (`follow_mouse` et « Le curseur donne le clavier », décidé le 2026-12-11).

**Les faits (OBSERVÉ 2026-12-11).** La v2 : `follow_mouse` est une option du wm (0 à 3, défaut 1,
`input:follow_mouse`, `v2:src/ui/00b-wmopts.js:14`) ; 0 : seul le clic donne le clavier ; 1 : le clavier suit
le pointeur ; 2 : le pointeur survole, le clic donne le clavier ; 3 : clavier et pointeur séparés, un clic
sur une fenêtre ne prend pas le clavier (`v2:src/focus.js:28-46`) ; hors de 1, le curseur ne donne le clavier
à rien, la portée du curseur ne joue pas (`v2:src/ui/08-input.js:107`). `dim_inactive` (non par défaut) et
`dim_strength` (0,2, de 0 à 0,8) voilent les fenêtres inactives (`v2:src/ui/00b-wmopts.js:41-42`,
`v2:src/ui/01-windows.js:152`), le voile changeant en 0,2 s (un fondu, `v2:template.html:47`). « Master » :
`layout master`, `orientation center`, `followMouse 2`, `dimInactive` (`v2:src/ui/00-core.js:65`). La v3 :
la table des options du wm (Réglages › Fenêtres, `v3:src/wm/hyprconf.js:7`) n'a ni l'un ni l'autre ; le
curseur donne le clavier selon « Le curseur donne le clavier » (tout, fenêtres, non ;
`v3:src/render/main.js:579`) ; « Master » ne règle que la disposition (`v3:src/lab/presets.js:15`).

**Parité à tenir (Y1–Y8).**

| | Invariant | Source |
|---|---|---|
| Y1 | `follow_mouse` est une option du wm (Réglages › Fenêtres, groupe « Entrée ») : 0, 1 (défaut), 2, 3, chacune avec son effet dit ; elle s'écrit dans `hyprland.conf` (`input:follow_mouse`) et se relit d'une retouche. | `v2:src/ui/00b-wmopts.js:14` |
| Y2 | Son effet sur le focus (`Q-22`, la v2) : sous 1, « Le curseur donne le clavier » décide comme aujourd'hui ; sous 0, 2 et 3, le curseur ne donne le clavier à rien (2 : il survole, un clic donne le clavier) ; la rangée de Comportement est alors grisée et dit pourquoi. | `Q-22`, `v2:src/ui/08-input.js:107` |
| Y3 | Un clic : sous 0, 1 et 2, il donne le clavier à ce qu'il touche ; sous 3, un clic sur une fenêtre ne le lui donne pas (une carte, un module, un élément de surface le prennent toujours). | `v2:src/focus.js:36` |
| Y4 | `dim_inactive` (non par défaut) et `dim_strength` (0,2 ; de 0 à 0,8 ; grisé sans le voile) : options du wm (groupe « Décoration »), écrites et relues comme les autres. | `v2:src/ui/00b-wmopts.js:41` |
| Y5 | Le voile : les fenêtres inactives de chaque sortie, à la force réglée ; la fenêtre au focus n'en a pas. Il change d'un coup, sans fondu (la règle du labo ; la v2 fondait en 0,2 s). Il ne couvre que les fenêtres, jamais la Bar, le Deck ni les surfaces. | `v2:src/ui/01-windows.js:152` |
| Y6 | « Master » est celui de la v2 : disposition maîtresse au centre, `follow_mouse 2`, voile. Un préréglage garde la langue et les listes (8s). | `v2:src/ui/00-core.js:65`, `Q-17` |
| Y7 | Les réglages sont gardés (la configuration du wm), une valeur hors de ses choix est refusée ; français et anglais. | 8g, 8s H8 |
| Y8 | La QA prouve chaque mode de `follow_mouse` (survol, clic, sur une fenêtre, une carte, un module) et le voile sur les trois graines ; la baseline ARIA des Réglages suit (relue). | `Q-18` |

**Limites (écrites).** `active_opacity`, `inactive_opacity` et `dim_special` de la v2 ne sont pas portés.

**Taille : S.**

## 8z — Le second écran : forme et côté

**Fait (2026-12-11).** Z1–Z8 tenus (`tools/ci.sh` : node 203/203, QA 1617/1617 sur les trois graines), prouvés par la QA « tranche 8z », la QA « tranche 8k » (passée de l'interrupteur au réglage) et `tests/outputs.test.js`, `tests/presets.test.js`.
En chemin : `CAP-27` disait encore que la v3 démarrait avec deux sorties ; c'est faux depuis 8k, la ligne est corrigée.

**Objectif.** Lever le ◐ « Deux sorties » de `parite-v2.md` : la v2 choisit la forme du second écran et son
côté ; la v3 n'a qu'un interrupteur pour la sortie portrait.

**Dépendances.** `Q-05` A (une sortie par défaut), `Q-17` (un préréglage garde les sorties), `Q-23` (décidé le 2026-12-11).

**Les faits (OBSERVÉ 2026-12-11).** La v2 : `screen2` (`off`, `portrait`, `landscape`, `qhd` ; défaut
`portrait`) et `screen2Side` (`right`, `left`), deux segments de Réglages › Affichage, le côté seulement avec
un écran (`v2:src/ui/04-panels.js:332-333`, `v2:src/ui/00-core.js:58`) ; les tailles 1080×1920, 1920×1080,
2560×1440 ; l'écran à 48 px de la principale, centres à niveau (`v2:src/ui/10b-outputs.js:12`, `:136`) ; une
forme changée retire la sortie et la refait (`v2:src/ui/10b-outputs.js:112`). La v3 : une sortie `main`
au démarrage (`Q-05` A), un interrupteur « Moniteur portrait » dans Affichage (`v3:src/render/settings.js:111`),
gardé dans `decklabv3.outputs` ; la sortie portrait à (1968, −420), Bar à droite (`v3:src/render/seed.js:54`).

**Parité à tenir (Z1–Z8).**

| | Invariant | Source |
|---|---|---|
| Z1 | Les formes de la v2 : aucun, portrait 1080×1920, paysage 1920×1080, QHD 2560×1440 ; à droite ou à gauche de la principale, à 48 px, centres à niveau. Une fonction pure (`secondRect`), testée. | `v2:src/ui/10b-outputs.js:12`, `:136` |
| Z2 | Réglages › Affichage : le segment « Second écran » remplace l'interrupteur ; « Côté du second écran » n'apparaît qu'avec un écran. « Aucun » éteint la sortie comme avant (8k). | `v2:src/ui/04-panels.js:332` |
| Z3 | Une forme changée sur un écran allumé le redimensionne sur place, en un `output.set` (`Q-23`) : sa Bar, son Deck, sa main, ses modules et son espace restent ; ses fenêtres se replacent dans la nouvelle aire ; les vérifications restent vertes. La v2 refaisait la sortie : divergence voulue. | `Q-23` |
| Z4 | Le côté déplace l'écran, pas sa Bar (le côté de la Bar reste un réglage par sortie). | 8s, `Q-17` |
| Z5 | Le défaut reste « Aucun » (`Q-05` A) ; la forme et le côté sont des réglages gardés ; une valeur inconnue est jetée ; l'ancienne clé `decklabv3.outputs` à « main,side » se lit comme le portrait à droite. | `Q-05`, 8s H5 |
| Z6 | Un préréglage, la réinitialisation comprise, garde le second écran (ce sont les sorties, `Q-17`). | `Q-17` |
| Z7 | La carte des sorties dessine la forme et le nom (« Moniteur paysage », « Moniteur QHD »). | `v3:src/render/settings.js:104` |
| Z8 | Français et anglais ; la QA prouve chaque forme, les deux côtés, la relecture et le préréglage. | 8s H8 |

**Limites (écrites).** Le côté de la Bar ne suit pas le côté de l'écran (comme dans la v2) ; une seule
seconde sortie, comme dans la v2.

**Taille : S.**

## 9a — Le Super du labo et ses tracés

**Fait (2026-12-11).** A1–A7 et G1–G7 tenus (`tools/ci.sh` : node 210/210, QA 1642/1642 sur les trois graines), prouvés par la QA « tranche 9a », `tests/labmod.test.js` et `tests/overlays.test.js` ; la baseline ARIA de la barre latérale suit (la note des préréglages, relue) ; le contrôle 8s H6 suit (les réglages de Labo).
En chemin : l'étiquette de la chaleur, posée dans le coin du cadre comme dans la v2, couvrait le titre d'une fenêtre ; elle est posée au-dessus du début du contour du Deck.

**Objectif.** Lever la limite écrite en 8s : la v3 a Alt pour seul Super et aucun des tracés de la v2.

**Dépendances.** `Q-17` (un préréglage garde l'instrument du labo), `Q-24` et `Q-25` (décidés le 2026-12-11).

**Les faits (OBSERVÉ 2026-12-11).** La v2 : `labMod` (`ALT` par défaut, `CTRL+ALT`, `LATCH`), « Super dans le
labo » (`v2:src/ui/00-core.js:56`, `v2:src/ui/10-inspector.js:30`) ; `superHeld` et `modsFromEvent`
(`v2:src/ui/06-actions.js:99-112`) : les touches du mode deviennent Super, le verrou tient Super ; le bouton
`#superBtn` de l'en-tête dit le mode et bascule le verrou (`v2:src/ui/10-inspector.js:100`,
`v2:src/ui/11-main.js:78`), relâché après un raccourci ou un appui (`v2:src/ui/08-input.js:136`, `:212`) ;
`ctl.recording` et `ctl.bindsNote` nomment le mode (`v2:src/ui/04-panels.js:118-119`). Les tracés :
`guides`, `heat`, `graph`, trois interrupteurs (`v2:src/ui/10-inspector.js:6`, `:22`), dessinés dans `#guides`
(`v2:src/ui/09-frame.js:144`). La v3 : Alt (ou Meta) est Super partout, en dur
(`v3:src/controls/controls.js:44`, `v3:src/render/main.js:444`, `:702-707`) ; aucun tracé.

**Parité à tenir.**

| | Invariant | Source |
|---|---|---|
| A1 | « Super dans le labo » : Alt (défaut), Ctrl+Alt, bouton seulement ; Meta est Super dans chaque mode. Une seule fonction (`superHeld`) décide, pour les raccourcis, l'appui sur une fenêtre, le bord et les onglets. | `v2:src/ui/06-actions.js:99`, `Q-24` |
| A2 | Les touches du mode sont Super, pas elles-mêmes : sous Ctrl+Alt, Alt seul reste Alt ; sous bouton seulement, Alt reste Alt. Testé. | `v2:src/ui/06-actions.js:105` |
| A3 | Le réglage est dans Réglages › Labo (groupe « Super »), dit ce qu'il fait, et l'aide de Labo nomme le Super en vigueur. | `Q-06`, `Q-24` |
| A4 | Le bouton « Super » de l'en-tête dit le mode (« Super = Alt ») et bascule le verrou (`aria-pressed`) ; verrouillé, il tient Super pour un raccourci ou un appui, puis lâche. | `v2:src/ui/08-input.js:136` |
| A5 | Contrôles et sa note d'enregistrement nomment le Super en vigueur ; un raccourci enregistré sans lui est refusé avec ce nom. | `v2:src/ui/04-panels.js:118` |
| A6 | Le réglage est gardé, une valeur inconnue est jetée ; un préréglage et la réinitialisation le gardent (l'instrument du labo, `Q-17`). | 8s H5 |
| A7 | Français et anglais. | 8s H8 |
| G1 | Les trois tracés de la v2 : guides de géométrie, chaleur de la marge, graphe du focus ; trois interrupteurs de Réglages › Labo (« Tracés »), éteints par défaut, gardés, qu'un préréglage ne touche pas. | `Q-25` |
| G2 | Les guides : le cadre dans ses réservations, l'aire des fenêtres, le contour de chaque carte à sa marge ; sur chaque sortie. | `v2:src/ui/09-frame.js:163` |
| G3 | La chaleur : le contour du Deck, chaque point coloré par sa distance à la carte la plus proche (sous la marge, juste, assez ; le seuil de la vérification) ; la plus courte écrite. Elle lit le profil unique. | `v2:src/ui/09-frame.js:147` |
| G4 | Le graphe du focus : les places du modèle clavier, celle qui a le clavier, une flèche vers où mène chaque touche fléchée, demandé au même `a11yKey` que les touches. | `v2:src/ui/09-frame.js:181` |
| G5 | Une couche par sortie, au-dessus de tout, sans cible (`pointer-events: none`), cachée de l'arbre ; couleurs des jetons ; écrite seulement quand elle change ; les vérifications restent vertes. | lab rules |
| G6 | Gardés par une nouvelle page ; un préréglage les garde. | 8s H5 |
| G7 | Français et anglais. | 8s H8 |

**Limites (écrites).** Sous Ctrl+Alt, les raccourcis Super+Ctrl de la table ne se tapent pas (Ctrl est déjà
pris par le Super), comme dans la v2 ; le verrou ou Alt les donnent. Les autres instruments de la v2
(`shellInGraph`, `shellRing`) ne sont pas portés.

**Taille : M.**

## 9b — Les reçus du bloc

**Fait (2026-12-11).** R1–R6 tenus (`tools/ci.sh` : node 212/212, QA 1649/1649 sur les trois graines), prouvés par la QA « tranche 9b » et `tests/receipts.test.js`. Aucune décision nouvelle : un portage de la v2 sans choix ouvert.
Le nom de la tranche dans l'arriéré, « reçus des macros », était faux : les reçus de la v2 sont ceux de l'application du bloc de raccourcis, pas des macros.

**Objectif.** Lever la limite écrite en 8g et 8o : la v2 laisse un reçu à chaque application du bloc ; la v3
réécrit le bloc à chaque changement de la table sans en garder trace.

**Les faits (OBSERVÉ 2026-12-11).** La v2 : `applyControls(reason)` incrémente la révision, réécrit le bloc,
relit l'état des raccourcis et ajoute un reçu horodaté « rév. N · n raccourcis · k conflit(s) · raison »
(`v2:src/ui/04-panels.js:198`), un premier au démarrage (`v2:src/ui/11-main.js:7`) ; Contrôles montre les six
derniers sous « Reçus » (`v2:src/ui/04-panels.js:190`) ; les raisons : démarrage, raccourci retiré ou
enregistré, macro ou action shell modifiée, adoption, remplacement, combinaison cédée, application manuelle,
retouche importée, bloc réécrit, options de fenêtres (`v2:src/i18n.js:73-75`, `:216`) ; ils ne sont pas
gardés d'une page à l'autre (`v2:src/ui/00-core.js:119`). La v3 : `syncCtl` réécrit le bloc quand ses lignes
changent (`v3:src/render/main.js:183`), sans reçu.

**Parité à tenir (R1–R6).**

| | Invariant | Source |
|---|---|---|
| R1 | Un reçu est relu dans le fichier : la révision du bloc, le nombre de raccourcis de la table, les raccourcis qu'Hyprland n'exécuterait pas comme la table le dit (conflits et manquants), la raison, l'heure. Une fonction pure (`receiptOf`), testée. | `v2:src/ui/04-panels.js:198` |
| R2 | Chaque changement de la table en laisse un, avec sa raison : raccourci enregistré ou retiré, adoption, combinaison cédée, retouche importée, bloc réécrit, macro ou commande créée, modifiée, supprimée, table d'origine, options de fenêtres. Un changement qui ne réécrit pas le bloc (une macro vide) laisse un reçu à la révision du fichier. | `v2:src/i18n.js:73` |
| R3 | Une option ou une règle de fenêtres écrite dans le bloc laisse « options de fenêtres ». | `v2:src/ui/00b-wmopts.js:94` |
| R4 | Le premier reçu est « démarrage » ; ils ne sont pas gardés d'une page à l'autre, comme dans la v2. | `v2:src/ui/11-main.js:7` |
| R5 | Contrôles › « Reçus », entre les écarts et la table : les six derniers, le plus récent d'abord ; français et anglais. | `v2:src/ui/04-panels.js:190` |
| R6 | La QA prouve la création et la suppression d'une macro, une option de fenêtres, la nouvelle page et l'anglais. | 8t |

**Limites (écrites).** Le labo n'appelle pas `hyprctl` : un reçu dit ce que le fichier dit, pas ce qu'un
Hyprland vivant aurait chargé. Le bouton « Appliquer » de la v2 n'a pas d'équivalent : la v3 écrit le bloc à chaque changement.

**Taille : S.**

## 9c — Aucun liseré de bord : chaque sens a son signe

**Fait (2026-12-11).** E1–E7 tenus (`tools/ci.sh` : node 215/215, QA 1659/1659 sur les trois graines), prouvés par la QA « tranche 9c » et `tests/edge-stripe.test.js`. Décisions `Q-26`, `Q-27`, `Q-28`.

**Objectif.** Porter dans le labo la règle du système de design (forge `gnu6/gnosix.ds` #1, décidée par l'opérateur le 2026-12-11) : un aplat de couleur sur un seul bord d'un élément (le liseré à gauche d'une rangée choisie) est interdit, et l'enlever ne suffit pas, chaque usage dit quelque chose et reçoit son propre signe.

**Les faits (OBSERVÉ 2026-12-11).** Cinq liserés dans `v3:template.html` : la rangée courante de la navigation des Réglages, le module Dictée qui enregistre (`.bar .module[aria-pressed]`), l'espace actif de l'enveloppe « Espaces » (`.envelope .eb[aria-pressed]`), le préréglage en vigueur, la notification critique (`inset 3px 0 0 var(--alert)`). La v2 n'en avait qu'un, celui de la navigation des Réglages (`v2:template.html:74`). L'issue décrivait à tort le contexte 2 comme « le module dont l'enveloppe est ouverte » : c'est la Dictée en cours, qui porte déjà son anneau `.rec` ; le module ouvert (`aria-expanded`) n'a aucune marque, ni en v2 ni en v3. D4 (« sélection = fond + liseré ») est amendée par la règle.

**Parité et règle à tenir (E1–E7).**

| | Invariant | Source |
|---|---|---|
| E1 | Aucun liseré : aucune ombre intérieure poussée d'un bord vertical sans flou, aucune bordure latérale de 2 px ou plus, ni dans le CSS du labo ni dans son JS, ni à l'exécution (un balayage des styles calculés, pseudo-éléments compris, au repos, dans les Réglages, dans le centre). Un filet de 1 px qui sépare deux zones ne marque rien et reste permis. | gnosix.ds #1 |
| E2 | Où l'on est : la rangée courante des Réglages est de la matière de la page, qui devient une feuille `surface-2` ; dans la dernière colonne de la navigation, elle s'ouvre sur sa page par un pont et deux congés ; dans une autre colonne, ou sortie de la navigation par défilement, elle garde la matière sans pont (`Q-27`). | gnosix.ds #1, 1 |
| E3 | Sur la feuille de la page, ce qui était une boîte `surface-2` (encadrés, `kbd`, badges, `select`, bouton secondaire, étapes d'une macro, état du bloc) est creusé (`--well`), le vocabulaire « entailles » de Q-08. | Q-08 |
| E4 | Lequel parmi ses pairs : la liste des espaces est un sillon, l'espace actif est l'arête qui en sort (lumière en haut, ombre dessous). | gnosix.ds #1, 3 |
| E5 | Ce qui est en vigueur : le préréglage appliqué porte une seule puce (le triangle d'AMD-001) devant son nom ; sa rangée reste neutre. | gnosix.ds #1, 4 |
| E6 | L'urgence : une notification critique porte la rangée de puces d'AMD-001 en `--alert`, espacées sur sa hauteur ; une autre n'en porte pas. | gnosix.ds #1, 5 |
| E7 | Les soulignés restent permis, bornés : horizontaux, sous le texte, pas plus larges que lui. Le choix d'un segmenté est une décoration du texte ; l'onglet actif d'un groupe, un pied de 2 px de son titre (qui se coupe en ellipse). | gnosix.ds #1, question |

**Limites (écrites).** Le « col » (le module ouvert d'où pousse son enveloppe, `gnosix.ds` #1, 2) n'est pas fait ici : il change la matière et le placement de l'enveloppe, une tranche à part (`Q-27`), faite en 9d. Le module Dictée en cours garde son anneau `.rec`, qui n'est pas un liseré. Les pixels ne sont pas comparés (`Q-18`) : la forme du pont est vérifiée par sa géométrie (il touche la page, au niveau de la rangée) et sur capture.

**Taille : S.**

## 9d — Le col : l'enveloppe se tient à son module

**Fait (2026-12-11).** D1–D6 tenus (`tools/ci.sh` : node 220/220, QA 1668/1668 sur les trois graines), prouvés par la QA « tranche 9d » et `tests/envelope-anchor.test.js`. Décisions `Q-29`, `Q-30`.

**Objectif.** Le dernier point de `gnosix.ds` #1 : le module ouvert est le col de son enveloppe, une seule matière. En le préparant, une régression est apparue : la v3 collait toujours l'enveloppe au coin du cadre, alors que la v2 et le shell la tiennent à son module.

**Les faits (OBSERVÉ 2026-12-11).** La v2 centre le popover de la Bar sur l'ancre de son module, borné au côté (un arc du coin et un congé de chaque côté), et le soude au coin quand son bord passerait à moins de l'arc + `cornerSnapPx` d'un bout (`v2:src/ui/09-frame.js:102`) ; deux réglages, « Popovers collés au coin » (activé) et « Distance de collage » (40 px) (`v2:src/ui/00-core.js:49`). Le shell centre son popout sur l'ancre de son module, borné (`shell:crates/gnos-ux-gpui/src/bar_audio_popout.rs:46`, `shell:crates/gnos-ux-gpui/src/bar_popout_host.rs:870`). La v3 le partait toujours du coin (`railContributors`, avant 9d). La revue 04 avait écrit « comme dans la v2 » : c'était vrai seulement pour un module près du coin.

**Parité à tenir (D1–D6).**

| | Invariant | Source |
|---|---|---|
| D1 | L'enveloppe est centrée sur le module qui l'a ouverte (son centre le long du rail, lu dans les pixels de la sortie) ; la régularisation la joint à la Bar par deux congés : le module est son col. | `v2:src/ui/09-frame.js:102` |
| D2 | Bornée au côté : un arc du coin et un congé à chaque bout ; une enveloppe trop longue pour se tenir centrée se soude au premier coin, sans dépasser le côté. | `shell:crates/gnos-ux-gpui/src/bar_audio_popout.rs:46` |
| D3 | Collée au coin, comme dans la v2 : si son bord passerait à moins de l'arc + la distance de collage d'un bout, elle part du côté voisin, d'équerre, à ce bout-là (l'un ou l'autre). | `v2:src/ui/09-frame.js:104` |
| D4 | Réglages › Bar › Panneaux : « Panneaux collés au coin » (activé) et « Distance de collage » (0–120 px, 40), des réglages qu'un préréglage remet à leur défaut. | `v2:src/ui/00-core.js:49` |
| D5 | D'un module à l'autre, une coupe, comme sa taille (`Q-30`) ; un toast cède la place : après l'enveloppe, sinon avant, sinon le centre le garde. | `Q-30` |
| D6 | Français et anglais ; la QA prouve le centre, le coin, le déplacement, les deux réglages, l'anglais, et un côté régulier. | 8t |

**Limites (écrites).** Pas de glissement d'un module à l'autre (la v2 glissait par ressorts, le shell fait passer le corps d'une forme à l'autre, FOCUS-01B) : une tranche à part si l'opérateur la veut. Le module ouvert n'a pas de marque propre : la forme dit le lien.

**Taille : S.**

## 9e — Campagne de portage : tout le design de la v2

**Fait (2026-12-11), en local.** P1–P15 tenus (chiffres dans `STATUS.md`). Décisions `Q-31` à `Q-37`. Parité, réglage par réglage : `parite-v2.md`.

**Objectif.** L'opérateur : « intégrer proprement l'ensemble du design v2. Le but de la v3, c'est d'avoir une meilleure v2, une v2++, une base solide. » Chaque choix de la v2 devient un réglage. Les apports de la v3 restent comme garde-fous et ne retirent rien (`Q-31`). Les commits restent locaux : la chaîne complète (`tools/ci.sh`, `cargo xtask ci`), la poussée et la MR viennent une fois toute la v2 portée.

| | Lot | Réglages | QA |
|---|---|---|---|
| P1 | Matière et faces | le fond et les faces de fenêtres de la v2, Apparence, épaisseur de la Bar, bord et réserve du Deck | port P1 |
| P2–P4 | Deck, gestes, mouvements, surfaces | la vague, les délais du geste, les contrats éditables, les politiques des surfaces | port P2–P4 |
| P5–P6 | Cadre de focus, vols, cadre, Deck masqué | le dégradé et `col.active_border`, la durée des vols, l'épaisseur du cadre, « Masqué jusqu'au bord » | port P5–P6 |
| P7 | Glissement de l'enveloppe (`Q-32`) | « Glissement du panneau » | port P7 |
| P8 | Formes des modules (`Q-33`) | jetons, cartes, bouton + menu, selon la place ; taille, jetons serrés | port P8 |
| P9 | Ivoire (`Q-34`) | un thème clair entier, les paires de contraste testées | port P9 |
| P10 | Le clavier du shell, le cube (`Q-35`) | anneau, flèches vers la Bar et le Deck, animation du cube | port P10 |
| P11 | Tray, OSD, réglages rapides, musique | les menus d'app, la molette du volume, le panneau d'état de la v2, la rangée média | port P11 |
| P12 | Nom au survol | « Nom au survol », sa hauteur, sa politique | port P12 |
| P13 | Formes de cache (`Q-36`) | pochette, tranches, rangée, « S'ouvre au survol » | port P13 |
| P14 | Un panneau par module | « Panneaux des modules » | port P14 |
| P15 | Avancé | « Retrait des cartes du bord », la forme gardée | port P15 |

**Divergence écrite.** La défausse de la v2 n'est pas portée (`Q-37`).

**Taille : L.**

## 10 — La matière : extrusion à ressorts, rendu GPU, Bar au-delà de la v2

**Pourquoi.** La campagne 9e a mal porté l'extrusion (`Q-38`) : seule la bulle de dictée sort de sa carte. La matière est le cœur de Gnosix. Décisions `Q-38` à `Q-41` ; recherche du 2026-12-11 (ressort de GPUI, limites de GPUI, Wayland). Deux volets **en parallèle** (`Q-39`). L'intégration de 9e est suspendue jusqu'à ce que ce chantier soit fait.

### Volet labo (decklabv3, cette branche)

| | Lot | Ce qui est fait | Preuve |
|---|---|---|---|
| M1 | Le ressort | `src/motion/spring.js` : portage exact de `SpringConfig::step` et `step_ramp` de GPUI (propagateur analytique, vitesse gardée au changement de cible, mouvement réduit = cible immédiate) ; préréglages nommés et paramètres directs (raideur, amortissement, masse) par sorte de surface | tests node contre des valeurs calculées du Rust |
| M2 | L'extrusion de toutes les surfaces | chaque surface (enveloppe, fiche, panneau, AppStack, nom au survol, toast, OSD, dictée) a un état d'extrusion (ancre, col, profondeur) mené par ressorts : le col part du module, la profondeur pousse, le contenu est découvert par la matière (jamais de fondu), interruption en plein vol, rétraction dans le module avant le retrait, migration d'un module à l'autre ; « Un par module » devient une forme réelle (plusieurs cols) ; **styles d'extrusion** réglables (`Q-40`) | QA : courbes échantillonnées, interruption, rétraction, contenu jamais hors de la matière |
| M3 | La matière en WebGL | un canvas rend la matière depuis le profil (`profile.js` reste l'oracle) : distance signée, union lissée, anticrénelage `fwidth`, couleurs des jetons ; le contenu découpé par la même forme (`clip-path` tiré du même profil) ; repli SVG ; **styles de contour** réglables (congé circulaire ou continu, douceur de l'union, arête) | QA : pixels du bord, régularité, contenus contenus ; captures |
| M4 | La Bar au-delà de la v2 (`Q-40`) | modules en bosses (le panneau naît de la bosse) ; manipulation directe (glisser sur le module, l'OSD = le module qui grandit) ; modules qui bourgeonnent (l'état se déplie, l'enveloppe se divise et se réunit) ; gouttes (tray, notifications qui tombent dans le centre) ; chacune un réglage | QA par piste ; captures |
| M5 | Le matériau | lumière, grain, verre sur la scène du labo (le canvas compose fond et matière) ; réglages ; parité de paramètres avec le shader GPUI | captures ; tests de jetons |

### Volet shell (GPUI, branche à part depuis `main`)

| | Lot | Ce qui est fait | Preuve |
|---|---|---|---|
| G1 | Vendorer le moteur Linux | `gpui-pre-wgpu` 0.3.5 dans `vendor/` (avis Apache-2.0 gardés), `gpui-pre-linux` pointé dessus ; aucun changement de comportement | `cargo xtask ci` vert |
| G2 | `MatterPrimitive` | primitif de scène (profil compact, contributeurs, congés, union lissée) et pipeline WGSL : couverture analytique, couleur des jetons | test de rendu hors écran ; capture |
| G3 | Contenu découpé | le contenu des surfaces découpé par la même distance (masque de contenu non rectangulaire) | capture ; test |
| G4 | Une forme, trois usages | régions de flou et d'entrée tirées du même profil en rectangles, au même commit que le tampon | test des régions ; observation sur l'instance vivante |
| G5 | Ressorts et extrusion | `SpringConfig` de GPUI sur les paramètres de matière, mêmes réglages que le labo (M1) | instance vivante, accord de l'opérateur |
| G6 | Matériau interne (`Q-41`) | passe qui rend la scène du shell en texture, lue par le shader de matière (réfraction, verre) | capture ; mesure de coût sur la RTX 3070 |

**Ordre.** M1 → M2 → M3 dans le labo ; G1 → G2 en parallèle ; puis M4, G3–G4, M5, G5–G6. Le labo fixe le dessin et les réglages ; le shell porte ce que le labo a prouvé.

**Taille : XL.**

