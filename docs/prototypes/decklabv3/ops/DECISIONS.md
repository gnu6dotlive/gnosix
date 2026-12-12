# Journal des décisions et questions ouvertes

**Date :** 2026-12-10. **Règle :** l'opérateur décide ; ce document consigne. Une décision prise ne se
rouvre pas sans fait nouveau. Chaque question a 2 à 4 options, leurs conséquences et une
recommandation marquée. Elles sont ordonnées pour être tranchées **une par une**.

## Décisions prises (renvois, pas de réouverture)

| # | Décision | Source |
|---|---|---|
| D1 | Réécrire le labo en un moteur de scène pur et un rendu projeté (option B) | `revue/00-synthese.md`, `revue/04-architecture.md`, ADR-DL3-01 |
| D2 | Le moteur d'abord (scène, transactions, profil), le rendu ensuite | `revue/04-architecture.md` |
| D3 | Une surface trop grande passe en colonnes, puis défile ; jamais coupée | `revue/00-synthese.md`, D3 |
| D4 | Une grammaire de jetons unique : sélection = fond + liseré, rayons, texte, `kbd`, cibles 24/32 px. **Amendée le 2026-12-11 (`Q-26`) : le liseré est interdit**, chaque sens de la sélection a son signe. | `revue/00-synthese.md`, D4 ; forge `gnu6/gnosix.ds` #1 |
| D5 | Aucune transition CSS : tout mouvement passe par `motion`, qui connaît le mode réduit | `revue/00-synthese.md`, D5 |
| D6 | La v2 est **gelée** comme référence, avec le correctif des défauts 1 et 2 (onglet figé, groupe écrasé) | `revue/00-synthese.md`, D6 |
| 2026-12-09 | Clic gauche d'une carte = son action principale ; clic droit = fiche ; Maj+F10 au clavier | `parite-v2.md`, « Décisions prises » |
| 2026-12-09 | Le curseur d'abord, réglable : portée, épinglage, reprise à 8 px | `parite-v2.md`, « Décisions prises » |
| 2026-12-09 | Les cartes-modules du Deck (AppStack, Réglages) ouvrent leur surface au clic ; Ctrl+Espace reste un raccourci | `parite-v2.md`, « Décisions prises » |
| 2026-12-10 | Le texte français est la clé de traduction ; `tr()` au rendu ; le choix de langue est retenu | `revue/04-architecture.md`, tranche 8b |
| 2026-12-10 | Aucune attribution : pas de nom d'agent, de modèle ou de harnais dans le travail écrit | `shell:AGENTS.md:1` |
| 2026-12-10 | Le registre des problèmes reste **local** ; sa publication est une décision d'opérateur (levée par Q-12 B) | contrat d'industrialisation, § 3.3 |
| 2026-12-10 | Le labo ne touche pas la session vivante ; le navigateur sans tête est le seul autorisé | contrat d'industrialisation, § 3.5 |
| 2026-12-10 | Q-01 : A — la v3 devient le labo quotidien. | questionnaire de l'opérateur |
| 2026-12-10 | Q-02 : A — toutes les surfaces se ferment sur un clic extérieur (`pointerdown`). | questionnaire de l'opérateur |
| 2026-12-10 | Q-03 : A — `focusBy` fait autorité : seule une touche retient ; le pointeur ne retient pas. | questionnaire de l'opérateur |
| 2026-12-10 | Q-04 : B — une seule enveloppe, sans aucune rangée d'onglets ; son contenu suit le module survolé ou cliqué. Le centre de notifications reste atteignable par son module et Super+N. | questionnaire de l'opérateur |
| 2026-12-10 | Q-05 : A — une sortie `main` par défaut ; `side` s'active dans Affichage. | questionnaire de l'opérateur |
| 2026-12-10 | Q-06 : C (les deux) — une barre latérale fine pour les préréglages et les vérifications, et la page « Labo » des Réglages pour les réglages. | questionnaire de l'opérateur |
| 2026-12-10 | Q-07 : B — deux types (module de Bar, module de Deck) et une transaction de conversion entre eux ; pas d'anneau pour les modules, l'anneau reste aux cartes et aux fenêtres. | questionnaire de l'opérateur |
| 2026-12-10 | Q-08 : A + C local — « Matière et congé » comme langue principale ; « Instrument » en variante locale pour `Fenêtres`, `Mouvements`, `Contrôles` ; B comme garde-fou de lisibilité. | questionnaire de l'opérateur |
| 2026-12-10 | Q-09 : A — une motion de disposition déclarée de 120–160 ms, finie avant l'atterrissage de la carte ; la durée est un réglage. | questionnaire de l'opérateur |
| 2026-12-10 | Q-10 : C (réglage) — le choix devient un réglage : un espace nommé par défaut, un sillon de matière en option. | questionnaire de l'opérateur |
| 2026-12-10 | Q-11 : A — AppStack, puis notifications, puis cache et modes de carte, puis macros. | questionnaire de l'opérateur |
| 2026-12-10 | Q-13 : l'AppStack ne montre que « armée » par défaut ; un réglage ajoute « ouverte » (la marque du shell, DECK-02 A04). Le Deck ne montre jamais ce qui tourne. | question de l'opérateur, tranche 8n |
| 2026-12-10 | Q-14 : un appui sur une carte de la main garde l'AppStack ouvert, pour y glisser la carte et la désarmer (geste v2). C'est un réglage (« Un appui sur la main le garde ouvert »), activé par défaut ; ailleurs, Q-02 reste entière. | écart v2/Q-02 trouvé en 8n |
| 2026-12-10 | Q-15 : la cache a deux formes, un réglage « Forme de la cache » : « Un paquet » (défaut) ou « Une pile par app » (une carte par app, plafonnée par « Piles au plus », le reste dans « + »), chaque pile avec sa fiche. Un changement de piles est une topologie. Pas de poche qui s'étale ; `sleeve`, `spines` et `row` de la v2 ne sont pas portés. | question de l'opérateur, tranche 8q |
| 2026-12-10 | Q-16 : les macros entrent dans la table comme dans la v2 (action composée, jouée pas à pas, éditée dans Contrôles), joker compris : une carte de la main qui joue sa macro, déposée sur le bureau à l'endroit de sa première fenêtre. Les commandes deviennent éditables et jouables (simulées) ; les raccourcis des lanceurs, commandes et macros agissent dans le labo. | question de l'opérateur, tranche 8o |
| 2026-12-10 | Q-17 : les préréglages de la barre latérale (8s) sont ceux de la v2 qui ont encore un sens, « Gnosix » (défauts), « Master » et « Bar en haut » (la question disait à tort que la v3 n'avait pas le côté de la Bar ; elle l'a, par sortie : il est porté, sans les faces sombres), plus des instantanés des réglages de la v3 (« Bar toujours là », « Cache par app », « Panneaux au clic ») ; Tuiles, Éventail et Tarot sont des limites écrites tant que leurs réglages n'existent pas. Un préréglage garde la langue et les listes de l'utilisateur. | question de l'opérateur, tranche 8s |
| 2026-12-10 | Q-18 : la baseline de la QA (8t, DL-018) est l'arbre ARIA (rôles et noms) des surfaces clés — sortie, fiche, AppStack, Réglages, barre latérale —, comparé exactement à des fichiers versionnés ; les pixels ne sont pas comparés (limite écrite). | question de l'opérateur, tranche 8t |
| 2026-12-10 | Q-19 : la rubrique « ★ Jokers » de l'AppStack est portée comme dans la v2 (demande de l'opérateur, « Joker ») : la dernière du rail, toujours là, les macros de la table cherchées par leur nom, absente de « Tout » ; jouer, armer, désarmer, modifier la macro, porter vers la main ou le bureau. Elle lève la limite écrite en 8o. | demande de l'opérateur, tranche 8u |
| 2026-12-10 | Q-20 : la main du Deck est une rangée droite par défaut, comme la v2 et le shell ; l'éventail est un réglage de Réglages › Deck (« Composition »), qui n'incline que la main. La v3 inclinait toujours toutes les cartes : divergence levée. | question de l'opérateur, tranche 8v |
| 2026-12-11 | Q-21 : la bulle de dictée grandit depuis l'endroit où elle se tient, sans fondu : sur la carte, elle sort de la carte du micro (une matière avec le Deck) ; ses parties (en-tête, minuteur, texte) se découvrent par une découpe, dans l'ordre du shell ; le point de l'écoute respire par l'échelle. Le shell fait entrer les parties et respirer le point par l'opacité (`dictation_bubble.rs:245`, `:260`) : la divergence est écrite et proposée au shell. | question de l'opérateur, tranche 8x |
| 2026-12-11 | Q-22 : `follow_mouse` (Hyprland, 0 à 3) est une option du wm, comme dans la v2, et elle commande : sous 1, « Le curseur donne le clavier » décide comme avant ; sous 0, 2 et 3, le curseur ne donne le clavier à rien (2 : il survole, un clic le donne ; 3 : un clic sur une fenêtre ne le donne pas), et la rangée de Comportement est grisée avec la raison. | question de l'opérateur, tranche 8y |
| 2026-12-11 | Q-23 : le second écran de la v2 dans Réglages › Affichage : « Second écran » (aucun, portrait, paysage, QHD ; aucun par défaut, `Q-05` A) et son côté (droite, gauche), des réglages gardés qu'un préréglage ne touche pas. Une forme changée sur un écran allumé le redimensionne sur place (un `output.set`) : sa Bar, son Deck, sa main et ses fenêtres restent. La v2 refaisait la sortie : divergence voulue. | question de l'opérateur, tranche 8z |
| 2026-12-11 | Q-24 : le Super du labo est celui de la v2 : un réglage de Réglages › Labo (Alt par défaut, Ctrl+Alt, bouton seulement) et un bouton « Super » dans l'en-tête, un verrou qui tient Super pour un raccourci ou un appui dans chaque mode. Une seule fonction décide de Super pour toutes les touches et tous les appuis ; Contrôles et sa note d'enregistrement nomment le Super en vigueur. Un préréglage le garde. | question de l'opérateur, tranche 9a |
| 2026-12-11 | Q-25 : les trois tracés de la v2 sont portés (guides de géométrie, chaleur de la marge, graphe du focus) : trois interrupteurs de Réglages › Labo, éteints par défaut, gardés, qu'un préréglage ne touche pas ; une couche par sortie au-dessus de tout, sans cible, couleurs des jetons ; ils dessinent la topologie de la v3 (le profil unique, sa marge, le modèle clavier), les nombres que lisent les vérifications. | question de l'opérateur, tranche 9a |
| 2026-12-11 | Q-26 : aucun liseré de bord (forge `gnu6/gnosix.ds` #1, décidée par l'opérateur) : un aplat de couleur sur un seul bord d'un élément est interdit, et chaque usage reçoit le signe de ce qu'il dit. Où l'on est : la rangée s'ouvre sur sa page. Ce qui est ouvert : le module, col de son enveloppe. Lequel parmi ses pairs : une arête sortie du sillon. Ce qui est en vigueur : la puce seule, témoin d'état. L'urgence : la rangée de puces en couleur d'alerte (AMD-001). Les soulignés restent permis, bornés : horizontaux, sous le texte, pas plus larges que lui. Amende D4. | issue de l'opérateur, tranche 9c |
| 2026-12-11 | Q-27 : la 9c retire le liseré du module Dictée en cours (son anneau `.rec` reste son signe) ; le col, où l'enveloppe pousse depuis son module ouvert, est une tranche à part, parce qu'il change la matière et le placement de l'enveloppe. | question de l'opérateur, tranche 9c |
| 2026-12-11 | Q-28 : une rangée courante qui ne touche pas la page (la première colonne de la navigation) garde la matière de la page, sans pont ; le pont et ses deux congés seulement quand elle la touche. | question de l'opérateur, tranche 9c |
| 2026-12-11 | Q-29 : l'enveloppe se tient à son module, par la règle de la v2 (le shell la centre aussi) : centrée sur lui, bornée au côté, soudée au coin quand son bord passerait à moins de l'arc + 40 px d'un bout ; « Panneaux collés au coin » et « Distance de collage » dans Réglages › Bar. Ailleurs elle rejoint la Bar par deux congés : le module est le col (`gnosix.ds` #1, 2). La v3 la collait toujours au coin : régression levée. | question de l'opérateur, tranche 9d |
| 2026-12-11 | Q-30 : d'un module à l'autre, l'enveloppe se déplace par une coupe, comme elle change déjà de taille ; un glissement déclaré (`Q-09`) viendrait plus tard. | question de l'opérateur, tranche 9d |
| 2026-12-11 | Q-31 : campagne de portage. La v3 est une meilleure v2, une base solide : tout le design de la v2 y est intégré, chaque choix de la v2 en réglage, les acquis de la v3 en garde-fous (jamais en retrait). Aucune intégration (xtask, push, MR) avant la fin de la campagne ; tests node et QA locaux à chaque étape. | ordre de l'opérateur, campagne de portage |
| 2026-12-11 | Q-32 : le glissement de l'enveloppe (lève `Q-30`) : le cadre glisse, place et taille, et le contenu passe sur une bande comme le shell (FOCUS-01B) : l'ancien sort par le bord opposé au nouveau module, le nouveau entre de son côté, au même tempo, sans fondu. Un réglage dédié, « Glissement de l'enveloppe » (140 ms, 0 à 300 ; 0 = la coupe), instantané en mouvement réduit. | question de l'opérateur, campagne de portage |
| 2026-12-11 | Q-33 : les quatre formes de modules de la v2 (jetons, cartes, bouton + menu, selon la place), jetons par défaut comme la v2, avec leurs options réglables. Lève l'écart de CAP-09. | question de l'opérateur, campagne de portage |
| 2026-12-11 | Q-34 : la teinte « Ivoire » est un thème clair complet : un jeu de jetons clairs, chaque paire de contraste testée ; elle bascule tout le labo, sans fondu. | question de l'opérateur, campagne de portage |
| 2026-12-11 | Q-35 : « Cadre de focus sur le shell », « Les flèches atteignent la Bar et le Deck » et « Animation du cube » (couvercle, rotation, aucune) sont portés avec les défauts de la v2. Garde-fous : sans anneau, la sélection garde sa matière (jamais aucun signe) ; le cube à couvercle est dessiné, exception écrite à la règle des icônes Tabler. | question de l'opérateur, campagne de portage |
| 2026-12-11 | Q-36 (conséquence de Q-31, lève Q-15 en partie) : la cache reprend les trois autres formes de la v2, « Une pochette », « Des tranches » et « Une rangée », avec « S'ouvre au survol » (défaut oui). Garde-fou v3 : une pile reste une seule cible, avec sa fiche ; une pile éventaillée montre ses fenêtres (cartes cachées des aides techniques) et ne descend jamais sous la cible minimale. | campagne de portage |
| 2026-12-11 | Q-37 (divergence écrite) : la défausse de la v2 (l'anneau qui s'ouvre quand on saisit un objet) n'est pas portée. L'opérateur l'a lui-même remplacée par I7 (`revue/05`) : les jetons se déplacent sans l'anneau, désarmer passe par la fiche. Les autres choix de la v2 sont des réglages (Q-31). | campagne de portage |
| 2026-12-11 | Q-38 : la campagne a mal porté l'extrusion. Seule la bulle de dictée sort de sa carte ; l'enveloppe, les fiches, les panneaux, l'AppStack, le nom au survol, le toast et l'OSD apparaissent d'un coup, et « Un par module » n'est qu'un réglage vide. Décision de l'opérateur : un moteur d'extrusion à ressorts physiques (col depuis le module, profondeur sur ressort, contenu découvert par la matière, interruptible, rétraction dans le module, migration) **et** un rendu GPU de la matière (champ de distance, shaders) préparant le matériau temps réel. La Bar et ses modules sont à repenser au-delà de la v2. Intégration (xtask, poussée, MR) suspendue ; une recherche de projets Rust/GPUI à vendorer précède la planification. | campagne de portage |
| 2026-12-11 | Q-39 : après la recherche (rapport du 2026-12-11 : le ressort analytique est déjà dans le GPUI vendoré, `vendor/gpui-pre-0.3.5/src/spring.rs` ; GPUI n'a ni union de contours, ni masque non rectangulaire, ni shader personnalisé ; flou et entrée Wayland en rectangles entiers), le labo et le primitif de matière dans GPUI (architecture A) avancent **en parallèle**. Le ressort du labo est le portage exact de celui de GPUI : mêmes paramètres (raideur, amortissement, masse), mêmes réglages. | matière |
| 2026-12-11 | Q-40 : la Bar et ses modules dépassent la v2, quatre pistes, chacune un réglage : les modules sont des bosses de la matière (le panneau naît de la bosse) ; la manipulation directe (volume et luminosité en glissant sur le module, l'OSD est le module qui grandit) ; les modules qui bourgeonnent (l'état se déplie en ses parties, l'enveloppe se divise et se réunit) ; les gouttes (apps de la zone de notification, notifications qui tombent dans le centre). Et, à la demande de l'opérateur, **les styles d'extrusion et les styles de contour sont réglables**. | matière |
| 2026-12-11 | Q-41 : périmètre du premier primitif GPUI : Linux, **avec matériau interne**. On vendore `gpui-pre-wgpu` 0.3.5 (Apache-2.0, wgpu 29.0.4, shaders WGSL ; lu dans le registre, OBSERVÉ) à côté de `gpui-pre` ; un `MatterPrimitive` dans la scène et le shader (profil SDF, union lissée, anticrénelage, contenu découpé par la même forme), plus une passe qui donne au shader une texture de ce que le shell dessine lui-même (réfraction, verre sur nos surfaces). Le flou du bureau reste celui du compositeur ; flou et entrée Wayland dérivés du même profil en rectangles, au même commit. Pas de Metal. | matière |
| 2026-12-12 | Q-42 (M3, divergence écrite) : la loi de matière d'in.gnu6 (MATTER-01) n'accepte que des boîtes plates ; decklab a des contributeurs courbes (cartes gonflées et tournées de l'éventail, blocs arrondis), un profil gardé au-dessus du brut (la marge) et des blocs collés aux coins. Décision de l'opérateur : un rendu agnostique. `profile.js` reste l'oracle ; le rendu WebGL lit des profils par côté au format d'in.gnu6 (`{u0, u1, step, points}`) et évalue le champ même du polygone (`topology/field.js`) ; la convergence (MATTER-02, dans in.gnu6) ne changera que le producteur des profils. | matière |
| 2026-12-12 | Q-43 (M4, choix de dessin, l'opérateur : « all inline ») : les quatre pistes de `Q-40`, chacune un réglage de Réglages › Bar › « Au-delà de la v2 », **éteintes par défaut** (la Bar de la v2 reste le défaut, ses contrôles inchangés). Bosses : seuls le module survolé et le module ouvert gonflent (des bosses sur tous les modules, à 6 px l'un de l'autre, seraient comblées par la régularisation) ; le panneau part de la profondeur de la bosse. Manipulation directe : sur le module d'état, un glissé le long de la Bar règle le volume (Maj : la luminosité), un glissé en travers porte toujours le module ; l'OSD devient le module qui grandit (la molette aussi), un `role=status`. Bourgeons : les quatre parties de l'état (Wi-Fi, Bluetooth, son, alimentation), assez écartées pour rester rondes ; masquées au lecteur, le module reste le seul contrôle ; le panneau les réunit et se divise en elles en se fermant. Gouttes : les apps de la zone de notification pendent en gouttes ; un toast qui part se rassemble en goutte et tombe dans le module des notifications, qui gonfle en la prenant. Le moteur est le même (`barmatter.js`, extrusion d'in.gnu6, ressort de la matière). | matière |
| 2026-12-12 | Q-44 (M5, divergence écrite) : la feuille de route demande « la parité de paramètres avec le shader GPUI » ; ce shader n'existe pas encore (OBSERVÉ le 2026-12-12 : la branche `campaign/matter-gpui-20261211` n'a que G1, le moteur vendoré sans changement). La parité est donc écrite d'abord dans le labo : `render/material-law.js` est la loi de référence (fond vu au travers et flouté, saturation de CSS, teinte, lumière sur le rebord tourné vers elle, grain PCG fixé au pixel, verre qui courbe le fond sur le rebord) et `MATERIAL_PARAMS` le contrat (réglage, uniforme, plage, unité) que G2 et G6 reprendront ; le shader WebGL en est une seconde écriture, tenue pixel par pixel par la QA (3/255). Le canvas compose le fond et la matière ; la couche CSS du fond flouté ne sert plus qu'au repli SVG. Lumière, grain et verre sont éteints par défaut : le rendu par défaut reste celui de la v3 (écart mesuré ≤ 1/255 sur capture). Limite : le verre du labo ne courbe que le fond d'écran, pas les fenêtres (le shell le fera en G6, avec la scène en texture). Coût (mesuré dans Chrome sans écran, WebGL logiciel, deux sorties 1600 × 900, une image redessinée à chaque trame) : la normale coûte quatre champs de plus et un branchement sur un uniforme ne l'évite pas en logiciel ; le shader est donc compilé en deux programmes depuis une source (`NORMAL 0` sans normale, lumière et verre éteints, le défaut ; `NORMAL 1` avec), 93 → 35 ms par trame au défaut (M4 : 26 ms ; le reste est le fond que le canevas peint désormais). Lumière ou verre allumés : 93 ms en logiciel, à reprendre si le labo doit tourner sans GPU ; la parité pixel est vérifiée sur les deux programmes. | matière |
| 2026-12-12 | Q-45 (MATTER-02, la convergence de `Q-42`, l'opérateur : « all inline ») : le producteur des profils de decklab est la loi d'in.gnu6, vendorée (`src/vendor/in-gnu6/matter.js`, `tools/vendor-in-gnu6.mjs`, verrou au commit `bc7b91d`, branche locale `feat/matter-02-20261212`, pas encore sur `main`). Chaque contributeur est une pièce MATTER-02 : une carte (déjà gonflée de la marge : une carte gonflée de m est la carte `{a + m, b + m, r + m}`), une boîte arrondie (bloc, extrusion, bosse), une boîte carrée sur tout le côté (la bande de la Bar) ; le côté est échantillonné et régularisé là-bas avec `margin 0`, `bezel 0`, `keepRaw`. `profile.js` garde l'oracle : ses échantillonneurs et opérateurs refont le côté à partir de `material.js` et un test exige le même côté à un pas près le long de u et à 2 px près en travers (les grilles diffèrent : cellules égales là-bas, pas de 1,5 ici) ; le côté régulier n'est jamais sous ses échantillons. Le budget de coût (8 ms par côté) a révélé qu'in.gnu6 évaluait chaque pièce à chaque sonde : corrigé dans in.gnu6 (`bc7b91d`, une portée par pièce et par côté, conformité v1 et v2 identique octet pour octet), 0,76 ms par côté. | matière |
| 2026-12-10 | Q-12 : B — servir la v3 sur `deck.lab.local` et publier les `DL` en issues tout de suite. | questionnaire de l'opérateur |

---

## Questions tranchées le 2026-12-10

Les douze questions ont reçu une réponse de l'opérateur, une par une. Chaque réponse est inscrite
sous le titre de sa question ; le reste de la section garde le raisonnement d'origine.

### Q-01 — Quel labo l'opérateur utilise-t-il au quotidien, et comment le rendre évident ?

**Décidé le 2026-12-10 :** **A** — la v3 devient le labo quotidien.

**Contexte.** Deux labos coexistent : la v2 (gelée, servie par `deck.lab.local`) et la v3 (active,
non servie). Les captures de l'opérateur venaient de la v2 ; les deux pages se ressemblent et seul le
titre les distingue (`DL-015`, `DL-019`).

| Option | Conséquences |
|---|---|
| **A. La v3 devient le labo quotidien (recommandée)** | Repointer `deck.lab.local` vers `decklabv3.html` ; renommer la v2 « archive » (titre, bandeau, lien) ; la parité continue sur la v3. Risque : la v3 a encore des trous (focus, modules, composants) ; il faut les assumer. |
| B. La v2 reste le quotidien | Aucun changement de déploiement ; la v3 reste une branche d'étude. Risque : le travail de la v3 ne se confronte pas à l'usage, et la confusion continue. |
| C. Un sélecteur de labo | Une page d'accueil propose v2 / v3. Risque : une surface de plus à maintenir, et le choix n'est toujours pas évident. |

**Recommandation : A**, après la tranche 8i (le focus) et avec un bandeau « archive » sur la v2.
**Conséquence si A :** `DL-019` se ferme, `DL-015` se ferme, et `STATUS.md` change de labo servi.

### Q-02 — Quelles surfaces se ferment sur un clic extérieur ?

**Décidé le 2026-12-10 :** **A** — toutes les surfaces se ferment sur un clic extérieur (`pointerdown`).

**Contexte.** La v3 ne ferme rien au clic extérieur ; la v2 a une politique par surface, avec
`persist` par défaut pour AppStack/Contrôles/Réglages ; le shell ferme le panneau du Deck sur un clic
extérieur (`shell:docs/status/STATUS.md:26`). Voir `FOCUS-AUDIT.md`.

| Option | Conséquences |
|---|---|
| **A. Toutes les surfaces, sur `pointerdown` (recommandée)** | Fiche, enveloppe, AppStack, panneau, centre : un clic hors surface ferme le sommet ; le clic fait son travail (ou est consommé sur un élément du shell). Cohérent avec le shell ; demande une politique par surface pour les cas tenus. |
| B. Seulement les surfaces transitoires | Fiche, enveloppe au survol, toast se ferment ; AppStack et panneau restent. Plus proche de la v2 ; l'écran peut rester couvert. |
| C. Par surface, réglable | Une page « Surfaces » expose la politique. Le plus souple, le plus long ; à faire seulement si le besoin est réel. |

**Recommandation : A.** **Conséquence :** `DL-003` se ferme ; la tranche 8i doit décider du sort de
la coexistence (voir `Q-07` et C3 du `FOCUS-AUDIT.md`).

### Q-03 — Une enveloppe ouverte au survol doit-elle se fermer malgré le focus au pointeur ?

**Décidé le 2026-12-10 :** **A** — `focusBy` fait autorité : seule une touche retient ; le pointeur ne retient pas.

**Contexte.** `DL-002` : le focus au pointeur (7k) marque le module `:focus-visible`, donc la Bar se
croit retenue et l'enveloppe ne se ferme jamais.

| Option | Conséquences |
|---|---|
| **A. Oui : `focusBy` fait autorité (recommandée)** | Un focus donné par le pointeur ne retient pas la Bar ; seule une touche retient. L'enveloppe se ferme après `barHideMs`. |
| B. Non : toute surface ouverte reste | Le survol ouvre et ne ferme plus ; il faut un clic ou Échap. Plus prévisible, mais l'écran se couvre au moindre survol. |
| C. Un délai plus long pour le survol | Ferme, mais lentement ; ne règle pas la cause. |

**Recommandation : A.** **Conséquence :** `DL-002` se ferme ; la QA 7k doit être rejouée.

### Q-04 — Que devient l'enveloppe de la Bar sans ses onglets ?

**Décidé le 2026-12-10 :** **B** — une seule enveloppe, sans aucune rangée d'onglets ; son contenu suit le module survolé ou cliqué. Le centre de notifications reste atteignable par son module et Super+N.

**Contexte.** I1 : l'opérateur veut retirer les onglets. Le réglage « Un par module » existe déjà
(`v3:src/render/settings.js:75`) ; le centre de notifications est le cinquième onglet.

| Option | Conséquences |
|---|---|
| **A. « Un par module » par défaut ; l'enveloppe reste un choix (recommandée)** | Chaque module ouvre son panneau ; l'enveloppe à onglets reste disponible. Le centre de notifications doit rester atteignable (module + Super+N). |
| B. Enveloppe sans onglets | Un seul contenu, changé par le module cliqué ; pas de tablist. Plus proche de la demande, mais le centre et les autres panneaux doivent avoir un chemin. |
| C. Supprimer l'enveloppe | Un panneau par module seulement. Le plus simple ; on perd la continuité de la v2 et peut-être le centre. |

**Recommandation : A** (le moindre risque, et la demande est satisfaite par défaut), avec B comme
cible si l'opérateur veut vraiment supprimer la rangée. **Conséquence :** `DL-001`.

### Q-05 — Une seule sortie par défaut ?

**Décidé le 2026-12-10 :** **A** — une sortie `main` par défaut ; `side` s'active dans Affichage.

**Contexte.** Les deux labos démarrent avec une sortie portrait ; la QA et la page Affichage
supposent deux sorties. L'opérateur demande « par défaut, un seul moniteur ; le second désactivé ».
Voir `DL-005`.

| Option | Conséquences |
|---|---|
| **A. Une sortie `main` par défaut ; `side` s'active dans Affichage (recommandée)** | Le labo ressemble à une machine réelle ; la QA doit paramétrer le nombre de sorties, et la page Affichage gagne « aucune ». |
| B. Deux sorties, mais la portrait désactivée visuellement | La graine reste, l'affichage masque ; plus de code pour un résultat ambigu. |
| C. Garder deux sorties | Aucun changement ; contredit la demande. |

**Recommandation : A.** **Conséquence :** la graine, la QA « deux sorties » et la page Affichage
changent ; c'est la tranche 8k.

### Q-06 — Quel habillage de simulation pour la v3 ?

**Décidé le 2026-12-10 :** **C (les deux)** — une barre latérale fine pour les préréglages et les vérifications, **et** la page « Labo » des Réglages pour les réglages.

**Contexte.** La v2 a un inspecteur latéral (six préréglages, réglages vivants) ; la v3 n'a que
l'en-tête et le relevé. L'opérateur demande de « revoir l'interface autour de la simulation ».

| Option | Conséquences |
|---|---|
| **A. Une page « Labo » dans les Réglages (recommandée)** | Les préréglages deviennent des instantanés nommés, appliqués par une transaction ; pas de seconde grammaire. |
| B. Un inspecteur latéral | Plus proche de la v2 ; il faut le sortir de la capture du pointeur et le mesurer ; risque de contredire « un choix devient un réglage ». |
| C. Rien | L'en-tête et le relevé suffisent ; on perd les préréglages. |

**Recommandation : A.** **Conséquence :** `DL-005` (partie habillage) ; tranche 8s.

### Q-07 — Quel modèle pour les modules entre Deck et Bar ?

**Décidé le 2026-12-10 :** **B** — deux types (module de Bar, module de Deck) et une transaction de conversion entre eux ; pas d'anneau pour les modules, l'anneau reste aux cartes et aux fenêtres.

**Contexte.** I7 : les jetons doivent se déplacer et se réordonner **sans** l'anneau, et passer du
Deck à la Bar. Aujourd'hui, la v2 les déplace avec l'anneau et ne les dépose pas sur la Bar ; la v3
ne les déplace pas du tout (`DL-007`).

| Option | Conséquences |
|---|---|
| **A. Un type `module` à contenant `within: deck\|bar` (recommandée)** | Un seul type, une transaction de déplacement, pas d'anneau ; il faut revoir `KINDS`, `tx`, `view` et la QA. Le plus propre pour le portage. |
| B. Deux types (`module`, `deckmodule`) + une transaction de conversion | Moins de changements de type ; deux formes à maintenir et un risque de duplication. |
| C. Réordonner seulement dans le Deck | Le plus petit ; ne répond pas au « Deck vers Bar ». |
| D. Laisser tel quel | Aucune réponse à I7. |

**Recommandation : A**, en gardant l'anneau pour les cartes et les fenêtres. **Conséquence :** tranche
8j, la plus grosse du lot.

### Q-08 — Quelle direction visuelle pour les composants ?

**Décidé le 2026-12-10 :** **A + C local** — « Matière et congé » comme langue principale ; « Instrument » en variante locale pour `Fenêtres`, `Mouvements`, `Contrôles` ; B comme garde-fou de lisibilité.

**Complément ratifié le 2026-12-10 pour 8r :** base Anthracite (`#111418`), accent Orange Signal (`#FF6A00`), rayons carte/contrôle/surface de 6/6/20 px. Space Grotesk reste la voix générale ; IBM Plex Mono porte les valeurs et libellés des pages Instrument.

**Contexte.** `REDESIGN-BRIEF.md` propose trois directions. La v3 est encore proche de Material 3
(interrupteur à pastille, segmenté pilule, bouton plein) et de caelestia (state layer, formes rondes).

| Option | Conséquences |
|---|---|
| **A. « Matière et congé » (recommandée)** | Les contrôles sont des modifications de la matière (encoche, creux, bosse, gorge). Distingue le labo ; demande de modéliser la lumière et les creux. |
| B. « Chrome discret » | Traits fins, rayons courts, ivoire ; très lisible, moins Gnosix ; risque de traits multiples. |
| C. « Instrument » | Mono, crans, faders ; excellent pour les pages labo, trop lourd pour les 24 pages. |

**Recommandation : A**, avec C en variante locale pour `Fenêtres`, `Mouvements`, `Contrôles`, et B
comme garde-fou. **Conséquence :** tranche 8r ; les jetons et les mesures changent.

### Q-09 — Le retuilage doit-il être instantané ou animé ?

**Décidé le 2026-12-10 :** **A** — une motion de disposition déclarée de 120–160 ms, finie avant l'atterrissage de la carte ; la durée est un réglage.

**Contexte.** La v3 retile les fenêtres existantes à la première image (~30 ms) et la carte atterrit
à 320 ms ; la v2 attend la fin du vol (`DL-008`).

| Option | Conséquences |
|---|---|
| **A. Une motion de disposition de 120–160 ms, déclarée (recommandée)** | Le retuilage se voit, proprement, avant l'atterrissage ; il faut une motion de disposition, distincte d'un vol d'objet. |
| B. Instantané (état v3) | Le plus simple ; le saut est visible mais propre. |
| C. À l'atterrissage (état v2) | Contredit la demande. |

**Recommandation : A.** **Conséquence :** tranche 8m ; la QA mesure les deux instants.

### Q-10 — Que remplace le trait séparateur de la v2 ?

**Décidé le 2026-12-10 :** **C (réglage)** — le choix devient un réglage : un espace nommé par défaut, un sillon de matière en option.

**Contexte.** I4 : la v2 dessine deux `.sep` dans le Deck ; la v3 n'en a aucun (`DL-004`).

| Option | Conséquences |
|---|---|
| **A. Rien : un espace nommé (recommandée)** | Une respiration entre la main, la cache et les modules ; pas de trait. Cohérent avec la v3 et avec `SUR-002`. |
| B. Un trait de matière | Un sillon dans la matière, pas une ligne indépendante ; plus de travail de forme. |
| C. Garder le trait de la v2 | Uniquement si la v2 reste le labo quotidien. |

**Recommandation : A.** **Conséquence :** `DL-004` ; tranche 8l.

### Q-11 — Dans quel ordre fermer les trous de parité restants ?

**Décidé le 2026-12-10 :** **A** — AppStack, puis notifications, puis cache et modes de carte, puis macros.

**Contexte.** AppStack (`DL-010`), Contrôles (`DL-011`), notifications (`DL-012`), cache et modes de
carte (`DL-013`, `DL-014`). Tous sont du confort, aucun n'est un blocage.

| Option | Conséquences |
|---|---|
| **A. AppStack, puis notifications, puis cache/modes, puis macros (recommandée)** | L'AppStack est le plus utilisé ; les notifications sont revendiquées par le shell ; les macros sont les plus risquées. |
| B. Notifications d'abord | Utile si le labo sert à juger le centre ; moins visible au quotidien. |
| C. Tout au fil de l'eau | Risque de dispersion. |

**Recommandation : A.** **Conséquence :** l'ordre des tranches 8n, 8p, 8q, 8o peut changer sans
rouvrir les décisions.

### Q-12 — Publie-t-on le registre, et sert-on la v3 ?

**Décidé le 2026-12-10 :** **B** — servir la v3 sur `deck.lab.local` et publier les `DL` en issues tout de suite.

**Contexte.** Le registre est local ; `deck.lab.local` sert la v2. Les deux sont des décisions
d'opérateur, pas des défauts.

| Option | Conséquences |
|---|---|
| **A. Rester local jusqu'à Q-01, puis publier les `DL` et servir la v3 (recommandée)** | Le registre reste un outil de travail ; une fois le labo quotidien choisi, les `DL` peuvent devenir des issues et la pile servir la v3. |
| B. Publier tout de suite | Crée des issues avant que les décisions soient prises ; risque de bruit public. |
| C. Ne jamais publier | Le registre reste privé ; la traçabilité publique se fait ailleurs. |

**Recommandation : A.** **Conséquence :** `DL-019` et `DL-015` ; aucune écriture publique n'a lieu
avant la réponse.
