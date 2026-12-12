# ADR-DL3-01 : le découpage de decklabv3

**Statut :** proposé
**Date :** 2026-12-09
**Décideur :** l'opérateur

## Contexte

decklabv2 fait environ 5 900 lignes, en deux couches :
- des modules purs : `wm`, `material`, `motion`, `cards`, `focus`, `springs`, `controls`, `catalog`, `i18n` ;
- une interface DOM de 16 fichiers concaténés dans une seule portée (`build.py`).

Elle a servi à trouver le produit : le jeu, la cache, les contrats de mouvement, deux sorties, la Bar au survol, l'enveloppe. Sa structure ne tient plus.

### Les forces en présence

1. **Un état global échangé.** `useOutput` échange une trentaine de globales à chaque sortie. Huit défauts de la revue 01 sur dix en viennent : compteurs, `held` global, vols qui lisent la mauvaise sortie.
2. **La forme est calculée par morceaux.**
   - `material.js` calcule bien un profil par côté : le Deck en enveloppe gonflée, plus des blocs d'extrusion.
   - Mais la Bar, ses popovers, l'enveloppe et les surfaces du Deck sont dimensionnés à la main (`surfaceSize`).
   - La critique 02 en relève deux bloquants : le contenu qui déborde de sa forme, et le contour en marches. Le contour en marches est aussi le défaut ouvert du shell.
3. **Aucune sémantique.** Les rôles, l'ordre clavier et les zones sûres ne viennent d'aucun modèle (revue 03, R1, U1 et U2).
4. **Le shell recalcule sa topologie à chaque titre ou focus** (défaut ouvert, `STATUS.md`). Le labo doit montrer la classification qui l'évite.
5. **Le contrat in.gnu6 :**
   - le moteur possède l'identité, les relations, la topologie et la déformation ;
   - le monde se compose d'entités, de relations, d'obstacles, de zones sûres, d'occlusion, de confinement et de proximité ;
   - un moteur de rendu ne redéfinit pas la topologie ;
   - aucune collection de règles « si près du bord » ne devient l'ontologie.
6. **Le transfert vers gnos-ux-gpui.** `rail_topology.rs` (TOPO-01 : `RailSide`, `RailMetrics`, `Relocation`, insets) et `topology_wake.rs` existent déjà. Le labo doit parler leurs types pour que le portage soit une traduction, pas une réinterprétation.

## Décision

Réécrire le labo en **un moteur de scène pur et un moteur de rendu qui le projette**. L'état devient explicite, par sortie. La topologie est une fonction de la scène, recalculée seulement par une transaction topologique.

```
decklabv3/src/
  scene/        entités, relations, identifiants, instantané (schéma + aller-retour)       pur
  wm/           modèle Hyprland (espaces, groupes, cache, focus), réducteur d'intentions    pur
  topology/     sorties, réservations (TOPO-01), zones sûres, négociation d'espace,
                profil unique (cadre + Bar + Deck + extrusions), contrôle de courbure       pur
  motion/       contrats, registre sans doublon, vols qui tiennent leurs références         pur
  a11y/         rôle par type d'entité, ordre clavier par région, noms composés             pur
  tx/           transactions : intention → (scène′, classe) ; ordonnanceur par classe       pur
  render/dom/   une racine par sortie ; projette scène + profil + rôles ; mesure le contenu
  lab/          inspecteur, QA, captures, vérifications (anciennement 09b-checks)
```

Ces modules sont des ES modules ordinaires. `build.py` les assemble en un seul fichier HTML hors ligne, comme aujourd'hui, mais il n'y a plus de portée partagée : les dépendances sont des imports.

### 1. La forme unique (topology/profile)

- **Une seule forme par sortie.** Le contour de la matière est calculé en un seul passage. C'est le rectangle du cadre, dont chaque côté porte un profil H(u). Les contributeurs sont :
  - la Bar, avec son épaisseur et son état de survol ;
  - le Deck, avec l'enveloppe gonflée des cartes, dont les cartes repliées et les cartes sorties ;
  - toutes les extrusions : fiche, panneaux, enveloppe, popovers.
- **Pas de recomposition à la main.** Les contributeurs sont combinés par `smax` à rayon fixe (déjà dans `material.js`), puis lissés. Il n'y a plus de « palier » posé par un appelant.
- **Les invariants sont des contrôles, pas des vœux :**
  - aucun palier plus étroit qu'un congé (cela supprime l'encoche de la première carte) ;
  - un rayon de courbure minimal sur tout le contour, mesuré sur le chemin échantillonné ;
  - toute entité contenue reste à au moins m du contour (la marge actuelle, généralisée aux surfaces).
- **Le contenu dicte la forme.** Le rendu mesure le contenu de chaque surface (taille intrinsèque) et la topologie l'accepte, borné par la zone sûre de la sortie. Au-delà, la surface passe en colonnes ou défile, mais ne coupe jamais. Le contrôle « aucun nœud hors de sa forme » corrige les quatre débordements de la revue 02.

### 2. Le vocabulaire in.gnu6 (scene)

| in.gnu6 | decklabv3 | Exemples |
|---|---|---|
| entité E | `Entity { id, kind, output, owner }` | fenêtre, carte, cache, module, surface, Bar, Deck |
| relation R | `attachedTo` (une extrusion sort de son hôte), `represents` (carte → fenêtre) | fiche → carte, enveloppe → Bar |
| confinement C | `within` | carte ⊂ Deck, cache ⊂ poche, contenu ⊂ surface |
| obstacle O | `reserves` | Bar réservante, Deck, découpe d'écran |
| zone sûre S | `safe(entity)` | cible de 32 px d'un jeton, zone intérieure d'une sortie |
| occlusion Ω | `over` | le Deck recouvre les fenêtres ; une carte soulevée passe au-dessus de la lèvre |
| proximité d | `distance` | aimantation, survol de bord, dépôt |

- **Le type d'entité porte tout ce qui en découle :** le rôle ARIA (revue 03, R1), sa région clavier, sa taille de cible minimale, son contrat de mouvement par défaut.
- **Le moteur de rendu ne déclare rien.** Il projette ce qu'il reçoit.

### 3. Sorties et réservations (topology/outputs)

- **Un `Output` est une valeur :** `{ id, desc, rect, scale, rail: RailSide, metrics: RailMetrics, ws: {active, previous, special}, pointer, surfaces: pile }`.
- **Tout ce qui est par sortie y vit.** C'est le cas des ressorts, des vols et de la pile de surfaces. Il n'y a plus de `useOutput` : chaque fonction reçoit la sortie qu'elle traite.
- **Les réservations sont déclarées par des entités et résolues par sortie :**
  - la Bar réservante ou survolante (`barRevealReserves`) ;
  - le Deck ;
  - une surface épinglée.
  Elles produisent les insets de la zone de travail (`winArea`) et le déplacement des tiroirs qui partageraient le bord du rail, avec la même règle que `rail_topology.rs`.
- **Le changement de bord du rail** reprend `Relocation` (retrait, puis reprise de progression), pour que le labo et le shell aient la même continuité.
- **Une traversée de sortie est une transaction** qui change `output` sur une entité. La revue 01 (défaut 5) disparaît par construction : le vol garde sa référence à l'entité et non à une globale.

### 4. Les transactions minimales (tx)

Chaque intention produit `(scène′, classe)`. La classe dit ce qui doit être recalculé :

| Classe | Exemples | Recalcul |
|---|---|---|
| `topology` | carte ajoutée ou retirée, surface ouverte ou fermée, réservation, taille mesurée qui change, bord du rail | profil + zones sûres + ordre clavier |
| `motion` | survol, vague, vol | profil seulement à partir des positions animées (pas de renégociation) |
| `paint` | titre, focus, icône, état armé ou rangé, horloge | rien de la topologie : rendu et noms accessibles seulement |
| `semantics` | langue, réglage non géométrique | textes, puis remesure, ce qui peut produire une transaction `topology` |

- **Un compteur `topologyRevision` est visible dans l'inspecteur.** La QA vérifie que mille changements de titre ou de focus ne le font pas bouger. C'est la démonstration attendue pour le défaut du shell, et la forme que `topology_wake.rs` pourra reprendre.

### Ce que la v3 corrige par construction

| Revue | Constat | Où |
|---|---|---|
| 01 · 1, 2, 9 | compteurs, groupes perdus, import qui plante | `scene` : identifiants dérivés de l'état, instantané validé par schéma |
| 01 · 3, 7 | sauvegarde incomplète, focus de repli | `scene` : aller-retour sur tout l'état ; `wm` : une seule règle de focus |
| 01 · 4, 6 | doublon de contrat, reprise sans angle ni face | `motion` : registre qui refuse ; reprise depuis l'état dessiné complet |
| 01 · 5, 8 | vol orphelin, rectangle non mis à l'échelle | `Output` explicite ; géométrie lue sur le rectangle dessiné |
| 02 | débordements, marches, grammaire multiple | `topology/profile`, mesure du contenu, jetons de design |
| 03 · R1, R2, R3, C2 | rôles et noms | `a11y` projeté depuis le type d'entité |
| 03 · U1 | cibles | zone sûre minimale par type, protégée par la topologie |
| 03 · U2, U3 | ordre clavier, Échap | régions issues de la topologie ; une pile de surfaces par sortie |
| 03 · mouvement réduit | transitions CSS restantes | aucune transition CSS : tout passe par `motion` |

## Options considérées

### Option A : refactoriser la v2 en place
| Dimension | Évaluation |
|---|---|
| Complexité | moyenne, mais diffuse |
| Coût | faible au départ, croissant |
| Correction des racines | partielle : les globales échangées restent sous-jacentes |
| Transfert vers gnos-ux | faible : la portée partagée n'a pas d'équivalent Rust |

**Pour :** la QA reste verte à chaque pas ; aucune perte de fonction.
**Contre :** la portée unique et `useOutput` sont la racine ; les corriger touche tout, sans frontière nette.

### Option B : moteur de scène pur et rendu projeté, avec une nouvelle base (proposée)
| Dimension | Évaluation |
|---|---|
| Complexité | élevée au début, puis locale |
| Coût | réécriture de l'interface ; `wm`, `material`, `motion`, `cards` et `controls` sont repris et durcis |
| Correction des racines | complète : état explicite, une forme, transactions classées |
| Transfert vers gnos-ux | fort : les modules purs ont la forme des types Rust (`RailSide`, `Relocation`, la révision de topologie) |

**Pour :** c'est le contrat in.gnu6 appliqué au labo ; les quatre axes deviennent testables dans node, sans navigateur.
**Contre :** la parité avec la v2 prend plusieurs tranches ; il faut tenir la v2 comme référence.

### Option C : construire directement sur le moteur in.gnu6
| Dimension | Évaluation |
|---|---|
| Complexité | élevée, avec une dépendance externe |
| Coût | dépend de la surface publique d'in.gnu6, qui n'a pas de projection JS stable pour un shell |
| Correction des racines | complète |
| Transfert vers gnos-ux | indirect |

**Pour :** une seule source de vérité.
**Contre :** cela fait dépendre le labo du calendrier d'in.gnu6 et cela mélange deux autorités (§5, « No silent authority amplification »).

## Arbitrage

B garde l'**ontologie** d'in.gnu6 sans en prendre la **dépendance**. Les noms et les relations sont ceux du contrat, ce qui permettra de brancher C plus tard sans tout renommer. A ne traite pas la racine relevée par les trois revues.

## Conséquences

**Plus facile :**
- tester la forme, les réservations et les transactions dans node ;
- porter vers Rust module par module ;
- ajouter une troisième sortie ;
- prouver le défaut « transaction à chaque titre » et son correctif.

**Plus difficile :**
- les premiers jours ne montrent pas grand-chose à l'écran ;
- deux labos coexistent (v2 figée, v3 en cours).

**À revoir :**
- le coût du profil unique à 60 images par seconde sur deux sorties (budget par image à mesurer) ;
- le passage en colonnes contre le défilement des surfaces trop grandes ;
- la place de `controls.js`, qui touche à la fois `tx` et `lab`.

## Tranches

1. [x] `scene` + `wm` + instantané (schéma, aller-retour, identifiants dérivés). Tests node portés depuis `tests/`, plus les défauts 01 · 1, 2, 3, 7 et 9 en tests de régression.
2. [x] `topology/outputs` + réservations TOPO-01 + `tx` avec `topologyRevision`. Test des 1 000 titres.
3. [x] `topology/profile` unique avec ses contrôles (palier, courbure, marge, contenu contenu).
4. [x] `render/dom` minimal par sortie (cadre, Bar, Deck, fenêtres) et mesure du contenu.
5. [x] `motion` durci (registre, reprise complète) et vols par entité.
6. [x] `a11y` (rôles, régions, Échap, pile de surfaces) avec contrôles automatiques : rôles, cibles ≥ 24 px, contraste des jetons.
7. [ ] Parité fonctionnelle : la cache, les cartes locales, l'enveloppe, les Réglages et les traversées. La QA de la v2 est rejouée comme suite de parité.
8. [ ] Le carnet de parité Gnosix (panneaux remplis, dictée, AppStack v2…) sur la base v3.

La v2 reste figée dans `docs/prototypes/decklabv2*` comme référence jusqu'à la fin de la tranche 7.

## Tranche 3 : ce que mesure le contrôle

![v2 contre v3](img/profile-compare.png)

Le même rang de cartes, survolé sur la deuxième, est passé au contrôle de régularité :
- la **v2** (`smax` k = 8, congés aux pieds seulement) présente une encoche de **13,3 px** à droite de la carte survolée. C'est la marche relevée par la critique 02 ;
- la **v3** passe le contrôle : fermeture au rayon 24, ouverture au rayon 8, et la marge de 6 px est tenue au-dessus de chaque carte.

Le contrôle de régularité est la définition même de la contrainte de courbure. Un profil est régulier si la fermeture et l'ouverture le laissent inchangé, à un pas d'échantillon près. Il ne reste alors aucun palier plus étroit qu'un congé, aucun coin concave sous le rayon du congé, aucun coin convexe sous le rayon d'arrondi.

Le coût mesuré est sous 8 ms par côté pour 14 cartes et une extrusion, sur 1 900 px (test de budget). Il reste à le mesurer dans le navigateur avec deux sorties, en tranche 4.

## Tranche 4 : la scène projetée

- Chaque sortie a sa vue, qui projette le store. Aucune globale n'est échangée : chaque vue reçoit sa sortie.
- La vague de survol est une **motion** : le profil unique est recalculé à chaque image à partir des cartes animées. La QA vérifie, pendant le survol des cartes 1, 2, 4 et 7, que le contour reste régulier et que la marge tient. Le survol ne fait aucune révision de topologie.
- La mesure du contenu est une transaction de topologie seulement quand la taille change. L'horloge change de texte chaque minute (paint), mais sa taille n'est remesurée que quand elle varie.
- **Coût mesuré dans le navigateur :** environ 0,4 ms par image pour la sortie principale (7 cartes) et 0,2 ms pour la sortie portrait. Le budget par image est donc largement tenu.
- Le banc des 1 000 titres dans le navigateur donne 0 révision de topologie pour 2 000 transactions, en environ 135 ms.

## Tranche 5 : le mouvement durci

- **Défaut 01 · 4.** Ce n'était pas qu'un doublon : `held.card → desktop.window` désignait deux gestes, une fenêtre tenue qui revient en se repliant et une carte tenue qui s'ouvre en se retournant. La v3 a deux lieux, `held.window` et `held.card`, et le registre refuse tout second contrat pour les mêmes bouts.
- **Défaut 01 · 6.** La face est une phase continue φ : 0° pour la première face, 180° pour la seconde, de chant à 90°. Une reprise part du rectangle, de la rotation et de la phase en cours, puis atterrit à plat sur la face que montre sa cible. Le test le vérifie à 20, 45, 55, 70 et 95 % du vol.
- **Défaut 01 · 5.** Un vol tient l'identifiant de son entité et de sa sortie. `carryFlight` le traduit dans l'espace de l'autre sortie sans lire aucune globale.
- **Défaut 01 · 8.** `drawnRect` part de la taille dessinée, l'échelle comprise, centrée sur l'élément.

## Tranche 6 : l'accessibilité vient du modèle

- **R1 · les rôles.** Ils sont projetés depuis le type d'entité : Bar et Deck en `toolbar`, modules et cartes en `button`, fiche en `menu` avec ses `menuitem`. La vue n'en décide aucun.
- **U2 · un seul ordre clavier.** Tab passe d'une région à l'autre (surface ouverte, Bar, Deck, fenêtres), et les flèches se déplacent à l'intérieur selon l'axe de la région. Une Bar verticale ignore gauche et droite ; une Bar en haut les utilise. Chaque région se souvient de sa place.
- **U3 · Échap.** Une fiche ouverte à la souris, avec le clavier sur une autre carte, se ferme avec Échap. Le focus revient à la carte de la fiche. C'est vérifié dans le navigateur.
- **R2 et R3 · les noms.** Le nom du module d'état est composé : « Wi-Fi gnu6-lab, Bluetooth activé, volume 62 % ». Les cartes portent leur état dans `aria-description`.
- **U1 · les cibles.** Modules et cartes ont au moins 32 px, les lignes de menu au moins 24 px. Le contrôle tourne à chaque passage de la QA.
- **P2 · le contraste.** Les jetons sont la seule source des couleurs, posés en variables CSS au démarrage. Huit paires texte/fond (4,5:1) et interface (3:1) sont vérifiées dans node.
- **Mouvement réduit.** Il n'y a aucune transition CSS : la QA le vérifie sur tous les éléments. La vague se pose en une image.
- **La première surface de la v3.** La fiche d'une carte est mesurée, négociée (elle s'ajuste, puis passe en colonnes, puis défile) et extrudée dans la forme unique. La QA vérifie qu'elle contient son contenu. Ouvrir la fiche et la mesurer font exactement deux révisions de topologie.

Reste ouvert : la bordure de la fenêtre active transparaît légèrement à travers la matière, opaque à 94 % (critique 02, 🟢). Cela relève du rendu de la matière (flou, opacité), qui viendra avec la parité.

## Tranche 7a : la matière, les vols, la cache

- **La matière.** C'est le fond d'écran flouté et teinté, découpé par le chemin du contour, comme dans la v2. Une première version avec `backdrop-filter` couvrait tout l'écran, parce que la découpe se perd sous une sortie mise à l'échelle. La QA ne l'avait pas vu : elle compare désormais les pixels du trou, matière affichée ou masquée.
- **Les actions de la fiche volent par contrat.** « Ouvrir » et « Nouvelle fenêtre » font voler la carte vers la fenêtre (`deck.hand.card → desktop.window`, retournement), et la fenêtre reste cachée jusqu'à l'atterrissage. « Ranger » replie la fenêtre dans la cache (`desktop.window → deck.stash.card`). La fiche de la cache liste les fenêtres repliées, et « Ressortir » les fait revenir.
- **Ranger est un paint.** Le nombre et la carte du dessus sont l'état de l'entité cache. Aucune révision de topologie n'a lieu, ce que la QA vérifie.
- **Le contrat des contributeurs.** Un coin de bloc doit avoir un rayon au moins égal au rayon d'arrondi plus un pas d'échantillon. Le test le vérifie sur 24 positions de bloc.

## Tranche 7b : la Bar au survol et son enveloppe

- **Le dévoilement est une motion, pas une réservation.** Il entre dans la forme comme une bande sur le côté du rail, et la fenêtre de travail ne bouge pas. Une révision de topologie a lieu seulement quand le réglage change (Bar toujours affichée ou réservante).
- **L'enveloppe part du coin du cadre** et le rejoint sans congé, comme dans la v2, que la critique 02 avait retenue. Elle est mesurée à son contenu : changer d'onglet est une transaction de topologie, basculer un commutateur est un paint.
- **Ouverture.** Elle s'ouvre après un temps de survol (180 ms) ou au clic, selon le réglage. Le mode « un panneau par module » retire les onglets.
- **Fermeture.** Elle se ferme quand le pointeur s'éloigne. Seul un focus **clavier** la retient : un focus laissé par un clic ne doit pas épingler la Bar.
- **Clavier.** Tab dans la Bar cachée la révèle. Ouvrir au clavier met le focus sur le premier élément (schéma du bouton de menu). Échap rend le focus au module qui avait ouvert l'enveloppe.
- **Les noms suivent le paint.** Le module d'état se renomme quand le Wi-Fi est coupé.
- **Les icônes.** Une icône nommée par une variable n'était pas intégrée à l'assemblage, et manquait sans bruit (Bluetooth, session). Le build refuse désormais un appel `icon(` qui n'est pas littéral, et une icône inconnue est une erreur de page.


## Tranche 7c : les Réglages, un panneau sorti du Deck

- **Un panneau, pas une fenêtre.** « Ouvrir » sur la carte Réglages fait sortir du Deck une entité `panel` (DECK-PANEL-01), rattachée au Deck et ancrée au-dessus de sa carte. C'est un bloc de la forme unique, avec les mêmes contrôles de régularité et de confinement que les fiches. Un panneau au plus par sortie.
- **La taille est mesurée une fois, à l'ouverture, sur toutes les pages.** La largeur est celle de la page la plus large (plafonnée à 520 px), la hauteur celle de la plus haute. La navigation passe en colonnes si elle ne tient pas en hauteur, puis défile en dernier recours (D3). Sur la sortie principale, elle tient en deux colonnes ; sur la sortie portrait, en une.
- **Changer de page est un paint.** `page` rejoint les champs de peinture : la forme ne bouge pas d'une page à l'autre, et la QA vérifie qu'aucune révision de topologie n'a lieu sur les 23 pages.
- **Une ligne qui ne s'applique pas reste en place, désactivée.** Par exemple, « Réserver sa place » quand la Bar est toujours affichée. La page garde ainsi la taille mesurée, et le contour ne saute pas quand un choix change.
- **Une main au repos.** Tant qu'un panneau est ouvert, la vague de survol des cartes est suspendue : elle déplacerait tout le bloc, et une page qui bouge sous le pointeur ne se lit pas.
- **La structure du shell.** On retrouve 5 catégories et 23 pages, dont 3 propres au labo (Fenêtres, Mouvements, Contrôles), marquées « labo ». Les pages qui ne simulent rien encore disent ce qu'elles attendent (D02).
- **Les pages qui agissent :**
  - Bar : côté du rail (une transaction de topologie), affichage, réservation, délais, panneaux ;
  - Affichage : la carte des sorties ;
  - Audio, Réseau, Bluetooth, Notifications : l'état du module de la Bar (un paint, et son nom suit) ;
  - Avancé : les rayons de la matière ;
  - Fenêtres : la disposition du wm ;
  - Mouvements : la table des contrats ;
  - À propos.
- **Clavier.** Ouvrir au clavier met le focus sur le premier élément du panneau. Les flèches parcourent le panneau. Dans un groupe radio, Gauche et Droite changent le choix (schéma radio ARIA). Une glissière garde ses propres touches. Échap et le bouton de fermeture rendent le focus à la carte.
- **Défaut trouvé en cours de route.** La topologie gardait une copie de l'entité antérieure au changement de page, et la page ne se redessinait pas. Le rendu relit maintenant la scène à chaque paint.

## Tranche 7d : la main commune, les cartes locales, les traversées

- **La main commune.** Les mêmes applications sont sur les deux sorties ; Photos n'est que sur la sortie portrait. Les cartes portent leur portée (`scope: common` ou `local`), et l'ordre commun est **un seul ordre** : réordonner une carte commune sur un Deck réordonne les autres, et les cartes locales restent après les communes (J10). Mesuré : `files` passé de la première à la quatrième place sur la sortie principale donne `terminal, code, browser, files, …` sur les deux sorties, `photos` restant dernière sur la portrait.
- **Le geste de la carte** (`src/gesture/drag.js`, pur). Un appui bref est un clic ; un maintien de 180 ms lève la carte ; un déplacement précoce dans le Deck réordonne ; au-delà de 60 px du Deck, ou dès qu'on entre dans l'autre sortie, le geste devient un portage. La libération dit ce qu'elle est : une place, un lancement, une annulation.
- **La traversée est une transaction.** `hand.place` change la sortie et le confinement de la carte, et renumérote les deux ordres en une seule révision de topologie. Aucune globale n'est échangée : la cible est résolue dans le cadre de la sortie sous le pointeur. Mesuré : `card.side.8` (Photos), lâchée sur le Deck principal, passe à `output: main`, `within: deck.main`, et n'est plus dessinée sur la portrait.
- **Une carte commune ne traverse pas : elle est déjà là.** Lâchée sur l'autre Deck, elle y prend sa place et l'ordre commun suit partout. Une carte locale, elle, change de sortie et devient locale là où elle tombe.
- **Le bureau est une cible.** Lâcher une carte sur le bureau ouvre son application sur l'espace de travail actif de cette sortie, avec le vol contrat carte → fenêtre depuis la position du lâcher.
- **Échap annule le portage.** La carte revient exactement à sa place, la scène n'a pas bougé (comparaison de l'entité avant/après) et la couche de portage est vide.
- **La fiche part avec la carte.** Lever une carte ferme sa fiche : une traversée ne laisse pas une surface sur l'ancienne sortie.
- **Vérification :** 102 tests node, QA 279/279 (19 assertions neuves : main commune et locale, réordonnancement, ordre commun suivi, traversée d'une carte locale en une transaction, lancement sur le bureau, annulation).

Reste ouvert pour la fin de la 7 : une **fenêtre** portée d'une sortie à l'autre (Alt+glisser, avec annulation exacte des dispositions traversées), l'armement et le désarmement d'une carte locale depuis une pile d'applications, et la reprise de la QA de la v2 comme suite de parité.

## Tranche 7e : la traversée d'une fenêtre entre sorties

- **Alt+glisser** (le Super du labo) saisit une fenêtre ; elle suit le pointeur à sa taille saisie, au-dessus des autres, pendant que la disposition sous elle montre déjà où elle tomberait (reflow live : `dropHint`, puis `moveWindowTo` à chaque changement de cible). Aucune globale échangée : la vue de la sortie où la fenêtre est dessine l'override.
- **La traversée est un déplacement de fenêtre, pas de scène.** En entrant dans l'autre sortie, la fenêtre rejoint l'espace de travail que cette sortie montre (`moveToWorkspace`). La disposition de cet espace est photographiée **avant** qu'elle n'y entre, pour l'annulation.
- **Échap ou clic droit annule** : la fenêtre revient à son espace d'origine et chaque disposition traversée est restaurée. Mesuré : une fenêtre portée de `main` (espace 1) vers `side` (espace 2) puis annulée redonne un état complet identique — arbres, ordres, flottantes, groupes et espaces.
- **Flottantes.** Une fenêtre flottante suit le pointeur par son rectangle ; au passage d'une sortie, ses coordonnées changent de repère avec celles du pointeur.
- **Ce qui n'est pas encore porté de la v2 :** le maintien simple qui transforme une fenêtre en carte dans la main, et le clic droit qui range cette carte dans la cache. La 7e couvre la traversée de la fenêtre elle-même.
- **Vérification :** 102 tests node, QA 292/292 (traversée dessinée dans l'autre sortie, dépôt dans son espace, annulation exacte, contrôles de forme après coup).

## Tranche 7f : la fenêtre tenue devient une carte

La 7f ferme le reste ouvert de la 7e : le maintien simple et le clic droit pour ranger, portés de la v2.

- **Un appui maintenu** sur une fenêtre remplit un anneau (480 ms) puis la replie en carte dans la main : la fenêtre rejoint la cache du wm (`stashWindow`), la carte suit le pointeur, et le vol `desktop.window → held.card` fait la transformation (nouveau contrat). Un déplacement avant la fin de l'anneau annule le maintien : le déplacement de fenêtre reste sur Alt+glisser.
- **La carte tenue** se dépose sur un bureau (la fenêtre y est redessinée, avec l'indice de dépôt sous le pointeur), sur le Deck (elle reste dans la cache), ou sur rien. **Échap** la rend exactement : la photographie est prise à l'appui, avant le focus, donc l'espace et la disposition reviennent tels quels.
- **Un clic droit** sur la carte la range dans la cache sans viser le Deck (branché sur `contextmenu`, comme en v2 : Chromium n'émet pas de `pointerdown` pour le second bouton pendant un maintien).
- **Mesuré :** anneau visible à 220 ms, carte tenue à 640 ms (`wm.stash = [w1]`, cache `count 1`, `top files`) ; clic droit → carte tenue disparue, fenêtre toujours dans la cache ; dépôt sur le bureau de la sortie portrait → `ws = 2`, dessinée là, hors de la cache ; Échap → état complet identique, y compris `lastFocus`.
- **Vérification :** 102 tests node, QA 306/306 (maintien et anneau, clic droit, dépôt sur l'autre bureau, annulation exacte).

## Tranche 7g : l'AppStack, armer et désarmer la main (J10)

- **Ctrl+Espace** ouvre l'AppStack de la sortie où le clavier travaille (le labo n'a pas de Super ; Ctrl+Espace tient sa place). C'est un dialogue sorti du Deck, mesuré à l'ouverture, un par sortie.
- **La liste est celle des applications que ce Deck ne tient pas** : le catalogue (11 applications) moins les cartes du Deck. Chaque ligne offre « Armer partout » (carte commune à toutes les sorties) et « Armer ici » (carte locale).
- **Armer est une transaction.** `hand.arm` fabrique la ou les cartes en une seule révision ; une arme locale devient redondante quand la même application est armée partout et disparaît ; l'ordre commun reste avant les cartes locales.
- **Désarmer suit la portée de la carte.** La fiche d'une carte gagne « Désarmer partout » (commune) ou « Désarmer » (locale). Une commune quitte toutes les sorties ; une locale ne quitte que la sienne. `hand.disarm` retire aussi la fiche et le panneau qui s'y rattachaient.
- **Mesuré :** sur la sortie principale, la pile liste `photos, notes, mail, calc` ; « Armer partout » sur Notes crée une carte sur les deux sorties en une révision ; « Armer ici » sur Courrier ne la crée que sur la principale ; la pile de la portrait liste alors `photos, mail, calc` ; désarmer Notes retire les deux cartes ; désarmer Photos (locale) ne retire que la principale et la portrait la réinscrit dans sa pile.
- **Vérification :** 105 tests node, QA 324/324 (pile par sortie, armement commun/local en une transaction, désarmement selon la portée, fermeture).

## Tranche 7h : la disposition survit au rechargement

Première brique de la parité avec la v2 : la mémoire de disposition.

- **Au chargement**, le labo lit `decklabv3.layout` et applique l'instantané par `importLayout`, qui le vérifie **entier** : une référence cassée, un espace inconnu, une fenêtre en double le font refuser en bloc, et le seed reprend. Un instantané corrompu est retiré du stockage.
- **À chaque changement**, la disposition est comparée à la dernière écrite et sauvegardée (400 ms), plus une dernière écriture sur `beforeunload`. Aucun événement n'a besoin de la déclencher : la mémoire ne dépend pas d'une liste d'actions à maintenir.
- **La cache suit** : après l'import, le compte et la carte du dessus de la pile sont recalculés depuis le wm (`syncStash`), donc la cache restaurée s'affiche sans attendre un changement.
- **Mesuré :** une fenêtre rangée, `localStorage` écrit, rechargement → 5 fenêtres, arbres et ordres identiques (à `focus` et `previous` près), cache `count 1`, `top files`, contrôles verts.
- **Vérification :** 105 tests node, QA 326/326 (disposition identique après rechargement, cache comprise).

## Tranche 7j : le clic ouvre, les cartes-modules du Deck (décisions)

Trois décisions de l'opérateur, dont deux appliquées ici.

- **Clic gauche d'une carte = son action principale** : ouvrir ou rejoindre l'application (pour la carte Réglages, ouvrir le panneau). La fiche passe au **clic droit**, et au clavier à **Maj+F10** ou la touche Menu. Un clic gauche n'ouvre plus la fiche.
- **Les cartes-modules du Deck** (DECK-MOD-01A/B du shell) : chaque sortie porte une carte **Réglages** et une carte **Applications** à la fin de la rangée, avant la cache. Un clic ouvre leur surface — le panneau du Deck pour les Réglages, l'AppStack pour Applications. Ce ne sont pas des cartes de la main : ni armables, ni désarmables, ni glissables, et leur clic droit n'ouvre pas de fiche. Un nouveau type d'entité, `deckmodule`, les distingue des cartes.
- **La main perd l'application Réglages** : la main commune est les six applications (Fichiers, Terminal, Code, Navigateur, Musique, Discussion), la portrait garde Photos en local. L'AppStack exclut les deux entrées de module.
- **Ctrl+Espace reste** un raccourci pour l'AppStack ; les cartes-modules sont le chemin visible.
- **Mesuré :** un clic gauche sur une carte dont l'application n'est pas ouverte sur l'espace crée sa fenêtre (pas de fiche), un clic sur la carte Applications ouvre l'AppStack, un clic sur la carte Réglages ouvre `panel.main.settings` ancré à cette carte, et le clic droit d'une carte-module n'ouvre rien.
- **Vérification :** 105 tests node, QA 331/331.

Reste la troisième décision : le **focus au pointeur** (curseur d'abord, réglable), traitée dans la tranche suivante.

## Tranche 7k : le curseur d'abord (troisième décision)

- **Le pointeur donne le clavier** : une fenêtre survolée prend le focus du wm ; une carte, un module de la Bar ou un élément de surface prend le focus clavier. La portée est réglable (`tout`, `fenêtres`, `non`).
- **Une touche épingle le focus** sous le curseur : le pointeur ne le reprend qu'après `retakePx` (8 px) quand `mouseRefocus` est actif, ou seulement en entrant dans un autre élément sinon. Le réglage est dans **Comportement**, avec les deux contrôles.
- **Aucun vol pendant un geste** : le focus au pointeur est suspendu pendant la saisie d'une carte, le portage d'une fenêtre ou d'une carte tenue.
- **Mesuré :** survoler la carte 2 donne `card.main.2` ; survoler `w2` donne `wm.focus = w2` ; une flèche depuis la carte 2 donne `card.main.3`, un déplacement de 3 px le laisse, un déplacement vers la carte 4 le reprend ; en portée `fenêtres`, survoler une carte ne change rien et survoler une fenêtre la focalise.
- **Vérification :** 105 tests node, QA 347/347 (survol carte et fenêtre, épinglage et reprise, portée, contrôles de Comportement).

## Tranche 8a : la session — verrouiller vraiment, simuler le reste

Le premier trou de la feuille de parité : les cinq actions de session ne faisaient rien.

- **Verrouiller** affiche un écran de verrouillage daté (heure, jour), sorti du bureau : le `holder` devient
  `inert`, donc aucun clic ni touche n'atteint le shell. **Entrée**, **Échap** ou le bouton déverrouillent ;
  le focus revient au module Session.
- **Veille, fermer la session, redémarrer, éteindre** affichent un bandeau « … · simulé dans le labo »
  pendant 1,8 s, comme la v2 le dit dans un toast. C'est honnête : le labo ne peut pas éteindre la machine.
- Le bandeau (`#notice`, `role=status`) est le premier texte d'état du labo ; il ne remplace pas encore le
  système de notifications de la v2.
- **Mesuré :** la tab Session offre ses cinq actions ; Verrouiller montre l'écran et rend le bureau inerte ;
  Entrée le déverrouille ; une action simulée écrit son bandeau, qui disparaît seul.
- **Vérification :** 105 tests node, QA 352/352.

## Tranche 8b : le français et l'anglais, entiers

- **Une seule table de traduction.** Le texte français est la clé : `tr()` remplace les phrases connues au
  moment où elles sont rendues. Pas de clé sémantique à inventer ni à dériver ; une phrase absente reste
  telle quelle, et la QA la trouve.
- **La page Langue est réelle** : Français / English, appliqué tout de suite, retenu dans `localStorage`.
  La région et la disposition du clavier restent annoncées pour le shell.
- **Un changement de langue re-rend et re-mesure toutes les surfaces** (les tailles mesurées changent avec
  le texte), reconstruit les noms des cartes et des modules, et suit la locale pour le calendrier et
  l'écran de verrouillage. Les noms accessibles passent par la même table.
- **Mesuré :** après le passage à l'anglais, `lang="en"`, le panneau dit « Settings », le Deck « Files /
  Browser / Music / Chat », le relevé « rev. … topology … shape … » ; la fiche dit « Open, New window, Pin
  to the Deck, Put in the stash, Disarm everywhere » ; l'AppStack « Arm everywhere / Arm here » ; la
  session « Lock / Sleep / Log out / Reboot / Power off » ; le calendrier « Wednesday, 9 December 2026 ».
- **Le contrôle de la QA** parcourt les 23 pages des Réglages en anglais et balaie le texte visible et les
  noms accessibles : aucun français ne reste, sauf « Français » (le nom de la langue) et le signe × des
  dimensions.
- **Vérification :** 105 tests node, QA 360/360.

## Tranche 8c : les groupes de fenêtres

Premier trou de la feuille de parité après la session et les langues.

- **Raccourcis** (Alt est le Super du labo, comme en 7e) : Alt+G groupe la fenêtre focalisée ou défait son groupe ; Alt+Maj+G la sort du groupe, en tuile à côté ; Alt+` et Alt+Maj+` passent à l'onglet suivant ou précédent.
- **La barre de titre d'un groupe est un `tablist`** : un onglet par membre, celui qui est montré est `aria-selected`. Un clic sur un onglet montre ce membre et lui donne le focus, sans démarrer de maintien ni de glisser. La barre n'est redessinée que si ce qu'elle montre change.
- **Rejoindre un groupe en glissant** : `dropHint` savait déjà reconnaître la barre d'onglets. Il calcule sur la disposition sans la fenêtre portée, donc la cible ne fuit pas sous le pointeur. Le rendu lui passe maintenant la hauteur de la barre de titre (30 px). Passer sur la barre fait entrer la fenêtre dans le groupe en direct, et Échap ou le clic droit la rendent, comme pour tout portage.
- **Défaut trouvé en cours de route.** Une première version cherchait la barre sous le pointeur dans le DOM. Le reflow en direct déplaçait le groupe avant que le pointeur ne l'atteigne. La cible vient maintenant du modèle, pas de l'écran.
- **Mesuré :** Alt+G sur w7 crée g1 ; Alt+glisser une autre fenêtre sur sa barre la fait entrer (deux onglets, une seule fenêtre à l'écran) ; un clic sur un onglet le montre ; Alt+` change d'onglet ; la disposition exportée garde g1 ; Alt+Maj+G sort le membre ; Alt+G défait le reste.
- **Vérification :** 105 tests node, QA 390/390.

## Tranche 8d : le redimensionnement au bord

- **Le bord d'une fenêtre la redimensionne** (`resize_on_border` de Hyprland). La bande va de 5 px à l'intérieur de la fenêtre à 6 px dans l'interstice (`extend_border_grab_area`). Un point à l'intérieur d'une autre fenêtre appartient à cette fenêtre, jamais au bord d'une voisine. Le calcul est pur et testé (`gesture/resize.js`).
- **La cloison suit le pointeur en direct.** Le wm garde la cloison saisie même si un partage bascule sous elle. Une fenêtre flottante déplace le bord saisi, et le bord opposé reste fixe. Échap ou le clic droit rendent la disposition prise à l'appui, exactement.
- **Au clavier** : Alt+Ctrl+flèches (`resizeactive`). → élargit, ↓ allonge. Le bord qui bouge est celui qui a une voisine : la fenêtre grandit où qu'elle soit.
- **Réglage** : « Redimensionner au bord », page Fenêtres.
- **Mesuré :**
  - le curseur `ew-resize` dans l'interstice ;
  - un glisser de 160 px déplace la tuile voisine de 160 px ;
  - Échap en plein glisser rend la largeur exacte ;
  - le milieu d'une fenêtre ne montre aucun curseur ;
  - Alt+Ctrl+→ déplace le bord droit de 40 px. En dwindle, deux tuiles d'une même colonne se partagent la croissance, comme dans Hyprland, et la QA vérifie le bord plutôt que la largeur ;
  - la tuile la plus à droite grandit par son bord gauche, et Alt+Ctrl+← la ramène ;
  - réglage coupé, plus de curseur.
- **Vérification :** 110 tests node, QA 409/409.

## Tranche 8e : le fuzz

Le fuzz a deux couches.

**En node** (`tests/fuzz.test.js`), trois graines jouent chacune 2 000 intentions de scène : armer et désarmer (commun ou local), placer une carte d'une sortie à l'autre, fiches et panneaux, paint, côté de la Bar, touches du modèle clavier. Après chaque pas, on vérifie :
- la scène et les transactions ;
- les invariants de la main (`handErrors`, nouveau) : une seule main commune, dans le même ordre sur chaque Deck, les cartes locales après elles, aucune application en double, des ordres 0..n−1 ;
- qu'un paint ne bouge jamais la topologie ;
- que la réponse d'une touche est un élément qui existe.

**Dans le navigateur** (QA), 400 pas d'utilisateur au hasard : clics sur tout ce qui se presse (sauf la session et la langue), clic droit, touches, groupes, redimensionnement, AppStack, actions de carte, réglages. Après chaque pas, `modelChecks` vérifie la scène, les transactions, le wm (`checkInvariants`, désormais aussi dans les contrôles de la page), la main, et un focus posé sur un nœud visible. Tous les 40 pas, on lance aussi les contrôles vivants complets (forme, confinement, cibles). La graine se règle par `QA_FUZZ_SEED`, et la passe est verte sur les graines 2026, 7, 99, 31337, 4242 et 1.

**Ce que le fuzz a trouvé, et qui est corrigé :**
1. Une carte locale lâchée au milieu des cartes communes d'un autre Deck s'y glissait (ordre 3 parmi 6 communes). Elle se place maintenant après elles.
2. Le Deck qu'une carte quitte ne refermait pas son trou (ordres 0, 1, 3).
3. Une carte locale lâchée sur un Deck qui avait déjà son application la doublait. Les deux cartes n'en font plus qu'une, comme dans `carryHandCard` de la v2, et les surfaces de la carte partie s'en vont avec elle.
4. Un index clavier périmé après un désarmement : `key()` le ramène d'abord dans la région.
5. Ranger une fenêtre depuis la sortie portrait plantait. La cache vit sur le Deck principal, et le vol cherchait la carte cache dans la mauvaise vue. Le repli se joue maintenant dans la vue de la cache, depuis la place de la fenêtre traduite dans son repère.
6. L'AppStack ouverte ne se remesurait pas quand la main changeait ce qu'elle liste : son contenu était coupé. Elle se remesure quand sa liste change. Armer reste une seule transaction de main, suivie de la mesure.
7. Passer de « un panneau par module » à « une enveloppe » avec l'enveloppe ouverte ajoutait les onglets sans remesurer, et le contenu était coupé. Un changement de forme remet la taille à mesurer.

**Vérification :** 116 tests node, QA 502/502 (graine 2026).

## Tranche 8f : les options du wm et les règles par application

- **Une seule table** (`wm/hyprconf.js`). Chaque option a sa clé moteur, son chemin `hyprland.conf`, son contrôle et son groupe dans les Réglages. La page, le moteur et les lignes écrites en découlent, et rien n'est listé deux fois. Une valeur lue d'un contrôle revient dans le type de l'option (nombre, booléen ou texte).
- **Les règles sont des données vérifiées** (`rulesErrors`) : une application connue, une seule règle par application, une taille de 200 à 1 600 px, un espace de 1 à 10 ou spécial. Une règle épinglée doit aussi être flottante. Une modification qui ne passe pas ces vérifications n'est pas appliquée. Le moteur applique la règle à l'ouverture de l'application (`ruleFor`, déjà en place).
- **La page Fenêtres** contient :
  - les options : disposition, espaces, dwindle et master ;
  - le redimensionnement au bord ;
  - une carte par règle (flottante, largeur, hauteur, épinglée, espace, sans y aller), dont les rangées qui ne s'appliquent pas restent en place, désactivées ;
  - l'ajout d'une règle (une liste des applications sans règle, puis Ajouter) et son retrait ;
  - les lignes de `hyprland.conf`, redessinées quand une glissière se pose.
  Ajouter ou retirer une règle change la longueur de la page, et le panneau est alors mesuré de nouveau.
- **Mémoire** : les options et les règles sont gardées à part de la disposition (`decklabv3.wm`), et un jeu mal formé est abandonné en entier. Par défaut, la calculatrice est flottante en 360×520, et le courrier va sur l'espace 3 sans y aller.
- **Clavier** : dans la liste d'ajout, haut et bas restent ceux de la liste.
- **Trouvé en chemin** : `act` sur une carte armée dans le même tick plantait, faute de nœud. `act` projette la scène d'abord.
- **Pas encore fait** : le bloc signé (sha256) et l'adoption des raccourcis de la v2. La v3 montre les lignes mais n'écrit pas de fichier (fait en 8g).
- **Vérification :** 121 tests node, QA 551/551.

## Tranche 8g : la table des raccourcis et le bloc signé

- **Une seule table** (`controls/controls.js`, portée de la v2). Elle pilote les touches du labo, la page Réglages › Contrôles et le bloc écrit dans `hyprland.conf`. Les options et les règles du wm viennent de `wm/hyprconf.js` (`configLines`) et ne sont pas recopiées.
- **Les touches du labo viennent de la table.** Alt tient lieu de Super, comme avant. Un accord lié lance son action si le labo la connaît (55 actions sur 76 : fenêtres, focus, déplacement, espaces, groupes, cache, lancements, AppStack, Réglages). Les raccourcis codés en dur des groupes et du redimensionnement sont retirés ; Ctrl+Espace reste (décision 7j). Une touche tenue ne répète qu'un redimensionnement. Une ligne « labo » dans la page dit ce qui agit ici.
- **Deux écarts avec la table de la v2.** Super+Ctrl+flèches redimensionne (`resizeactive`, comme 8d). L'espace suivant et le précédent passent donc sur Super+PgDn et Super+PgUp.
- **Enregistrer un raccourci.** Un clic sur un raccourci attend l'accord suivant, et Échap y renonce. Un accord qui ne contient pas Alt (le Super du labo) est refusé. Un accord que la table tient déjà est refusé et la page le dit (« déjà pris par … »). Un accord que le fichier de l'utilisateur tient est accepté, signalé, et apparaît dans les écarts. « Enregistrer » fait de même pour une action sans raccourci. Le clavier revient sur le raccourci.
- **Le bloc signé** : `# gnosix:begin rev=N sha256=H … # gnosix:end`, les options et les règles d'abord, puis les raccourcis. Il suit la table et le wm (`syncBlock`), et la révision n'avance que si le corps change. Une retouche à la main casse la signature. Elle est alors montrée ligne par ligne et n'est jamais écrasée en silence. Deux réponses :
  - **Importer** : un raccourci ajouté à la main est adopté, un raccourci retiré est libéré, une option retouchée passe au wm si sa valeur est l'une de celles que le contrôle offre (`optionFromLine`) ;
  - **Réécrire** : la table l'emporte.
  Dans les deux cas, le bloc est réécrit, signé, une révision plus loin.
- **Les écarts** : les raccourcis chargés sont relus et classés (géré, adopté, externe, conflit, manquant). Une ligne externe peut être **adoptée** : elle entre dans la table telle quelle. Un conflit peut être tranché de deux façons : **garder la vôtre** (adopter) ou **libérer** (Gnosix retire son raccourci et laisse l'accord au fichier). Une action adoptée qu'aucun raccourci n'appelle plus disparaît avec lui.
- **Données vérifiées** : `registryErrors` (révision, actions connues, modificateurs connus, une ligne adoptée garde sa ligne, deux raccourcis sur un même accord refusés). La table et le fichier simulé sont gardés (`decklabv3.controls`), et un jeu qui ne passe pas les vérifications est abandonné en entier. `modelChecks` vérifie la table après chaque pas du fuzz. Le fuzz du navigateur presse aussi des accords de la table.
- **Pas fait** : les macros et commandes de la v2 (jokers, pas à pas), la recherche dans la table, les reçus d'application. Le labo n'appelle pas `hyprctl`.
- **Vérification :** 133 tests node, QA 643/643 (graines 2026, 7, 99).

## Tranche 8h : les notifications

- **Une liste** (`notify/notify.js`) : la plus récente d'abord, 50 au plus, vérifiée (`noticeErrors`). Le texte d'une notification est gardé en français et traduit là où il est dessiné : un changement de langue atteint aussi les notifications déjà reçues.
- **Le centre** est l'onglet Notifications de l'enveloppe de la Bar. Il contient « Ne pas déranger », « Tout effacer » et la liste, avec l'heure et un bouton pour effacer chaque notification. Un **cinquième module**, `notifs`, porte la cloche (barrée sous « Ne pas déranger ») et le compte ; son nom accessible les dit. En mode « un panneau par module », c'était le seul onglet qu'on ne pouvait pas atteindre. Effacer une notification envoie le clavier sur la suivante.
- **Le toast** est une entité `toast` (sortie de la Bar). C'est un bloc de la forme unique sur le côté du rail, vers l'autre bout que le coin de l'enveloppe, et après l'enveloppe quand les deux se rencontreraient (`railContributors`). Sans place, il n'est pas dessiné : le centre garde la notification. Il est mesuré une fois. Il n'a ni fondu ni transition : il paraît et part comme les autres surfaces. Le pointeur posé dessus le retient. Un clic dessus ouvre le centre. Il n'est pas une surface du clavier (région `notice`, hors de la pile d'Échap). Une seule région vivante (`#notice`, hors de l'écran) dit la notification, puis se vide.
- **Le centre ouvert exprès reste ouvert.** Un centre ouvert depuis un toast ou par Super+N est tenu (`held`), même avec la Bar au survol. Sinon il se refermait faute de pointeur.
- **Réglages › Notifications** : « Ne pas déranger », « Afficher les toasts », la durée d'un toast (2 à 10 s) et une notification d'essai. Les règles par application attendent.
- **Ce qui notifie** : armer, désarmer, fermer une fenêtre (Super+Q), les actions de session simulées (elles remplacent le bandeau), un raccourci enregistré sur un accord de votre fichier. Super+N et Super+Maj+N agissent dans le labo.
- **Trouvé en chemin** :
  - le panneau d'onglet de l'enveloppe portait la classe `panel` des Réglages (`position:absolute`) et se dessinait sur les onglets, depuis la tranche 7b. Il s'appelle maintenant `epanel`, et la QA vérifie qu'il est sous les onglets ;
  - `scrollWidth` arrondit vers le bas une largeur fractionnaire (la sortie est dessinée à l'échelle) : le toast se mesure avec un pixel de plus, sinon son texte passait à la ligne ;
  - la couche des surfaces ne prend pas le pointeur : le toast le reprend.
  - un contrôle de la QA (« changer de page est une peinture ») échouait quand la minute tournait pendant le tour des pages : l'horloge change de largeur, et sa taille est une entrée de la topologie. Le journal du store porte maintenant l'id de l'entité, et le contrôle ne compte plus la taille de l'horloge.
- **Contrôles** : `modelChecks` vérifie les notifications (la liste, un toast dont la notification existe, aucun toast sous « Ne pas déranger », le compte du module). Le fuzz du navigateur notifie, ouvre le centre et bascule « Ne pas déranger ». Les surfaces vérifient que le toast tient dans la forme et ne coupe pas son contenu.
- **Pas fait** : les règles par application, les actions dans une notification, les notifications groupées par application.

## Tranche 8i : le focus et la fermeture, une seule autorité

Décisions de l'opérateur : `Q-02` A (toutes les surfaces se ferment sur un clic extérieur) et `Q-03` A (seule une touche retient). Ferme `DL-002` (#46) et `DL-003` (#47). Le modèle suit `ops/FOCUS-AUDIT.md`, « Modèle cible ».

- **Un seul propriétaire du focus.** `focusBy` (`'ptr'` ou `'kb'`) est la seule autorité qui retient la Bar et son enveloppe. `:focus-visible` reste un style. Avant, le focus donné par le pointeur (7k) était marqué `:focus-visible` par le navigateur : la Bar se croyait tenue par le clavier, et une enveloppe ouverte au survol ne se fermait jamais (C1).
- **Le clic ouvre exprès.** Une enveloppe ouverte ou changée par un clic sur un module est tenue (`held`), comme le centre ouvert depuis un toast. Le départ du pointeur ne la ferme pas ; un clic extérieur ou Échap, si.
- **La fermeture légère** (`lightDismiss`, `a11y/a11y.js`, pure et testée). Un appui (`pointerdown`, en capture) ferme toutes les surfaces ouvertes où il n'est pas, sur toutes les sorties : c'est la fermeture légère du `popover` HTML. L'appui continue ensuite son travail : sur le bureau il ferme seulement, sur une carte ou une fenêtre il ferme et agit. Un appui sur l'ouvreur d'une surface est laissé au clic, qui la bascule ou la change : la carte d'une fiche, la carte dont sort un panneau, les modules de la Bar pour l'enveloppe, la carte AppStack du Deck. Le Deck entier n'est pas l'ouvreur du panneau qui y est attaché. Si le focus était dans une surface fermée, il revient à son `returnTo`.
- **Échap agit sur la sortie de la surface qui a le focus** (C4). Tant qu'une surface a le focus, entrer dans l'autre sortie ne déplace pas le clavier, et le focus au pointeur n'y prend rien.
- **Aucun changement de surface pendant un geste** (C6). Pendant qu'une carte est tenue ou portée, ou qu'une fenêtre est déplacée ou redimensionnée, ni la fermeture légère ni la fermeture au survol n'agissent.
- **Coexistence (C3)** : non tranchée ici. L'AppStack, les Réglages et l'enveloppe peuvent encore être ouverts ensemble au clavier ; un clic les ferme tous. La forme de l'enveloppe change en 8l (`Q-04` B).
- **QA** : une section « tranche 8i » reproduit DL-002 avec le focus au pointeur actif. Elle vérifie aussi qu'une touche retient, qu'un clic tient l'enveloppe, la fermeture au clic extérieur (enveloppe, AppStack, Réglages, fiche sur une fenêtre), qu'un clic dans une surface la garde, la bascule par l'ouvreur et Échap sur la bonne sortie. Le compte de « la fiche mesurée une fois » inclut désormais la surface qu'un clic droit ferme d'abord.

## Tranche 8m : le retuilage se voit avant l'atterrissage

Décision de l'opérateur : `Q-09` A. Ferme `DL-008` (#52).

- **Une motion de disposition, pas un vol.** Le contrat `desktop.layout → desktop.layout` (140 ms, `out`, propriétés x, y, w, h : ni fondu ni bascule) est déclaré dans le registre, à côté des vols. Il se règle comme eux et se lit dans Réglages › Mouvements.
- **Ce qui bouge.** Quand une carte lance une fenêtre (lâchée sur le bureau, « Ouvrir » ou « Nouvelle fenêtre » sur la fiche, une fenêtre tirée de la cache), la vue prend l'image des fenêtres telles qu'elles sont dessinées. Elle les fait glisser vers leur nouvelle tuile. `v.rects` reste la vérité (le vol vise la tuile finale) ; `v.drawn` est ce qui est dessiné. La nouvelle fenêtre reste cachée jusqu'à l'atterrissage, comme avant.
- **Toujours avant l'atterrissage.** La durée est le réglage `retileMs` (0 à 200 ms, 140 par défaut). Elle est plafonnée au vol d'atterrissage moins 40 ms (`retileDuration`) : le retuilage ne peut pas finir après que la carte a touché le sol. 0 est un saut à la première image. Le mode réduit est un saut.
- **Pas pendant un geste** : une fenêtre portée suit le pointeur, jamais la motion.
- **QA** : la section « tranche 8m » échantillonne chaque image dans la page. À 140 ms, les fenêtres passent entre leurs deux tuiles et sont en place vers 133 ms, et la carte atterrit vers 333 ms. À 0, elles sont en place dès la première image. Les fonctions pures sont testées (`tests/motion.test.js`).

## Tranche 8l : l'enveloppe sans onglets, les groupes du Deck

Décisions de l'opérateur : `Q-04` B (une seule enveloppe, aucune rangée d'onglets) et `Q-10` C (entre les groupes, un réglage : un espace par défaut, un sillon en option). Ferme `DL-001` (#45) et `DL-004` (#48). Corrige les textes de `DL-009` (#53), qui reste ouvert pour son contrôle automatique (8t).

- **Plus d'onglets.** L'enveloppe montre le panneau du module qui l'a ouverte : survolé, cliqué, ou choisi au clavier. Il n'y a plus de `tablist` ni de `tabpanel`. Chaque module de la Bar est un bouton de divulgation (`aria-expanded`, `aria-controls` vers le panneau), comme dans le motif « Disclosure » de l'APG. L'enveloppe, un `dialog`, porte le nom du module. Passer d'un module à l'autre change le contenu et `returnTo` : Échap rend le focus au module affiché. Ouverte au clavier, elle donne le focus à son premier élément.
- **Le réglage « Panneaux des modules » disparaît.** Sans onglets, « Une enveloppe » et « Un par module » faisaient la même chose : garder le choix aurait été un réglage vide. Le centre de notifications reste atteignable par son module et Super+N.
- **Entre les groupes du Deck** (`groupGaps`, `render/deck-layout.js`). La main, les cartes-modules et la cache sont des groupes. Aucun trait ne les sépare. Par défaut, c'est un espace nommé (18 px contre 10 entre deux cartes), que la fermeture du profil comble : la matière reste continue. En option (Réglages › Deck, « Un sillon »), la coupure s'élargit à 1,3 × congé + 2 marges. La même fermeture y laisse une vallée douce d'environ 10 px dans le haut de la matière. Le sillon sort de la forme unique ; il n'est pas dessiné.
- **Textes d'attente** (`WAITS`) : la langue, l'AppStack, le Deck et les Surfaces disaient attendre ce qui est livré. Ils disent maintenant ce qui manque encore. Le contrôle automatique d'une attente contraire à une capacité ✅ est laissé à 8t.
- **QA** : les contrôles de l'enveloppe à onglets deviennent ceux du motif de divulgation (pas d'onglets, nom du module, `aria-expanded`, premier élément au clavier, flèches dans le panneau). Une section « tranche 8l » mesure l'espace et le sillon entre la main et les cartes-modules, et vérifie qu'aucun séparateur n'est dessiné. La section 8i choisit son point « extérieur » une fois l'enveloppe ouverte : l'enveloppe sans onglets couvre une autre zone.

## Tranche 8k : une sortie par défaut, un seul labo quotidien

Décisions de l'opérateur : `Q-01` A (la v3 est le labo quotidien), `Q-05` A (une sortie par défaut, la portrait s'active dans Affichage) et `Q-12` B (servir la v3). Ferme `DL-015` (#59) et `DL-019` (#63). Fait la partie « une sortie » de `DL-005` (#49) ; son habillage de simulation reste pour 8s (`Q-06` C).

- **Une sortie au démarrage.** La graine ne pose que `main`. Le moniteur portrait est un interrupteur de Réglages › Affichage, gardé dans `decklabv3.outputs`. L'allumer, c'est brancher un écran : la sortie, sa Bar, son Deck et sa main arrivent d'un coup. La main commune est celle de `main` dans son ordre, cartes armées comprises (`addOutput`), et J10 tient. La sortie reçoit sa vue. L'éteindre ferme ce qui y est ouvert et retire d'abord sa vue (aucune image ne dessine une sortie disparue), puis la sortie et ses entités en une transaction (`output.remove`). Les fenêtres de son espace restent dans le wm, atteignables depuis l'autre sortie, comme Hyprland rend les espaces d'un écran débranché.
- **Les vues sont dynamiques.** `views` grandit et rétrécit ; le clavier et le relevé suivent.
- **La v2 est marquée archive.** Titre « decklabv2 · archive » et bandeau-lien « Archive gelée — le labo quotidien est decklabv3 ». C'est la seule retouche de la v2 gelée (D6) : son build ne change que ces lignes, et ses 93 tests passent.
- **La pile le vérifie.** `deck.lab.local` sert `decklabv3.html` depuis le 2026-12-10. Le manifeste `lab-decklab` déclare `expect: "<title>decklabv3</title>"`, et `labctl verify` lit la page et échoue si une autre build est servie (dépôt `lab-orchestration`).
- **QA paramétrée.** Elle vérifie qu'une seule sortie est là au démarrage, puis allume la portrait pour le reste du tour. La section « tranche 8k » l'éteint et la rallume depuis les Réglages : sortie, vue, entités, clavier, fenêtres gardées, choix retenu, main commune identique, contrôles vivants. Le fuzz node garde deux sorties ; un test couvre la graine et `addOutput`.

## Tranche 8j : les modules entre le Deck et la Bar

Décision de l'opérateur : `Q-07` B (deux types et une transaction de conversion). Ferme `DL-007` (#51).

- **Deux types, un module.** Dans la Bar, un module est une entité `module` (`mod.<sortie>.<module>`) ; dans le Deck, une `deckmodule` (`card.<sortie>.module.<module>`). Chaque module existe une fois par sortie, dans l'un ou l'autre. `moduleEntity(scène, sortie, module)` le trouve où qu'il soit : la cloche, l'état, la session et les clics passent par elle, jamais par un identifiant écrit en dur.
- **Deux transactions.** `module.place` le réordonne dans son contenant. `module.convert` crée l'entité de l'autre type, avec son module, son nom et son état, à l'indice demandé. Elle réécrit ce qui la désignait (`returnTo`, `anchor`, `attachedTo`, le focus) et renumérote les deux contenants. Les deux sont de classe topologie. `moduleErrors` est un contrôle vivant : une fois chacun, des ordres 0..n-1 dans la Bar et à partir de 90 dans le Deck, sous la cache.
- **Le geste, sans l'anneau.** Une pression sur un module de la Bar ou sur une carte-module le porte dès qu'elle dépasse le jeu de clic (`DRAG.slop`) : un clone suit le pointeur, le module est masqué, le clic est supprimé. Il n'y a ni maintien ni anneau ; ceux-ci restent aux cartes et aux fenêtres. La cible se lit sur la sortie du module seulement. La Bar se lit par son propre rectangle, car révélée elle déborde de la sortie : l'indice vient des centres des modules le long de son axe. Le Deck se lit par sa bande (`toSide`) : l'indice est celui des cartes-modules. Lâché dans le même contenant, le module se réordonne ; dans l'autre, il est converti ; ailleurs, il revient. Échap et `pointercancel` annulent.
- **Ce qu'il fait une fois déplacé.**
  - Réglages et Applications dans la Bar ouvrent leur panneau et leur AppStack.
  - Un module de Bar dans le Deck (l'horloge, l'état…) prend une face Tabler (`MODULE_FACES`). Son clic ouvre l'enveloppe sur son module, tenue, et y revient (`returnTo` = la carte).
  - Le survol de la Bar n'ouvre l'enveloppe que pour les modules qui en ont une.
- **Une place durable** (complément décidé par l'opérateur le 2026-12-10). Chaque déplacement enregistre la place des modules de chaque sortie dans `decklabv3.modules` (`moduleLayout` : la Bar et le Deck, chacun dans son ordre). Au démarrage, et quand la sortie portrait revient, `restoreModules` traduit cet enregistrement en transactions `module.place` / `module.convert` posées sur la graine. Un nom inconnu ou répété est ignoré ; un module non nommé reste où la graine le pose, après les autres. Un enregistrement illisible est ignoré. Réglages › Deck › « Rétablir la place d'origine » remet chaque module où la graine le pose et efface l'enregistrement. L'ordre de la main, lui, n'est toujours pas gardé.
- **QA.** La section « tranche 8j » couvre :
  - réordonner dans le Deck, sans ouvrir les Réglages ;
  - Réglages vers la Bar et retour ;
  - l'horloge vers le Deck, puis son enveloppe ;
  - Échap pendant le port ;
  - un lâcher sur le bureau ;
  - la place gardée, relue par une nouvelle page du labo ;
  - « Rétablir la place d'origine ».

  Les contrôles vivants restent verts à chaque étape. `tests/modules.test.js` couvre la graine, `place`, `convert` dans les deux sens (état et ancre suivent), les refus, et l'aller-retour `moduleLayout` → `restoreModules` avec ses noms inconnus, répétés ou absents.

## Tranche 8n : l'AppStack de la v2 et du shell

Demande de l'opérateur : ne régresser ni sur la v2 ni sur les décisions du shell. La parité est écrite d'abord (`ops/ROADMAP.md`, invariants N1–N12), puis codée. Ferme `DL-010` (#54). Décision `Q-13` : « armée » seule par défaut, « ouverte » derrière un réglage.

- **Un module pur, porté du shell.** `src/appstack/search.js` reprend la grammaire `@x ` et le score flou de `product_application_search.rs`, l'intention du champ et la proposition des modes de `stack_modes.rs` (les modes sont cachés et proposés sur `@`), les sections de `stack_content.rs` (une rangée « Fréquentes », puis A–Z sous des en-têtes de lettres groupées ; en recherche, ni en-tête ni colonne vide). Un mode inconnu ne cherche rien. Les catégories sont les quatre couleurs de la v2 (♦ Internet, ♠ Développement, ♥ Multimédia, ♣ Système).
- **Tout le catalogue, en cartes.** L'AppStack ne liste plus les seules absentes : chaque application est une carte (face ivoire, pastille à la couleur de l'app). Une app armée porte la marque « armée » ; « ouverte » s'ajoute par réglage (`asShowOpen`). Le Deck ne montre jamais ce qui tourne.
- **L'état est une peinture.** Le texte, la catégorie et la carte dont les actions s'ouvrent vivent dans `state` de l'entité (`PAINT_FIELDS`). Une frappe redessine le rail et la grille, jamais le champ (focus et curseur restent). La vue compare une signature de forme : la mesure (une transaction topologie) n'a lieu que si la grille change de forme. La QA vérifie qu'une frappe qui garde la forme n'émet aucune transaction de topologie (N12).
- **Les gestes de la v2.** Le clic lance et ferme (`asCloseOnLaunch`). Entrée lance le premier résultat. Clic droit ou Maj+F10 ouvrent les actions de la carte (nouvelle fenêtre, armer partout/ici, désarmer). Une carte tenue reste dans l'AppStack ouvert ; sortie, elle le ferme. Lâchée dans la main, elle s'arme à cet endroit (`hand.arm` puis `hand.place`) ; sur le bureau, elle se lance en vol `appstack.card → desktop.window` ; lâchée dedans, rien.
- **Le clavier.** Le champ est le foyer : Ctrl+Espace et le clic sur le module y mettent le clavier. Tab fait une boucle fermée champ → propositions → rail → grille → actions → fermer. Dans la grille, les flèches vont en deux dimensions ; à gauche du bord, le rail ; au-dessus, le champ. Dans le rail, une flèche sélectionne. Une lettre tapée ailleurs va dans le champ. Échap retire d'abord le jeton `@`, puis ferme les actions, puis ferme l'AppStack et rend le clavier au module. Le texte et la catégorie reviennent à la réouverture (par sortie). `fieldHold` : un champ rempli garde le clavier contre le curseur.
- **Réglages.** Système › Applications : fermer après un lancement, marquer les ouvertes, montrer ou cacher chaque application (N11). Shell › Comportement : « Un champ rempli garde le clavier ».
- **L'écart trouvé, tranché (`Q-14`).** En v2, glisser une carte de la main *dans* l'AppStack la désarmait ; en v3, l'appui hors d'une surface le fermait (`Q-02` A) avant que le geste commence. Décision de l'opérateur : un réglage, activé par défaut. Un appui sur une carte de la main laisse l'AppStack de sa sortie ouvert (seul filtre posé sur `lightDismiss`), et l'AppStack ouvert est une cible du port (`targetAt`) qui désarme.

## Tranche 8p : les notifications du shell

Ferme `DL-012` (#56). La référence est le shell, pas la v2 : la v2 dit elle-même « Attend : les règles par application » (`v2:src/i18n.js:150`) ; `DL-012` portait « v2 OBSERVÉ » à tort, c'est corrigé. La parité est écrite d'abord (`ROADMAP.md`, P1–P9), et rien de ce que 8h a fixé ne change.

- **Le moteur, pur.** `notify.js` reprend `gnos-notifications` : `ruleOf` et `admit` (Afficher, Silencieuse, Coupée ; une app sans règle, ou une notice du labo, est affichée), `toastable` (le `toast_through` du shell, plus le « Afficher les toasts » du labo), `pairActions` (clé vide ou répétée ignorée), `invokeAction` (ferme sauf résidente, N06), `groupNotices` et `dismissGroup` (N15). `tests/notify-rules.test.js` reprend les cas du test du shell.
- **À l'arrivée.** `notify()` demande d'abord la règle : une application coupée ne garde rien, une silencieuse ne fait pas de toast. Changer « Ne pas déranger », une règle ou « Les alertes critiques passent » retire les toasts qui ne peuvent plus se montrer, et seulement eux ; le contrôle vivant vérifie qu'aucun toast ne survit à sa règle.
- **Le centre groupé.** Un groupe par application, dans l'ordre de leur plus récente ; replié, trois en aperçu sans actions ; déplié, toutes avec leurs actions ; une corbeille ferme le groupe. Déplier est un état de l'enveloppe : redessinée d'abord, puis mesurée (sinon le contenu est coupé, ce que le contrôle vivant a montré à l'essai).
- **Les actions.** Sur le toast et dans le centre. Dans le labo, « Ouvrir » amène l'application (sa fenêtre, ou une nouvelle) ; les autres clés n'ont pas d'effet simulé. La page Notifications le dit : le shell reçoit `org.freedesktop.Notifications`, le labo simule.
- **Réglages › Notifications.** « Les alertes critiques passent » (actif seulement sous « Ne pas déranger »), un essai d'alerte critique, et une règle par application en groupe radio.

## Tranche 8o : les macros, les jokers et les commandes de la v2

Ferme `DL-011` (#55). La référence est la v2 ; la décision est `Q-16` (comme la v2, joker compris). La parité est dans `ROADMAP.md` (O1–O10).

- **La table.** Une macro est une action (`kind: 'macro'`, nom, icône, étapes). `registryErrors` refuse une étape inconnue et une macro dans une macro ; sa ligne Hyprland reste un seul `exec, gnosix-ctl action macro.<id>` sans repli. Une commande garde son repli `||`, ramené à une seule ligne (`oneLine`) : un retour à la ligne ne peut pas casser le bloc.
- **Jouer.** `runAction` est la porte unique : un lanceur ouvre son app, une commande ouvre l'app d'un programme connu ou se montre (« $ … »), une macro joue ses étapes à 160 ms d'écart (aucun avec le mouvement réduit), et une étape que le labo ne simule pas est dite. Les raccourcis des lanceurs, commandes et macros agissent donc dans le labo ; les trois lanceurs codés en dur ont disparu.
- **Le joker.** Une carte de la main dont la clé est `joker:<macro>` : J10 vaut pour lui sans règle de plus (une seule main commune, l'ordre, la portée). Un clic le joue ; sa fiche dit « Jouer le joker », « Modifier la macro… », « Désarmer » ; déposé sur le bureau, sa première fenêtre s'ouvre là et l'étape d'espace est sautée. Il n'a pas de mode rejoindre/lancer.
- **Contrôles.** Les macros (nom, étapes, jouer, joker, supprimer, nouvelle), les commandes (nom, ligne, exécuter, supprimer, nouvelle), la commande de repli des lanceurs, et la recherche dans la table. Chaque modification fait une révision et réécrit le bloc quand ses lignes changent ; renommer une macro renomme ses jokers (une peinture).
- **Un défaut trouvé en chemin.** L'enveloppe était mesurée à `max-content`, puis posée plus étroite : une ligne de commande longue perdait sa dernière ligne dans le centre des notifications. La hauteur est maintenant mesurée une seconde fois, à la largeur qui sera la sienne.
- **Non porté.** Les reçus de la v2 (absents de la v3 depuis 8g) et la rubrique « ★ Jokers » de l'AppStack (la v3 suit le catalogue du shell ; un joker s'arme dans Contrôles) — portée depuis en 8u.

## Tranche 8t : l'outillage

Ferme `DL-009` (#53), `DL-016` (#60), `DL-017` (#61) et `DL-018` (#62). La décision est `Q-18` (la baseline est l'arbre ARIA). Le contrat est dans `ROADMAP.md` (T1–T6).

- **Une commande.** `tools/ci.sh` enchaîne build, tests node, QA sur les trois graines et `check_ops.py`, joue toutes les étapes même après un échec (le résumé dit tout ce qui casse) et sort en 0 seulement si tout passe. Les chemins du navigateur et de Playwright, et le dossier des sorties, sont des variables ; les versions sont affichées. Pas de conteneur : c'est une limite écrite.
- **Un total stable.** `view.checks()` sautait la ligne « contour régulier côté Bar » quand la Bar n'avait pas de profil : le total dépendait de la graine. Les lignes sont désormais fixes. Le même passage a montré deux contrôles « paint » qui échouaient quand la minute tournait : les chiffres de Space Grotesk n'ont pas tous la même largeur, la taille de l'horloge changeait, et une taille mesurée est une topologie. L'horloge a des chiffres à chasse fixe ; sa largeur, et donc la forme de la Bar, ne bougent plus à la minute. Et une sortie allumée mesurait son horloge au tic suivant, jusqu'à une seconde plus tard, en pleine interaction : elle la mesure désormais avec la sortie, comme au chargement.
- **Les attentes vraies.** Deux entrées `WAITS` (Langue, Comportement) n'étaient jamais affichées ; elles le sont, et un test node lie chaque entrée à sa page. Le repli « Contrôles sans table », jamais atteint dans le labo, cachait en test une page sans contrôle reconnu (« Attend : undefined ») ; il est retiré et le test reconnaît les contrôles de la table.
- **La baseline ARIA.** Un labo neuf, dans son propre contexte : l'arbre de rôles et de noms de cinq surfaces, comparé ligne à ligne à `qa/aria/*.yml`. La baseline a été relue avant d'entrer dans le dépôt. Elle a montré que le nom d'un préréglage collait son nom et son indice (« Gnosix les défauts ») : le nom est maintenant « Gnosix », l'indice sa description (la baseline suit). Les pages du labo gardent « labo » dans leur nom (« Fenêtres labo ») : le badge porte une information réelle.

## Tranche 9b : les reçus du bloc

Lève la limite écrite en 8g et 8o. La référence est la v2 ; aucune décision nouvelle. La parité est dans `ROADMAP.md` (R1–R6).

- **Un reçu est une relecture.** `receiptOf` (pur, testé) lit le bloc écrit : sa révision, le nombre de raccourcis, ceux qu'Hyprland n'exécuterait pas comme la table le dit. Il ne recopie pas ce que la table croit avoir écrit.
- **Une raison par chemin.** `syncCtl` reçoit la raison du geste qui l'appelle ; une écriture directe (importer, réécrire, rétablir la table) laisse la sienne. Un changement de la table qui ne change aucune ligne (une macro vide) laisse un reçu à la révision du fichier, qui n'a pas bougé.
- **Comme la v2, pas gardés.** Ils vivent avec la page ; le premier est « démarrage ».
- **Un nom corrigé.** L'arriéré disait « reçus des macros » : les reçus de la v2 sont ceux du bloc.

## Tranche 9a : le Super du labo et ses tracés

Lève la limite écrite en 8s. La référence est la v2 ; les décisions sont `Q-24` (le Super) et `Q-25` (les tracés). La parité est dans `ROADMAP.md` (A1–A7, G1–G7).

- **Une seule autorité sur Super.** Alt était écrit en dur à six endroits (les raccourcis, l'appui sur une fenêtre, le bord, les onglets). `superHeld` (pur, testé) décide maintenant pour tous, d'après le réglage et le verrou ; `chordOfEvent` retire du raccourci les touches que le mode change en Super.
- **Le verrou est un bouton de l'en-tête, hors des sorties.** Il dit le mode et tient Super pour un raccourci ou un appui, comme dans la v2 ; il ne fait pas partie du shell.
- **Les tracés lisent, ils ne calculent pas.** Les guides prennent le cadre, l'aire et les cartes que la vue a posés ; la chaleur lit le profil unique, avec le seuil de la vérification de marge ; le graphe demande à `a11yKey` où mène chaque flèche, sans rien déplacer. Ce que l'on voit est ce que les vérifications mesurent.
- **Une couche sans cible.** Une couche SVG par sortie, au-dessus de tout, `pointer-events: none`, cachée de l'arbre ; écrite seulement quand son contenu change.
- **Un défaut trouvé à la revue des captures.** L'étiquette de la chaleur, dans le coin du cadre comme dans la v2, couvrait le titre d'une fenêtre ; elle est posée au-dessus du début du contour.
- **Non porté.** `shellInGraph` et `shellRing` de la v2.

## Tranche 8z : le second écran

Lève le dernier ◐ de « Deux sorties » dans `parite-v2.md`. La référence est la v2 ; les décisions sont `Q-05` A (une sortie par défaut), `Q-17` (un préréglage garde les sorties) et `Q-23` (le redimensionnement sur place). La parité est dans `ROADMAP.md` (Z1–Z8).

- **Un réglage, une vérité.** L'interrupteur devient les deux segments de la v2, « Second écran » et son côté. La forme et le côté sont des préférences gardées ; la clé `decklabv3.outputs` n'est plus écrite, seulement relue une fois (« main,side » vaut le portrait à droite). `decklab.setOutput` passe par la même préférence.
- **La géométrie est pure.** `secondRect` (topologie) donne le rectangle de chaque forme et de chaque côté : 48 px, centres à niveau, comme la v2 ; le portrait à droite est le rectangle de la graine.
- **Sur place (`Q-23`).** Une forme changée est un `output.set` : une transaction topologie. La vue relit la taille de sa sortie à chaque révision, la scène se remet à l'échelle, et la Bar, le Deck, la main, les modules et l'espace restent. La v2 retirait la sortie et la refaisait ; la v3 ne casse pas ce qui n'a pas à l'être.
- **Une ligne fausse trouvée en chemin.** `CAP-27` disait encore que la v3 démarrait avec deux sorties ; c'est faux depuis 8k.
- **Non porté.** Le côté de la Bar ne suit pas celui de l'écran (comme dans la v2).

## Tranche 8y : « Master » entier

Lève la limite écrite en 8s. La référence est la v2 ; les décisions sont `Q-17` (les préréglages) et `Q-22` (`follow_mouse` commande le curseur). La parité est dans `ROADMAP.md` (Y1–Y8).

- **Une option du wm, pas un réglage de plus.** `follow_mouse`, `dim_inactive` et `dim_strength` entrent dans la table des options (Réglages › Fenêtres, `hyprland.conf`, relecture d'une retouche) : la même ligne pilote le labo, la page et le bloc.
- **Une seule autorité sur le curseur (`Q-22`).** Hors de 1, le curseur ne donne le clavier à rien, comme dans la v2 ; « Le curseur donne le clavier » reste en place, grisé, et dit pourquoi. Sous 3, un clic sur une fenêtre ne lui donne pas le clavier.
- **Le voile sans fondu.** Une couleur posée sur les fenêtres inactives, à la force réglée, changée d'un coup ; la v2 fondait en 0,2 s. Il ne touche ni la Bar, ni le Deck, ni les surfaces.
- **Un défaut trouvé en chemin.** Une option du wm gardée n'était vérifiée que par son type : `followMouse: 7` aurait été repris. Une valeur gardée doit maintenant être l'un des choix de son contrôle (`optionOk`).
- **Non porté.** `active_opacity`, `inactive_opacity` et `dim_special` de la v2.

## Tranche 8x : la dictée, la carte du micro et sa bulle

Porte la carte Dictée de la v2 et du shell, et la bulle du shell que la v2 attendait. Les décisions sont `Q-07` (les modules, 8j) et `Q-21` (le mouvement de la bulle). La parité est dans `ROADMAP.md` (X1–X10).

- **Ce que publie l'éditeur, pas un réglage.** La carte montre les états du shell (indisponible, au repos, à l'écoute, en transcription) ; le labo n'a pas Handy, il simule un éditeur (Réglages › Labo), et sans lui un clic est refusé avec un avis, comme le reçu du shell. L'état n'est pas dans la scène : basculer n'est ni une topologie ni une peinture de la scène, la vue le lit à chaque image.
- **La place du shell, portée telle quelle.** `place` (compagnon, carte, coin ; Deck en bas, en haut ou de côté) et ses tests viennent de `dictation_bubble.rs` ; la machine à écrire et les tours des parties aussi.
- **Une divergence assumée (`Q-21`).** Le shell fait entrer les parties et respirer le point par l'opacité ; la v3 ne fond rien. Sur la carte, la bulle est un bloc du profil du Deck, comme une fiche : la matière l'extrude, les contrôles vivants (contour régulier, confinement) la mesurent. Ailleurs, elle est une surface à elle, qui grandit par une découpe depuis le bord d'où elle pend. Le point respire par l'échelle.
- **Des règles ajoutées par la v3.** Sur la carte, quand un autre bloc tient déjà le Deck (une fiche, un panneau, l'AppStack), la bulle prend le coin, comme sans sa carte : deux extrusions côte à côte se seraient recouvertes. Le module, porté dans la Bar, bascule la même dictée.
- **Non porté.** Retirer la carte du Deck (le shell le permet pour la seule Dictée) et le module Dictée posé sur le bureau.

## Tranche 8w : un champ rempli, les surfaces à la saisie

Ferme les deux ◐ de `parite-v2.md` côté focus et fiches. La référence est la v2 ; les décisions sont `Q-02` (la fermeture au clic extérieur) et `Q-14` (l'AppStack reste ouvert sur un appui de la main). La parité est dans `ROADMAP.md` (W1–W5).

- **Un champ rempli, où qu'il soit.** La retenue du clavier valait pour la seule recherche de l'AppStack ; elle vaut pour tout champ de texte rempli, comme dans la v2 : la recherche des raccourcis, le nom d'une macro, une commande. Les curseurs, cases et boutons radio n'en sont pas. Un champ vide ne retient rien ; un clic ou Échap libère.
- **Un réglage, pas une seconde règle.** « Fermer les surfaces quand une carte est saisie » est activé par défaut : c'est `Q-02` tel quel, et les contrôles de 8i, 8n et `Q-14` passent sans changer. Désactivé, un appui sur une carte du Deck laisse les surfaces de sa sortie ouvertes, sauf les fiches (une fiche appartient à une carte), et une tuile portée hors de l'AppStack le laisse ouvert. Une seule fonction, `dismissFor`, en décide.
- **Un défaut trouvé en chemin (8v).** La carte tenue en main était un clone sans la forme ni la face du Deck : une tuile ou une face sombre redevenait, à la saisie, une carte ivoire. Le clone, et celui qui sort d'une fenêtre, portent maintenant la forme, la face et l'arrondi courants.
- **Une traduction manquante.** Le titre « Le curseur » de Réglages › Comportement n'avait pas d'entrée anglaise ; la QA lit désormais les titres de cette page en anglais.

## Tranche 8v : la forme des cartes et l'éventail

Porte la page Deck de la v2 ; lève les préréglages laissés en limite en 8s. La décision est `Q-20` (une rangée droite par défaut, comme la v2 et le shell ; l'éventail en réglage). La parité est dans `ROADMAP.md` (V1–V10).

- **Une divergence levée.** La v3 inclinait toujours toutes les cartes du Deck, modules et cache compris ; ni la v2 (rangée par défaut) ni le shell (la vague soulève sans incliner) ne le font. La rangée est droite ; « Éventail » n'incline et n'élève que la main, symétrique sur elle seule.
- **Des options, pas des constantes.** `deckOptions(prefs)` donne à la géométrie pure la forme, la taille, le grossissement et l'éventail ; `cardDims` reprend celles de la v2 (tuile c×c, carte c×1,4c, tarot c×1,75c). La rangée se recalcule à chaque image, comme pour la vague : changer de forme est un mouvement, pas une renégociation ; seuls les noms sont remesurés. Les vols prennent les dimensions et la face courantes.
- **Les faces.** La carte de la v3 garde sa pastille et gagne les coins de la v2 (initiale, couleur ; ♦♥ dans un rouge mesuré pour l'ivoire et pour le sombre) ; un nom affiché prend le pied et le coin du bas s'efface. Le tarot porte un seul coin et son nom au pied, sous un filet, réduit pour tenir, jamais coupé. La tuile est un carré sombre, l'icône à la couleur de l'app (contrastes mesurés contre le fond). La face sombre vaut pour toutes les cartes du Deck, la cache comprise.
- **Un défaut trouvé en chemin.** Les rangées d'une page de Réglages rétrécissaient quand la page dépassait sa place : les textes se chevauchaient, et la page ne défilait jamais. La page Deck, plus longue, l'a montré. Une rangée ne rétrécit plus ; la page défile.
- **Non porté.** La marge et le lissage propres à « Tuiles » dans la v2 (la marge de la forme est fixe dans la v3), les formes des modules et le dos des cartes.

## Tranche 8u : la rubrique « ★ Jokers » de l'AppStack

Lève la limite écrite en 8o. La référence est la v2 ; la décision est `Q-19` (la demande de l'opérateur). La parité est dans `ROADMAP.md` (K1–K8).

- **Une rubrique de plus, pas un catalogue de plus.** `stackContent` reçoit les macros de la table (`jokers`) à côté du catalogue du shell, et les range dans une seule rubrique, la dernière du rail, toujours offerte (vide, elle est marquée et la grille dit où une macro se crée). « Tout » reste le catalogue des apps : la règle de 8n (une catégorie sans app n'est pas offerte) vaut toujours pour les quatre familles.
- **La même tuile.** Un joker de l'AppStack est la tuile d'une app avec la clé de la main (`joker:<macro>`) : la marque « armée », le clavier (zones, flèches, Échap), le glisser et les actions passent par le même code. Ce qui diffère est dit à un seul endroit : la face (l'icône de la macro, le rose des jokers), le nom (celui de la macro, échappé : c'est l'opérateur qui l'écrit), les actions (« Jouer le joker », armer ou désarmer, « Modifier la macro… ») et l'activation, qui joue la macro au lieu de lancer une app.
- **La recherche.** Le nom, avec le score du shell ; dans un autre mode `@`, un joker ne correspond à rien, il n'a pas d'autre champ. Le rail compte les jokers trouvés comme les autres rubriques.
- **Le dépôt.** Porté dans la main, il s'arme à l'endroit du dépôt ; sur le bureau, la macro se joue là, sans son étape d'espace (O8) ; un joker de la main déposé sur l'AppStack se désarme, et l'avis donne désormais le nom de la macro (il donnait sa clé).
- **Un défaut trouvé en chemin.** Le nom visible d'un joker de la main était sa clé quand la carte était assez large pour le montrer : la vue lisait le nom d'une app. Il lit maintenant celui de la macro, comme son nom accessible.

## Tranche 8s : l'habillage du labo

Ferme `DL-005` (#49), avec 8k pour la sortie unique. La référence est l'inspecteur de la v2 ; les décisions sont `Q-06` C (une barre latérale fine et une page Labo) et `Q-17` (les préréglages). La parité est dans `ROADMAP.md` (H1–H9).

- **La barre latérale.** Une colonne à droite de la scène, hors des sorties : la scène se met à l'échelle de ce qui reste. Les vérifications sont les lignes de `decklab.checks()`, les mêmes que lit la QA ; elles sont une peinture, deux fois par seconde et seulement ouvertes. Les préréglages sont l'état par défaut plus leurs valeurs, appliqués en une passe ; celui en vigueur est marqué. Aucun réglage n'y vit : ils restent dans leurs pages.
- **Réglages › Labo.** Sous À propos : les cinq catégories restent celles du shell, et la page prend la voix Instrument des pages du labo. Elle porte le seul réglage du labo seul (le mouvement réduit), l'aide, Réinitialiser, Copier et le JSON.
- **La mémoire.** Les réglages et le côté de la Bar de chaque sortie sont gardés (`decklabv3.prefs`), comme dans la v2 ; une valeur inconnue ou d'un autre type est jetée. La langue, les sorties, le wm, la table et la disposition gardaient déjà leur clé.
- **Deux défauts trouvés en chemin.** `checkInvariants` disposait chaque espace dans l'aire qu'on lui donnait, et réécrivait au passage le sens des partages : un espace portrait vérifié dans l'aire principale changeait de sens. C'était invisible tant qu'on vérifiait rarement ; la barre latérale vérifie deux fois par seconde. La vérification remet désormais l'arbre tel quel (test `tests/wm.test.js`). Et `tr()` traduit par sous-chaînes : le JSON de la page Labo perdait `resizeOnBorder` (« Bord » → « Border »). Il est posé après la traduction.
- **Non porté.** Les préréglages Tuiles, Éventail et Tarot et les faces sombres de « Bar en haut » (portés depuis en 8v), `follow_mouse 2` et les inactives grisées de « Master », le modificateur du labo et les guides de la v2.

## Tranche 8q : les formes de cache et les modes de carte

Ferme `DL-013` (#57) et `DL-014` (#58). La référence est la v2 (le shell n'a pas de cache). La parité est dans `ROADMAP.md` (C1–C4, S1–S8) ; la forme de la cache est la décision `Q-15` de l'opérateur.

- **Le mode de carte (J1).** Porté tel quel : rejoindre par défaut, lancer, Maj+clic lance ; l'ordre de `joinOrLaunch` (la fenêtre ici, la plus récente ailleurs, une de la cache tirée ici, une nouvelle ; la suivante si l'app a déjà le focus). Le mode appartient à l'app, comme dans la v2 : toutes ses cartes le portent (une peinture), une carte armée à nouveau le reprend (`hand.arm`). La fiche d'une carte armée le montre en deux éléments `menuitemradio` qui la gardent ouverte ; une carte en mode lancer porte une petite marque « + ». La main ne sait rien de ce qui tourne : le wm n'est lu qu'au clic.
- **La cache en piles.** `stashPiles` (pur) reprend `stashItems` de la v2 pour `pile` et `perApp`. Chaque pile est une entité `stash` du Deck (`stash.main` pour le paquet, `stash.main.<app>` et `stash.main.more` sinon). Un changement de l'ensemble des piles est une seule transaction topologique, `stash.piles`, qui garde les piles après les cartes-modules et emporte la fiche d'une pile partie ; un compte ou une face reste une peinture. Le pli vole vers la pile de son app, le tirage part de sa pile.
- **Ce qui ne change pas.** Le paquet reste le défaut et garde l'id `stash.main` : 7a, 7f, 7h et le fuzz passent sans retouche. Trois contrôles anciens sont ajustés parce que le comportement a changé à dessein : la fiche a des éléments radio, sa version anglaise a deux éléments de plus, et le clic gauche « ouvre son app » est éprouvé sur une app sans fenêtre (en mode rejoindre, une fenêtre existante est rejointe).
- **Un contrôle vivant de plus.** « cache : ses piles suivent sa forme » compare les cartes de la cache aux piles calculées (ordre, comptes, faces).

## Tranche 8r : les contrôles sont une forme de la matière

Décision Q-08 A + C local : « Matière et congé » pour les Réglages ; « Instrument » pour Fenêtres, Mouvements et Contrôles ; palette Anthracite + Orange Signal. Les rayons retenus sont 6/6/20 px pour carte, contrôle et surface.

- **Une seule source visuelle.** `tokens.js` fournit les couleurs (y compris les états sémantiques et les couleurs d'icône), les rayons, les polices et les arêtes de matière. L'UI ne garde plus de couleur ou de rayon CSS fixe hors de ce fichier. La palette gnosix.ds est traduite dans le contraste sombre du labo : Space Grotesk pour le texte, IBM Plex Mono dans les trois pages Instrument.
- **Les contrôles en creux et en relief.** Le segmenté est une découpe marquée par une gorge ; l'interrupteur porte une encoche rectangulaire ; le bouton primaire forme une bosse éclairée ; les puces ont un rayon de grain. Le focus épaissit la lumière intérieure, sans contour ajouté. Le survol relève le bord, la pression creuse, la sélection garde sa marque, et le désactivé baisse son intensité. Les tailles mesurées restent au moins 32 px pour les contrôles principaux.
- **La mesure.** 25 paires de contraste passent ; les 23 pages gardent la taille négociée et les contrôles principaux gardent leur cible 32 px ; aucune transition CSS n'est introduite. Space Grotesk et IBM Plex Mono se résolvent dans Chromium. 149 tests Node, QA 920/920 (2026), 919/919 (7), 920/920 (99), `check_ops` vert.
- **Revue visuelle acceptée (2026-12-10).** L'opérateur a validé les captures QA du paysage et de la sortie portrait : `85-controls.png` montre les raccourcis en voix Instrument ; `84-rule-calc.png` montre la surface Fenêtres, ses interruptions et ses faders. `DL-006` passe à done dans les registres locaux.

## Tranche 9c : aucun liseré de bord

Porte la règle de la forge `gnu6/gnosix.ds` #1 (`Q-26`), qui amende D4. La parité et la règle sont dans `ROADMAP.md` (E1–E7).

- **Un sens, un signe.** Le liseré servait cinq sens ; chacun a le sien, pris au vocabulaire du système (matière et congé, sillon et arête, la puce d'AMD-001). Le CSS dit lequel en commentaire, avec le numéro du contexte de l'issue.
- **Le pont est de la géométrie, pas une image.** `joinRow` lit les positions de mise en page (pas les rectangles de l'écran, que l'échelle des sorties fausse) et pose quatre variables sur le panneau ; le `::before` du panneau dessine le pont et ses congés. Le panneau n'est pas coupé ; la navigation, qui peut défiler, l'aurait été : c'est pourquoi le pont n'est pas un débord de la rangée.
- **Une feuille change ce qu'elle porte.** La page devenue `surface-2`, ses boîtes `surface-2` se seraient fondues : elles sont creusées (`--well`), comme le reste des contrôles (Q-08).
- **Le garde est double.** Un test node lit le CSS et le JS ; la QA balaie les styles calculés, pseudo-éléments compris. Un liseré écrit par le JS, ou hérité d'une règle oubliée, ne passe ni l'un ni l'autre.
- **Un contexte mal nommé.** L'issue prenait `.bar .module[aria-pressed]` pour le module ouvert : c'est la Dictée en cours. Le col reste une tranche à part (`Q-27`).

## Tranche 9d : le col de l'enveloppe

Le dernier point de `gnosix.ds` #1 (`Q-29`, `Q-30`). La parité est dans `ROADMAP.md` (D1–D6).

- **Une phrase corrigée.** La tranche 7 avait écrit « l'enveloppe part du coin du cadre, comme dans la v2 ». La v2 ne le fait que pour un module près du coin ; ailleurs elle la centre sur son module, comme le shell. La v3 a perdu ce comportement, et 9d le rend.
- **Une fonction pure, la règle de la v2.** `envelopeSpan` dit où l'enveloppe se tient : centrée, bornée par l'arc du coin et un congé, soudée à l'un des deux coins (`flush` -1 ou 1). La matière ne change pas : un bloc au milieu du côté, que la régularisation raccorde par ses congés, c'est le col.
- **L'ancre est lue, pas supposée.** `moduleAnchor` lit le centre du module dans les pixels de la sortie (la sortie est mise à l'échelle de la scène). La révélation déplace la Bar en travers, jamais le long : l'ancre ne bouge pas avec elle.
- **Le toast cède la place.** Il essaie sa place au bout, puis après l'enveloppe, puis avant ; sinon il n'est pas dessiné et le centre garde la notification.

## Tranche 9e : la campagne de portage

L'ordre de l'opérateur : « intégrer proprement l'ensemble du design v2 » (`Q-31` à `Q-37`). La parité, réglage par réglage, est dans `parite-v2.md`.

- **Un choix devient un réglage, et ne retire rien.** Chaque forme de la v2 entre par un `CHOICES` ou un `RANGES` de `presets.js`, validé par `cleanPrefs`, gardé d'une session à l'autre. Les garde-fous de la v3 (cibles de 32 px, forme régulière, aucune transaction mal classée) tiennent sous chaque valeur : la QA le vérifie après chaque lot.
- **Les tailles par élément.** Le Deck ne suppose plus une seule taille : `o.sizes[i]` donne la longueur, la profondeur et l'arrondi de chaque élément. Les jetons ronds, les piles en éventail et les cartes partagent ainsi un seul calcul de profil.
- **Deux sortes d'entités nouvelles, pas des exceptions.** Le menu des modules (`modmenu`) et les icônes de la zone de notification (`trayitem`) sont des sortes à elles : l'ordre contigu des modules (`moduleErrors`) reste vrai, et l'accessibilité les nomme sans cas particulier.
- **Ivoire est un thème, pas un filtre.** `IVORY` ne surcharge que des jetons ; les paires de contraste sont testées dans les deux thèmes, et les tuiles de la v2 restent sombres par leurs propres jetons.
- **Une divergence écrite.** La défausse de la v2 n'est pas portée : I7, voulu par l'opérateur, l'a remplacée (`Q-37`).
- **Mesuré :** node 232/232 ; QA 1741/1741 sur la graine 7. Les trois graines, `cargo xtask ci`, la poussée et la MR viennent à l'intégration de la campagne.
