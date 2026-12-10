# decklabv2 — compréhension, pistes, architectures et questions

Origine : les retours de l'opérateur du 2026-12-09 sur decklabv1. Rien n'est décidé ici : chaque **Q** attend une réponse,
et chaque piste marquée *(reco)* est seulement ma recommandation.

---

## 0. Ce que j'ai compris (à valider)

1. **Matière.** L'étirement de la bosse doit garder une composition saine : une marge minimale constante entre chaque
   carte et le contour, magnifiée, tournée ou non. Sur ta capture, le contour rase les coins des cartes (V, F, C).
2. **Gestionnaire de contrôles.** C'est une surface de paramètres-parapluie qui administre les raccourcis, les macros,
   les actions shell, le lancement d'applications et l'AppStack. Sous ce parapluie vit un **gestionnaire de cartes** :
   les appcards, leurs paquets, leur ordre et leur forme.
3. **AppStack.** Ses applications sont des appcards, le même objet que dans le Deck, plus des tuiles.
4. **Focus à la Hyprland, sans verrou.**
   - Le clavier et la souris pilotent le même focus, fenêtres et objets du shell confondus.
   - Le retour visuel du focus est un cadre configurable, comme `col.active_border` de Hyprland.
   - Aucune surface ne verrouille le focus : l'AppStack ouvert n'empêche pas d'agir sur les fenêtres. Cela vaut pour
     tous les objets.
5. **Contenu de decklabv2 :**
   - la Bar et tous ses modules, fonctionnels ;
   - une simulation fonctionnelle du gestionnaire de fenêtres Hyprland.
6. **Les cartes se manipulent comme un jeu de cartes, entre le Deck et le bureau :**
   - clic gauche maintenu pour saisir la carte, qui suit le curseur ;
   - glisser-déposer intelligent ;
   - un dépôt qui tient compte de l'espace et du tuilage Hyprland ;
   - une animation pour le maintien, la saisie, et le dépôt suivi de l'exécution.
7. **Exigence.** Aucune paresse technique. Rien n'est supposé : chaque ambiguïté revient vers toi sous forme de
   propositions.

---

## 1. La matière : une marge garantie

**Cause, dans v1 :**
- le sommet de la bosse est interpolé linéairement entre les centres des cartes ;
- les coins convexes aux extrémités mordent dans la première et la dernière carte ;
- la rotation d'éventail n'ajoute qu'une approximation.

Résultat : là où une carte grandit à côté d'une petite, le contour coupe près de son coin. La scène GPUI a la même
logique (`deck/wave.rs`, `shell_field_paint.rs::deck_members`), d'où le contour irrégulier près de la carte la plus
à gauche, encore ouvert.

**Pistes :**

- **P1 — le contour est l'enveloppe gonflée des cartes** *(reco)*.
  - Chaque carte, avec sa taille, sa rotation et son élévation, est un rectangle arrondi.
  - On prend sa distance signée et on la gonfle de `m` (la marge, un seul jeton).
  - On réunit les cartes par union lisse (`smin`, rayon `k` égal à l'épaule), puis on raccorde au cadre par un congé.
  - Le profil est échantillonné tous les 1 à 2 px, comme aujourd'hui.
  - *Garantie* : distance carte↔contour ≥ m partout, par construction.
  - *Contre* : un coût en O(cartes × échantillons), négligeable ici (≈ 15 × 600).
  - Ça se porte en Rust tel quel : `deck_members` échantillonne déjà un profil.
- **P2 — garder la bosse en cloche, mais le sommet à chaque `u` est le max des étendues réelles des cartes** (et non
  l'interpolation des centres).
  - *Pour* : un petit changement.
  - *Contre* : pas de garantie avec la rotation ; des « marches » entre cartes de tailles très différentes.
- **P3 — une poche par carte (métaballes)** : chaque carte creuse sa propre bulle de matière, les bulles fusionnent.
  - *Pour* : très organique, « vivant ».
  - *Contre* : une silhouette plus bruitée, qui s'écarte de l'identité actuelle (une bosse unique).

**Idées en plus :**
- Une vue « marge » dans le labo : une carte de chaleur rouge là où la distance est inférieure à m. C'est un test
  visuel immédiat, et un test unitaire de la fonction (distance minimale ≥ m pour 1 000 poses aléatoires).
- Séparer deux jetons qui sont confondus aujourd'hui : `PAD` (rangée ↔ bord du cadre) et `m` (carte ↔ contour).

**Q1.** Quelle marge minimale carte ↔ contour : la même que `PAD` (10), plus serrée (6), ou un réglage ? Et quelle
piste : P1, P2 ou P3 ?

---

## 2. Gestionnaire de contrôles : une architecture englobante

Proposition de modèle, à éprouver dans le labo avant tout port :

- **Action** : un verbe nommé, avec une icône, ce qu'il demande, et un résultat ou une erreur. Ses sortes :
  - lancer une appli ;
  - une commande shell ;
  - un dispatch Hyprland ;
  - une action interne de Gnosix (ouvrir l'AppStack, changer le bord du Deck…) ;
  - une **macro**, c'est-à-dire une suite d'actions avec des délais et des conditions.
- **Déclencheur** : ce qui invoque une action :
  - un accord clavier ;
  - un geste souris ;
  - le bord de l'écran ;
  - le clic, ou le dépôt, d'une carte ;
  - un module de la Bar ;
  - une entrée de la palette.
- **Présentation** : où l'action apparaît. Ce sont le Deck, l'AppStack, la Bar, les menus contextuels et une palette
  de commandes.
- **Appcard** : la présentation d'une application. C'est un paquet d'actions : lancer, activer, nouvelle fenêtre,
  envoyer vers un espace, fermer.
- **Gestionnaire de cartes** : la curation. Il décide quelles cartes existent, dans quels paquets, dans quel ordre,
  par familles (les couleurs ♠♥♦♣ = catégories), et sous quelle forme.

**Trois architectures, avec leurs contre-arguments :**

- **A. Registre unique dans Gnosix, présenté partout** (le shell interprète tout).
  - *Pour* : une seule vérité ; clavier et souris partagent tout.
  - *Contre* : les raccourcis globaux dépendent du shell ; s'il tombe, plus rien.
- **B. Tout en binds Hyprland** : Gnosix écrit `hyprland.lua`.
  - *Pour* : la fiabilité du compositeur.
  - *Contre* : les actions internes de Gnosix n'y sont pas exprimables, ce qui fait deux vérités.
- **C. Hybride** *(reco)*.
  - Le registre de Gnosix possède tout.
  - Il compile les accords globaux en un bloc généré et balisé de `hyprland.lua` (qui appelle Gnosix par D-Bus pour
    les actions internes).
  - Il garde en interne les déclencheurs propres au shell.
  - *Contre* : une dérive possible entre les deux. *Parade* : un bloc régénéré à chaque écriture, et un contrôle de
    cohérence.

**La métaphore du jeu, poussée jusqu'au bout (idées à trier) :**
- l'**AppStack = la pioche**, toutes les cartes ;
- le **Deck = la main** ;
- le **bureau = la table**, une carte jouée = une fenêtre ouverte ;
- les **fenêtres multiples = une pile** ;
- **fermer = défausser** ;
- les **modules = des dos de carte** ;
- les **macros = des jokers** : une carte « mise en page » qui, déposée, ouvre trois applis déjà tuilées ;
- une **main par espace de travail**, en option ;
- l'**ouverture = une donne** : la carte vole et s'ouvre en fenêtre.

**Q2.** Architecture A, B ou C ? Le gestionnaire de contrôles est-il une page des Réglages, sa propre surface (un
panneau du Deck), ou les deux ? Les jokers (macros en cartes) entrent-ils dans v2 ?

---

## 3. L'AppStack en appcards

- Les cartes de l'AppStack sont le même composant que celles du Deck : face, indices, couleur, dos pour les
  modules. La pioche est disposée en grille, avec le rail des catégories à gauche.
- On glisse une carte de la pioche vers le Deck pour l'épingler, et du Deck vers la pioche pour la retirer.
- On peut glisser de la pioche vers la table pour lancer l'appli à cet endroit (§6).

**Q3.** Les cartes de la pioche : à la taille du Deck (48), plus grandes pour la lecture (64 à 72), ou en éventail
par catégorie (une main par couleur) ?

---

## 4. Focus à la Hyprland, sans verrou

**Un seul langage de focus :**
- **Le cadre de focus, emprunté à Hyprland** : `col.active_border` (un dégradé possible), `border_size`,
  `col.inactive_border`, et `dim_inactive` en option. Il s'applique aux fenêtres comme aux objets du shell (carte du
  Deck, carte de la pioche, module de la Bar, ligne de menu).
- **Un graphe de focus directionnel commun** : `Super + ←↑→↓` ou `hjkl` passe d'une fenêtre à l'autre, et aussi
  vers la Bar, le Deck ou l'AppStack ouvert, qui sont des nœuds comme les autres.
- **`follow_mouse` 0, 1, 2 ou 3 comme dans Hyprland**, appliqué au shell aussi.

**Aucun verrou.** Une surface ouverte (AppStack, panneau, fiche, menu de la Bar) n'est jamais modale :
- un clic sur une fenêtre lui donne le focus ;
- la surface reste ouverte, sans focus (en grisé) ;
- `Échap` ne la ferme que si elle a le focus.

C'est la politique de fermeture, par surface, qui reste à choisir :

- **F1 — persistante** : la surface reste jusqu'à une fermeture explicite (son déclencheur, Échap focalisé, ou ×).
- **F2 — se retire quand elle perd le focus depuis N s** (à régler).
- **F3 — se ferme au clic extérieur** (le comportement actuel, à éviter selon ton principe).
- *(reco)* : un réglage par surface. Par défaut : F1 pour l'AppStack et les panneaux, F2 pour les fiches de carte,
  et une fermeture au départ du pointeur pour les étiquettes.

*Réalité Wayland à garder en tête* : dans la vraie scène, c'est `keyboard_interactivity = on_demand` du
layer-shell qui permet cela. Le labo simule le même contrat pour qu'on ne promette rien que la scène ne puisse
tenir.

**Q4.** Politique de fermeture par défaut, par surface (F1, F2 ou F3) ? Et quels accords clavier par défaut : je
propose ceux de Hyprland (`Super+Q` fermer, `Super+F` plein écran, `Super+V` flottant, `Super+1…0` espaces) et
`Super+Espace` pour l'AppStack ?

---

## 5. Contenu de decklabv2

**Une simulation Hyprland, fonctionnelle :**
- les dispositions **dwindle** (par défaut dans Hyprland, en découpe binaire) et **master** ;
- les espaces 1 à 10, et un espace spécial (scratchpad) ;
- flottant, plein écran, groupes en onglets ;
- `gaps_in` et `gaps_out`, la bordure, l'arrondi ;
- `Super` + glisser pour déplacer, `Super` + clic droit glissé pour redimensionner ;
- `movefocus`, `movewindow` et `swapwindow` au clavier ;
- les animations `windowsIn` / `windowsOut` / `workspaces`, avec des béziers réglables.

**La Bar, avec tous ses modules :**
- le logo et le menu de session ;
- les espaces, cliquables, avec la marque des fenêtres ;
- le titre de la fenêtre active ;
- l'horloge, qui ouvre le tableau de bord (calendrier, médias, ressources) ;
- le tray ;
- l'état (wifi, bluetooth, volume, batterie), avec l'OSD ;
- les notifications.

Chaque popover est une extrusion de la matière de la Bar.

**Le Deck et la pioche**, avec les cartes et le gestionnaire de contrôles.

**Q5.** Une ou deux dispositions dans v2 (dwindle seul, ou dwindle et master) ? Plusieurs écrans simulés (tes deux
écrans réels : un paysage, un portrait) ou un seul ?

---

## 6. Manipuler les cartes comme un jeu

**Machine d'états** : repos → appui → (clic | maintien armé | glissé de réordonnancement) → saisie → survol d'une
cible → dépôt → exécution. Chaque transition a son animation.

- **Appui maintenu**, environ 180 ms, réglable :
  - un anneau de progression autour de la carte ;
  - la carte se soulève (échelle 1,06) et son ombre s'allonge.
  - Un mouvement avant le seuil donne un réordonnancement dans le Deck, comme la bande magnétique de v5.3, et non une
    saisie.
- **Saisie** :
  - la carte quitte sa place, qui se referme ou qui garde un fantôme (Q6) ;
  - elle suit le curseur avec une inclinaison proportionnelle à sa vitesse horizontale, comme une vraie carte tenue
    par un coin, sur un ressort sous-pas.
- **Cibles, en tenant compte de l'espace :**
  - **sur une fenêtre tuilée** : la zone de découpe dwindle s'affiche (le côté que pointe le curseur, comme les
    zones de dépôt de Hyprland), avec un aperçu du rectangle final ;
  - **sur un espace vide** : plein espace ;
  - **sur un espace de la Bar** : l'appli s'ouvre là ;
  - **sur le Deck** : une fente s'ouvre (épingler ou réordonner) ;
  - **sur la pioche** : désépingler ;
  - **sur la défausse** (à définir, Q6) : fermer toutes les fenêtres de l'appli.
- **Dépôt et exécution :**
  - la carte se retourne (sa face devient la fenêtre) ;
  - elle se déforme vers le rectangle de l'aperçu ;
  - la fenêtre « naît » de la carte, et ses voisines se décalent.
  - Une carte d'appli déjà ouverte déplace sa fenêtre ou en ouvre une nouvelle, selon le modificateur (Q6).
- **Équivalent clavier** :
  - `Espace` saisit la carte focalisée ;
  - les flèches choisissent la cible (l'aperçu suit) ;
  - `Entrée` dépose et `Échap` annule.
- **Idée** : une **main multiple**. `Maj` + clic sur plusieurs cartes, puis on les saisit ensemble : on dépose une
  main, qui ouvre une mise en page.

**Q6.**
- Après la saisie, la place reste-t-elle marquée d'un fantôme, ou se referme-t-elle ?
- La défausse : un coin de l'écran, un geste vers le bas hors du Deck, ou une zone qui n'apparaît que pendant la
  saisie ?
- Une carte déjà ouverte déposée sur la table : nouvelle fenêtre par défaut et `Maj` pour déplacer, ou l'inverse ?

---

## 7. Architecture du labo lui-même (pas de paresse technique)

- **Sources découpées en modules ES** :
  - `geometry` : la matière (P1), le contour, la marge ;
  - `wm` : la simulation Hyprland ;
  - `focus` : le graphe directionnel ;
  - `cards` : le modèle, la machine d'états, l'anim ;
  - `controls` : le registre d'actions ;
  - `bar`, `deck`, `appstack` : les présentations ;
  - `lab` : l'inspecteur.
- **Un petit script assemble un `decklabv2.html` autonome**, ouvrable en `file://`. Les modules ES y sont bloqués,
  ce qui justifie l'assemblage, sur le modèle de v5.3.
- **Des tests sans navigateur** (node) pour les fonctions pures :
  - marge minimale ≥ m ;
  - tuilage dwindle (aires, pas de chevauchement) ;
  - graphe de focus (chaque fenêtre est joignable) ;
  - machine d'états des cartes ;
  - sérialisation des paramètres.
- **Noms et unités alignés sur la scène Rust** (`CARD`, `GAP`, `PAD`, `TAB`, les clés de `surface_prefs`), pour que
  le JSON exporté du labo devienne des réglages sans traduction.
- *Contre-argument à garder en tête* : un labo HTML trop riche peut diverger de la scène. *Parade* : chaque
  comportement du labo cite la fonction de la scène qu'il préfigure, et marque ce qui n'existe pas encore côté
  scène.

**Q7.**
- Le labo reste-t-il dans `gnosix/docs/prototypes/` (versionné avec la scène) ou rejoint-il
  `gnu6-live/public/prototypes/`, à côté de v5.3 ?
- Le labo en FR seul, ou FR et EN dès v2 (Gnosix suppose l'i18n) ?

---

## Décisions de l'opérateur (2026-12-09)

- **Q1 — Matière** : l'enveloppe gonflée (P1). Les cartes sont gonflées d'une marge `m` et réunies par union lisse ;
  `m` est un réglage distinct de `PAD`.
- **Q2 — Contrôles** : l'architecture hybride, *avec une solution ingénieuse contre la dérive*. Ma proposition :
  1. **Une seule vérité** : le registre d'actions de Gnosix, versionné dans le profil.
  2. **Les binds Hyprland ne portent jamais d'action**, seulement un identifiant : `bind = SUPER, Space, exec,
     gnosix-ctl action appstack.toggle`. Le corps de l'action vit uniquement dans Gnosix, et seul le couple
     accord → identifiant peut dériver.
  3. **Le bloc généré est signé** : `# gnosix:begin rev=640 sha256=…` … `# gnosix:end`. Une retouche à la main dans le
     bloc casse l'empreinte. Elle est alors détectée, jamais écrasée en silence, et proposée à l'import.
  4. **La vérité d'exécution est lue, pas supposée.**
     - À chaque démarrage et à chaque révision du profil, Gnosix lit `hyprctl binds -j` et compare les binds actifs à
       sa projection.
     - Chaque accord a l'un de trois états :
       - *possédé* (il vient de Gnosix) ;
       - *adopté* (un bind d'origine extérieure, importé dans le registre) ;
       - *extérieur* (connu, laissé tel quel).
     - Un conflit (même accord, deux actions) apparaît dans le gestionnaire de contrôles avec trois choix : adopter,
       remplacer ou laisser.
  5. **Application à chaud et vérifiée** : `hyprctl keyword bind …` sans recharger la configuration, écriture du
     fichier pour la persistance, relecture de `hyprctl binds -j`, puis un reçu.
  6. **Survie si le shell tombe** : le bloc compile un repli direct pour les actions qui n'ont pas besoin du shell
     (lancer, commande) : `gnosix-ctl action X || <commande compilée>`. Les raccourcis essentiels tiennent alors sans
     Gnosix.
- **Q4 — Fermeture des surfaces** : un réglage par surface, avec des valeurs par défaut soignées (« réglage par
  défaut ++ »).
  - **Défaut constaté dans la vraie Bar** : le module de session vole le focus du curseur une fois ouvert, et attend
    Échap ou un clic ailleurs. C'est le verrou à proscrire.
  - Le comportement devient un paramètre sélectionnable par surface :
    - persistante ;
    - se retire sans focus après N s ;
    - se ferme au départ du pointeur ;
    - se ferme au clic extérieur.
  - Valeurs par défaut proposées :
    - AppStack et panneaux : persistants ;
    - fiche de carte : se retire après 3 s sans focus ;
    - étiquette : au départ du pointeur ;
    - popovers de la Bar (session, horloge, état) : au départ du pointeur, avec un délai de grâce de 400 ms ;
    - et aucune surface ne capture le pointeur.
- **Q3 — Pioche (AppStack)** : les cartes ont la même taille que dans le Deck (48), en grille, avec le rail des
  catégories à gauche.
- **Q5** : les dispositions **dwindle et master**, commutables à chaud. **Un seul écran** (1920×1080).
- **Q6a — Fantôme (le jeton)** :
  - Le jeton n'apparaît que lorsqu'une carte s'éloigne du Deck. Sa place devient alors un jeton : le logo de l'appli,
    monochrome, à l'endroit où se trouvait la carte.
  - Au dépôt sur le bureau :
    - si l'appli n'était pas épinglée, le jeton disparaît ;
    - si elle l'était, le jeton redevient la carte.
  - **Aucun jeton** quand on manipule des cartes au sein du Deck, entre les pioches, ou avec l'AppStack.
- **Q6b — Défausse** : une zone qui n'apparaît que pendant une saisie, extrudée de la matière près du Deck. Fermer
  demande une confirmation par maintien.
- **Q6c — Carte d'une appli ouverte déposée sur le bureau** : par défaut, sa fenêtre active va à l'endroit visé ;
  avec `Maj`, une nouvelle fenêtre s'ouvre là. C'est réglable.
- **Q7** : le labo vit dans `gnosix/docs/prototypes/`, en **FR et EN** dès v2.
- **Gestionnaire de contrôles** : sa surface complète s'ouvre dans le panneau du Deck, depuis une carte-module
  « Contrôles ». Les Réglages y renvoient et en montrent l'essentiel.
- **Jokers** : ils entrent dans v2, dans le Deck. Une macro peut être épinglée comme carte-joker, avec un dos
  distinct : un clic l'exécute, et un dépôt sur le bureau l'exécute à cet endroit.

## Construction de decklabv2 (2026-12-09)

**Fichiers**
- `decklabv2.html` : la page autonome, qui s'ouvre depuis le disque. Elle est générée ; ne pas la modifier à la main.
- `decklabv2/src/*.js` : les modules purs, testés sans navigateur :
  - `material` (enveloppe gonflée P1) ;
  - `wm` (dwindle, master, espaces, spécial, flottant, plein écran, aperçu de dépôt) ;
  - `focus` (graphe directionnel, `follow_mouse` 0–3) ;
  - `cards` (machine à états du geste, règles du jeton, sens d'un dépôt) ;
  - `controls` et `sha256` (registre, bloc signé, relecture, adoption) ;
  - `i18n` (FR et EN) ;
  - `catalog`.
- `decklabv2/src/ui/*.js` : l'interface. Les fichiers sont concaténés dans l'ordre de leur nom.
- `decklabv2/build.py` : assemble la page. Il intègre les icônes Tabler depuis `crates/gnos-icons/data/outline.tsv` et refuse de construire si une clé de traduction manque.
- `decklabv2/tests/` : `node --test tests/` passe ses 38 tests. On y vérifie notamment :
  - la marge garantie sur 12 configurations ;
  - que l'aperçu de dépôt correspond exactement à l'atterrissage ;
  - l'absence de chevauchement des fenêtres ;
  - l'atteignabilité dans le graphe de focus ;
  - la signature et la détection d'une retouche.

**Reconstruire** : `python3 docs/prototypes/decklabv2/build.py`.

**Vérifié en navigateur sans écran** : aucune erreur JavaScript.
- Captures prises :
  - la vague et l'étiquette ;
  - l'AppStack en grille de cartes ;
  - les cinq onglets des Contrôles et les Réglages ;
  - les menus de la Bar extrudés (horloge, session, état, notifications) ;
  - le glissement entre espaces ;
  - les dispositions dwindle et master ;
  - le graphe de focus ;
  - le chemin clavier des cartes ;
  - le maintien, la saisie, le jeton, la défausse armée et le vol de la carte qui se retourne en fenêtre ;
  - la macro jouée à l'endroit du dépôt ;
  - Super+glisser et Super+clic droit ;
  - l'épinglage depuis l'AppStack ;
  - la retouche manuelle, puis son import ;
  - l'enregistrement d'un raccourci en conflit ;
  - l'espace spécial et une fenêtre flottante ;
  - le Deck à droite, la Bar en haut, l'anglais.
- La vue « marge mesurée » affiche un minimum de 6,00 px pour une consigne de 6.

**Arbitrages pris par défaut, à valider** (chacun est réglable dans le labo) :
1. **Super dans le labo.** Sous Hyprland, le vrai Super n'atteint jamais la page. Alt le remplace par défaut ; on peut choisir Ctrl+Alt ou le bouton « Super » verrouillable. Sous Chromium Linux, Alt+1…8 peut être pris par le navigateur.
2. **Clic sur une carte de l'AppStack.** Le clic lance l'application et ferme l'AppStack. Un glisser-déposer ne la ferme pas. Réglage : `asCloseOnLaunch`.
3. **Carte active non épinglée déposée sur le bureau.** Son jeton disparaît. La carte reste dans le groupe des applications ouvertes, puisque l'application tourne toujours.
4. **`follow_mouse` 1.** Le survol d'une fenêtre ne retire jamais le clavier à une surface du shell, par exemple pendant une recherche dans l'AppStack. Seul un clic le fait.
5. **Joker déposé sur le bureau.** Ses étapes « espace N » sont ignorées : c'est l'endroit du dépôt qui l'emporte. Sa première fenêtre s'ouvre dans la tuile visée, les suivantes dans le même espace.
6. **Combinaison en double.** Comme Hyprland déclenche les deux, la ligne est classée « conflit ». Trois issues sont proposées : garder la vôtre (adoption), remplacer la vôtre (votre ligne est commentée, sur votre geste), ou céder la combinaison.
7. **Cartes-modules.** Elles ne quittent pas le Deck : pas de dépôt sur le bureau, pas de défausse. Elles se réordonnent entre elles seulement.
8. **Graphe de focus.** Super+flèches atteignent aussi la Bar et le Deck, ce qu'on peut désactiver. Dans une surface, les flèches seules la parcourent, et la flèche qui sort de la surface rejoint le graphe.
9. **Position du Deck.** Le Deck recouvre les fenêtres comme dans la scène (`reserved` [44,10,10,10]). Une option lui fait réserver sa place.

## Tour 2 — fenêtres, focus curseur d'abord, session au coin, vérifications (2026-12-09)

Retour opérateur : « ça manque de vérification, et d'options avec la gestion des fenêtres ; la session devrait coller le contour haut ; le logo Gnosix animé ouvert/fermé ; le focus suit d'abord le curseur, et le clavier navigue quand la souris est au repos ».

### Ce qui a été fait

- **Moteur de fenêtres** (`src/wm.js`), options nommées comme `hyprland.conf` :
  - dwindle : `force_split`, `preserve_split`, `smart_split`, `split_width_multiplier`, `default_split_ratio`, `use_active_for_splits`, `special_scale_factor`, `pseudotile`, `swapsplit` ;
  - master : 5 orientations, `nmaster` par espace (`addmaster`/`removemaster`), `new_status`, `new_on_top`, `drop_at_cursor`, `swapwithmaster`, `orientationnext`, `rollnext` ;
  - groupes à onglets : `togglegroup`, `changegroupactive`, `moveintogroup`, `moveoutofgroup`, et dépôt sur la barre d'onglets ;
  - flottantes : `pin`, `centerwindow`, `moveactive`, `resizeactive`, et redimensionnement par la bordure (`resize_on_border`, `extend_border_grab_area`) ;
  - espaces : `e+1`/`e-1`/`previous`, `workspace_back_and_forth`, `close_special_on_empty`, `new_window_takes_over_fullscreen` ;
  - focus : `focus_on_close`, `cyclenext`, `focuscurrentorlast` ;
  - règles de fenêtres par application : flottante, taille, espace (en silence), épinglée, pseudo.
- **Une seule table** (`src/ui/00b-wmopts.js`) pilote, pour chaque option, le défaut, l'inspecteur, Réglages › Fenêtres (9 sous-onglets dont « Règles ») et le moteur. Elle pilote aussi la ligne écrite dans le **bloc signé**, qui porte désormais les options, les couleurs, les animations et les `windowrulev2` avant les binds. Une option changée réécrit le bloc après 450 ms de repos.
- **Focus « curseur d'abord »** : avec `follow_mouse 1`, ce qui est sous le curseur en mouvement prend le clavier : fenêtres et, en portée « tout », cartes du Deck, modules de la Bar et éléments de panneau. Une touche qui déplace le focus l'épingle sous le curseur au repos. Le curseur le reprend après `retakePx` (8 px par défaut) si `mouse_refocus` est actif (défaut Hyprland), ou seulement en entrant dans un autre élément sinon. Un champ de recherche rempli garde le clavier (`fieldHold`).
- **Popovers de la Bar collés au coin** : quand l'ancre est près d'un bout de la Bar, le popover part du bord du cadre, sans arrondi ni congé. L'arc du coin du trou se décale de la profondeur du popover (`holePoints`, `flushA`/`flushB`, testé).
- **Cube Gnosix** sur le bouton de session : faces orange, face sombre `>_`. Animation par ressort, rapide et fluide : `lid` (le couvercle se lève, par défaut), `spin` (1/6 de tour) ou `none`.
- **Vérifications** :
  - panneau en direct dans l'inspecteur : marge, tuiles, focus visible, nœud clavier réel, atteignabilité aux flèches, dépôt = aperçu, bloc intact, bloc = options, popover au bord, textes traduits ;
  - `qa/run.cjs`, un QA headless qui *affirme* l'état (45 assertions, captures pour l'œil, code de sortie) ;
  - 67 tests unitaires, dont un fuzz de 4 000 opérations × 2 dispositions et 400 dispatchers aléatoires dans la page ;
  - garde-fou du build : un nom déclaré deux fois au premier niveau est refusé.

### Défauts trouvés en vérifiant (corrigés)

1. `slotOf` existait dans le moteur et dans l'UI. La concaténation faisait gagner la version UI, donc le moteur, dans la page, appelait la mauvaise fonction. Les tests Node ne pouvaient pas le voir. Correctif : `slotOfWin`, et le build refuse désormais les doublons.
2. Redimensionner par une bordure déplaçait le premier séparateur du même axe, pas celui de la bordure saisie. Le séparateur suit maintenant le bord saisi et reste tenu pendant tout le geste, même si un split bascule sous le pointeur.
3. Un split visé (smart_split, dépôt) était recalculé par la forme de sa boîte. Il est maintenant verrouillé, comme dans Hyprland.

### Arbitrages par défaut de ce tour (à confirmer)

10. Arbitrage 4 remplacé : le survol prend le clavier partout (portée « tout »), sauf un champ rempli.
11. `mouse_refocus` actif par défaut (comme Hyprland), seuil de reprise 8 px.
12. **Décidé (opérateur, 2026-12-09)** : `preserve_split` activé par défaut, contrairement à Hyprland. Une pile reste une pile quand on redimensionne, et Super+J inverse une séparation à la main. Sans cette option, élargir une colonne pouvait faire basculer une pile verticale en côte à côte.
13. Popovers collés au coin sous 40 px du bout de la Bar.
14. Cube : animation `lid`.
15. Règles d'exemple : calculatrice flottante 360×520, Spotify sur l'espace 2 en silence.

### Limites connues

- À plus d'environ 10–12 tuiles dwindle sur un même espace, les plus profondes passent sous le pixel, comme dans Hyprland. Le fuzz de la page plafonne donc à 10 tuiles par espace.
- La syntaxe des règles écrites est `windowrulev2` ; les versions récentes d'Hyprland ont changé la syntaxe des règles, et c'est à valider contre la version installée avant tout port.

Reconstruire et vérifier : `python3 build.py && node --test tests/ && node qa/run.cjs <dossier>`.

## Tour 3 — le jeu : main, cache, jetons (2026-12-09)

Retour opérateur (résumé fidèle) : le jeu ne doit pas indiquer ce qui tourne. On n'« épingle » plus, on **arme dans le jeu** (« jeu » = traduction choisie de *deck*). Le jeu est une version *curated* d'un dock ou lanceur. Il a deux espaces : **la main**, où l'on arme les apps pour un démarrage rapide, et **la cache**, où l'on range une instance pour plus tard, de façon persistante entre les espaces. Corriger le clic à côté des menus contextuels. Les modules ne sont peut-être pas des cartes. Approfondir l'ouverture et la fermeture des panneaux. Travailler la matière. Lancer des audits (micro-composants, micro-animations, continuité visuelle).

### Décisions (opérateur, 2026-12-09)

| # | Sujet | Décision |
|---|---|---|
| J1 | Clic sur une carte armée dont l'app tourne | **Réglable par carte** : « rejoindre » (focus, ou sortie de cache) ou « toujours lancer ». Défaut : rejoindre. Maj+clic ou un dépôt lance toujours. |
| J2 | Où revient une instance sortie de la cache | **Sur l'espace courant**, tuilée près de la fenêtre active, ou au point de dépôt si on la glisse. |
| J3 | Forme d'une instance en cache | **Carte pliée** : la fenêtre se plie en carte, la carte se déplie en fenêtre ; les instances d'une même app s'empilent. |
| J4 | Modules (AppStack, Contrôles, Réglages, Micro) | **Jetons animés** par défaut. Cartes, bouton + menu et contextuel restent au choix dans les Réglages. |
| J5 | Clic à côté d'un menu contextuel | **Hybride** : le clic ferme le menu et agit sur une fenêtre ou le bureau ; sur une carte, un jeton ou un module de la Bar, il ne fait que fermer. Un clic droit ailleurs rouvre directement le menu de la nouvelle cible. Échap ferme et rend le focus d'avant. |
| J6 | Ouverture d'un panneau | **Monte puis s'élargit** depuis le jeton qui s'enfonce. Le contenu reste fixe et ce sont les bords qui le dévoilent. La fermeture rejoue l'inverse et reste interruptible. |
| J7 | Lexique | FR : jeu · main · cache · armer / désarmer · ranger / sortir. EN : Deck · Hand · Stash · arm / disarm · stash / draw. |
| J8 | Matière de la cache | **Poche en creux** : même matière, la main en relief, la cache en renfoncement ; les cartes pliées y sont à demi enfoncées. |
| J9 | Ranger la fenêtre au clavier ou à la souris | **Super+clic droit bref** (sans bouger) range la fenêtre sous le curseur ; **Super+clic droit glissé** redimensionne comme avant. **Super+Tab** range la fenêtre focalisée, **Super+Maj+Tab** sort la dernière rangée. Côté Hyprland : `bindc = SUPER, mouse:273, movetoworkspacesilent, special:stash` (le drapeau `c` déclenche au relâchement sous `binds:drag_threshold`) à côté du `bindm` de redimensionnement. Les onglets de groupe passent à Super+grave (Super+²). Arbitrage par défaut : le focus du jeu, qui était sur Super+grave, passe à Super+K. |
| J10 | Plusieurs moniteurs | **Un jeu par écran, une cache commune** à tous les jeux (une fenêtre rangée sur un écran se sort sur un autre). Ce sera réglable. Le lab simule un seul écran ; question ouverte : la main est-elle commune ou propre à chaque écran ? |

Technique de la cache : un espace spécial caché d'Hyprland (`special:stash`), jamais affiché comme tel. Ranger correspond à `movetoworkspacesilent special:stash`, sortir à `movetoworkspace <courant>`, puis un placement au point de dépôt.

Audits ouverts (chantier micro-composants, micro-animations, continuité visuelle) : `decklabv2/audits/01-micro-composants.md`, `02-micro-animations.md`, `03-continuite-visuelle.md`.

### Ce qui a été fait (tour 3)

- **Modèle** : `S.hand` (la main, cartes armées) remplace les épingles ; `S.armMode` porte le mode de clic de chaque carte (J1). La cache est `wm.stash` sur l'espace caché `stash` (fonctions `stashWindow`, `drawWindow`, `stashList`, `reorderStash` dans `src/wm.js`, testées et fuzzées).
- **Le jeu n'indique plus ce qui tourne** : plus de point ni de marque « lancée » dans le jeu ni dans l'AppStack. L'AppStack montre seulement ce qui est armé. La Bar garde son tray, qui est son rôle.
- **Rejoindre / lancer** (`joinOrLaunch`) : l'instance de l'espace courant, sinon la plus récente ailleurs, sinon celle de la cache (sortie ici), sinon une nouvelle. Un nouveau clic sur une app déjà focalisée passe à l'instance suivante. Maj ou un dépôt lancent toujours.
- **Ranger / sortir** (`src/ui/07b-stash.js`) : la fenêtre se plie en carte (un vol à deux faces) jusque dans la poche ; la carte se déplie en fenêtre. Le vol est un seul objet, et la fenêtre n'apparaît qu'à l'atterrissage, sans doublon. Gestes possibles :
  - Super+Tab ;
  - Super+clic droit bref ;
  - Super+glisser dans la poche ;
  - `movetoworkspacesilent special:stash` ;
  - Super+Maj+Tab ;
  - un clic sur la carte pliée ;
  - un dépôt (sur une tuile, avec l'aperçu exact de la fenêtre elle-même) ;
  - la défausse (fermer l'instance).
- **Le bloc Hyprland** écrit `binds:drag_threshold`, `bindm` (déplacer / redimensionner) et `bindc = SUPER, mouse:273, movetoworkspacesilent, special:stash`.
- **Jetons** : les modules sont des pièces empilées qui s'étalent au survol. Leur anneau indique ouvert (tertiaire) ou enregistrement (rouge). Les Réglages › Jeu proposent jetons, cartes, bouton + menu, ou selon la place.
- **Clic à côté (J5)** : `policyPress` dit si la pression est « consommée ». Le clic qui suit une pression consommée est avalé en phase de capture, et Échap ferme la fiche depuis n'importe quel focus.
- **Panneau qui monte (J6)** : sa colonne monte du jeton puis s'élargit. Le centre et la base du panneau sont pris à l'ouverture (`finalHold`, `baseHold`) : le jeton qui s'enfonce et la loupe qui se relâche ne déplacent plus le contenu. La QA mesure 0 px de dérive pendant toute l'ouverture.
- **Vocabulaire** : aide, fiches, AppStack, gestionnaire de cartes (« La main », mode par carte, désarmer) en FR/EN.

### Vérification

- `node --test tests/` : **73/73**.
- `qa/run.cjs` : **65/65** (20 nouvelles assertions), dont :
  - le jeu sans indicateur de lancement ;
  - les jetons ;
  - Super+Tab qui range, avec la carte pliée dans la poche ;
  - la cache qui persiste entre espaces ;
  - Super+Maj+Tab qui sort ici ;
  - le Super+clic droit bref ;
  - le clic sur une carte pliée ;
  - rejoindre puis lancer ;
  - les quatre cas de clic à côté et Échap ;
  - la montée du panneau avec son contenu immobile.
- Défaut trouvé en vérifiant : le contenu d'un panneau dérivait de 10 px en largeur et 30 px en hauteur pendant l'ouverture (le jeton s'enfonçait sous lui). Corrigé.
- Faux échec de la QA : le test visait la tuile sous une calculatrice flottante, alors que l'app rangeait à juste titre la fenêtre du dessus. Le test lit désormais la fenêtre qui a reçu la pression.
- Hauteur de la fiche (corrigé après le tour 3, 2026-12-09) : la formule comptait chaque séparateur comme une ligne pleine — jusqu'à 52 px de vide sous la dernière ligne, mesuré au navigateur sur les 6 variantes (excédent = 10 px + 23 px par séparateur). La hauteur suit maintenant le CSS de `.sheet` (padding 20, h3 ~20,3 + marge 6, lignes 30 px, séparateurs 9 px, gaps 2 px) ; excédent mesuré après coup : 0 px partout.

## Tour 4 — J10 modélisé, fermeture au grab, correctifs audits (2026-12-09)

Décisions opérateur : cartes locales **à la suite** de la main commune ; armement local par **action dans la fiche** ; audits **avec correctifs directs**.

- **J10** : `S.hand` (commun) + `S.handLocal[écran]` ; le jeu de l’écran affiche `handView()` = communes puis locales de l’écran. `armLocal` ne fait rien si la carte est déjà commune. La fiche d’une app non armée propose « Armer » et « Armer sur cet écran » ; celle d’un joker de même. `disarm` retire la carte partout. Le gestionnaire de cartes liste la main fusionnée (suffixe « sur cet écran », réordonnancement dans chaque liste). Le lab simule un écran (`S.screen = 'main'`).
- **Fermeture au grab** (option `closeOnGrab`, Réglages › Cartes › gestes, défaut oui) : quand une appcard est saisie et tenue, les surfaces Gnosix ouvertes se ferment — sauf celle qui contient la carte saisie (l’AppStack reste ouverte tant que le curseur y est, et se ferme quand il en sort). Option désactivée : comportement historique (seuls `tab`/`sheet` se fermaient).
- **Hauteurs `.sheet`** : `sheetH(btns, seps, header)` factorise fiche, tray et session sur le CSS réel. Mesures navigateur : tray naturel 153 (cible 184 avant), session 231 (cible 268), fiche armée 228 (cible 280). Excédents résorbés.
- **Reduced motion** : suit le réglage OS (`prefers-reduced-motion`) tant que l’opérateur n’a pas touché le toggle (vérifié par sonde : OS+aucun pref → vrai ; pref explicite → gagne ; OS neutre → faux). Media query CSS coupant les transitions `.dimmer/.wsd i/.sw::after` et l’animation des toasts.
- **États** : `:active` sur `.row`/`.btn`/`.ib` ; `:focus-visible` générique, supprimé sur `[data-fk]` (l’anneau `.kfocus` du système de focus clavier y garde la main, pas de double anneau).
- **Vérification** : `node --test tests/` 77/77 (dont `hand.test.js`) ; QA 75/75 (dont J10 et les trois cas closeOnGrab). Faux départs QA corrigés en route : section J10 déplacée avant le fuzz (voir `reach` ci-dessous), unités `boxOf` (`width`/`height`), collision de noms dans le harnais.

## Tour 5 — trois défauts des captures, le déplacement live, la mémoire de layout (2026-12-09)

Retour opérateur (captures) : fiche coupée, cache étrange, deux boutons de session dans la Bar ; et demande de fond : *le gestionnaire de fenêtre doit réagir en direct entre Hyprland et l'aperçu, avec mémoire de layout ; clic droit annule le déplacement, l'overlay suit le curseur comme une vraie fenêtre*.

Décisions opérateur : reflet réel + reflow live ; mémoire **persistante par espace** ; clic droit annule sur **toutes** les fenêtres.

- **Bar** : le second bouton de session (l'icône power séparée) est retiré. Il reste un seul point d'entrée, le cube ; son menu offre toujours verrouiller / déconnexion / veille / redémarrer / éteindre.
- **Fiche coupée** : les surfaces n'ont pas de fond propre (le matériau est derrière) et les cartes du jeu dépassent de ~19 px au-dessus de la bande. La fiche les laissait donc voir à travers sa dernière ligne. `placeSurface` reçoit maintenant le sommet réel des cartes (`deckClear`) et décale la surface au-dessus : écart mesuré 4 px, toutes les lignes dans la boîte.
- **Cache** : les fenêtres rangées étaient rendues en **chips de 38×20 px** (`itemSize` leur donnait la taille d'un jeton). Elles sont désormais des cartes de la taille d'une carte, dos avec l'icône de l'app et le pli, à demi enfoncées sous la lèvre. Piège CSS corrigé au passage : `padding-top:16%` se résout contre la largeur du conteneur (1208 px) et donnait une carte de 195 px de haut.
- **Déplacement live** : `dropHint` calculait déjà la cible avec la fonction qui commite ; le déplacement l'applique maintenant **en direct** dès que la cible change (`moveWindowTo`), donc la mosaïque se réorganise pendant le survol, la fenêtre suivant le curseur. Un seul modèle : l'aperçu est la cible calculée, pas un décor.
- **Clic droit / Échap annulent** le déplacement, tuilées comme flottantes : `snapshotLayout` fige l'espace au grab (tiling, flottantes, rectangles), `restoreLayout` le remet à l'identique. Le clic droit est capté sur `contextmenu` (un second `pointerdown` n'est pas fiable sous Chromium pendant qu'un bouton est tenu).
- **Mémoire de layout** : `exportLayout` / `importLayout` (version 1) sérialisent espaces, groupes et fenêtres ; la page l'écrit au plus deux fois par seconde et le relit au chargement. Un layout d'une autre version, ou vide, est refusé (le seed reprend). Les onglets de groupe sont préservés : un slot est une fenêtre **ou** un groupe (bug attrapé par la QA au rechargement).
- **Vérification** : `node --test tests/` 82/82 (dont snapshot/restore, aller-retour export/import, groupe, snapshot corrompu) ; QA 83/83, dont reflow live mesuré, fenêtre sous le curseur, clic droit qui restaure, et layout identique après rechargement.

## Tour 6 — audits : le contrôle vit sous le doigt, le toast sort (2026-12-09)

Ouverture du chantier audits par les deux défauts **mesurables** d'`audits/03-continuite-visuelle.md`, mesurés avant correction plutôt que supposés.

- **Curseur détruit à chaque `input`** : `setP` re-rendait le panneau Réglages entier à chaque changement, donc l'élément qu'on glisse était remplacé (nœud différent, focus perdu, valeur retombée). Mesuré : 6/6 échantillons « nouveau nœud ». Les contrôles de panneau éditent maintenant **en place** (`setP(k, v, quiet)`), leur `<output>` se met à jour seul ; le re-rendu reste pour les boutons, les bascules et la langue. Après correction : même nœud sur toute la glissée, valeur 3 → 20, focus conservé.
- **Sortie des toasts** : le conteneur était réécrit en `innerHTML` à l'expiration, la sortie était une coupure. Les toasts sont maintenant des nœuds stables par id : celui qui part reçoit `.out` (fondu + montée, 220 ms) puis disparaît. Mesuré sur 5,2 s d'échantillonnage : `in` × 104 → `out` × 6 (240 ms) → absent.
- **Effet de bord évité** : la langue passe aussi par un contrôle silencieux ; son re-rendu global est traité **avant** le retour silencieux, sinon le changement de langue aurait été avalé.
- **Vérification** : QA 86/86 (deux assertions neuves : le curseur survit à la glissée, le toast a une sortie), unitaires 82/82.

### Reste ouvert

- J10 réel multi-écrans : le modèle est en place (lab mono-écran) ; un jeu par écran affichant la main commune reste à construire quand le lab simulera plusieurs écrans.
- Continuité des re-rendus (audit 03 §5) : contenu qui change pendant que la découpe glisse, switches/curseurs recréés par les re-rendus, toasts hors matière — findings documentés, correctifs à arbitrer lot par lot.
- Consolidation des jetons : les tables des audits 01/02 existent ; les appliquer au CSS/code reste à arbitrer.
- `reach` après le fuzz (constaté en ajoutant J10) : dans l’état riche de fin de QA (44+ fenêtres accumulées par les tours précédents), le BFS de navigation clavier perd quelques fenêtres. Pré-existant au tour J10 (le fuzz seul, seed 99, donne un `reach` vert) ; le check du fuzz n’assertait volontairement que `wm/focusVisible/keyboardNode`. À investiguer : graphe `neighbour` dans les dispositions denses, ou géométrie transitoire.

### Revue des commits c81640ee…bda8f857 (2026-12-09)

Vérifié de nouveau : `node --test` 82/82 et `qa/run.cjs` 86/86, comme annoncé. Deux défauts sont corrigés (non commités) :

- **Annuler un déplacement cassait les groupes.** Pendant un déplacement en direct, passer sur la barre d'onglets d'un groupe fait rejoindre ce groupe. Le clic droit ou Échap restaurait l'arbre de l'espace, mais ni les groupes ni l'appartenance des fenêtres : la fenêtre se retrouvait à la fois tuile et membre (`checkInvariants` : « w1 twice »). Désormais, `snapshotLayout` enregistre aussi les groupes et, pour chaque fenêtre, `group`, `floating` et `pinned`. Un test reproduit le cas.
- **Le toast entrait et sortait en fondu d'opacité**, ce que l'opérateur refuse. Il sort maintenant de son bord et y rentre par un `clip-path`, sans fondu.

Après correction : `node --test` 83/83 et `qa/run.cjs` 86/86.

## Tour 5 — contrats de mouvement, cache multi-forme (2026-12-09)

Retour opérateur : « cache laide » (avec 7 fenêtres rangées, elle devenait une deuxième rangée de tuiles plus longue que la main, une barre des tâches déguisée) ; « propose une approche multi-configuration personnalisable » ; « refaire plus robuste et flexible les contrats d'animation, exemple : desktop.window → appcard.in.cache ».

### Contrats de mouvement (`src/motion.js`, pur, testé)

Chaque mouvement d'un objet entre deux lieux du shell est **un contrat déclaré par ses deux bouts**, par exemple `desktop.window → deck.stash.card` (ranger) ou `deck.stash.card → desktop.window` (sortir).

- **Lieux** : `desktop.window`, `deck.hand.card`, `deck.stash.card`, `deck.module.token`, `appstack.card`, `bar.ws`, `discard`, `surface.panel`, `held.card`. Les jokers (`deck.*`, `*`) servent de replis, et la correspondance la plus précise gagne.
- **Ce que déclare un contrat** :
  - le chemin (droit ou en arc) ;
  - la bascule (aucune, retournement par le haut ou par le côté, pliage) et son point de bascule ;
  - la durée et la courbe ;
  - ce qui est caché pendant le vol : la source dès le départ, la cible jusqu'à l'atterrissage (un objet, jamais deux) ;
  - le mouvement réduit : coupé net, ou bref et à plat ;
  - s'il est interruptible.
- **Garanties, vérifiées par 7 tests** :
  - un contrat qui anime l'opacité est **refusé dès sa déclaration** (pas de fondu) ;
  - le vol part exactement de la source et se pose exactement sur la cible ;
  - la face change **seulement de profil** (à 90°, aucune face n'est visible), donc on ne voit jamais l'échange ;
  - rien ne saute d'une frame à l'autre ;
  - un vol interrompu repart de là où il est.
- **Moteur (`src/ui/07c-motion.js`)** :
  - Les deux faces gardent leur taille naturelle et sont mises à l'échelle : le contenu ne se recompose jamais en vol.
  - Les bouts sont résolus à chaque frame : une cible qui bouge, comme une tuile qui se réarrange, reste là où le vol se pose.
  - « Une clé, un vol » : ranger puis sortir aussitôt reprend le vol en cours, sans saut (mesuré : 0,0 px).
  - Si la cible n'existe pas encore (la première carte d'une cache vide), le vol part quand même et la trouve en chemin. Ce défaut a été trouvé par la QA du portage, puis corrigé.
- **Réglages › Mouvements** : chaque contrat est listé par ses deux bouts, avec sa durée, son chemin et sa bascule, et un retour au contrat.
- **Portages** : le pli et le dépli de la cache, la carte qui devient fenêtre, la carte vers un espace de la Bar et le retour d'une carte passent tous par les contrats. L'ancien `flightsFrame` et `foldFrame` sont supprimés ; l'ancien pli changeait de face à 45°, donc de façon visible.

### Cache multi-forme (`P.stashForm`)

Les cinq formes sont réglables dans Réglages › Jeu :

| Forme | Repos (7 fenêtres, largeur mesurée) | Au survol |
|---|---|---|
| **paquet** (défaut) | un seul paquet, large d'une carte, avec les tranches colorées et une pastille du nombre (80 px) | s'étale en rangée |
| pile par app | une pile par app, plafonnée (« Piles au plus »), le reste dans la dernière (230 px) | s'étale |
| pochette | une enveloppe d'où dépassent les cartes (168 px) | les cartes sortent |
| tranches | des dos colorés de 9 px (81 px) | chaque tranche s'élargit en carte, sans coupure |
| rangée | toutes côte à côte, la référence (330 px) | — |

Réglages fins : la pastille du nombre, et l'étalement au survol (désactivable ; le clavier parcourt toujours la cache).

Autre ajout : **« Revenir au départ »** dans Réglages › Fenêtres › Général oublie la disposition mémorisée et rouvre les fenêtres de départ.

Vérification : `node --test` 90/90, `qa/run.cjs` 91/91 (5 nouvelles assertions : retour au départ, vol interrompu repris sur place, aucune opacité, largeur par forme, contrôles en direct).

### Tour 5 (suite) — `reach`, une fenêtre en main par Super+maintien

**Le contrôle `reach` (constat ouvert depuis le tour 4).** Sondage sur 4000 dispositions aléatoires :
- tuiles seules : 0 fenêtre perdue ;
- avec des fenêtres flottantes : 1645 fenêtres perdues, et **toutes** chevauchent une autre fenêtre.

Comme dans Hyprland, `movefocus` parcourt les fenêtres côte à côte ; une fenêtre flottante posée sur une tuile s'atteint au clic ou par cyclenext. Le contrôle signale donc ce cas en **avertissement** (« superposées, par clic ou cyclenext »). Il reste en **échec** pour une fenêtre perdue qui ne chevauche aucune autre. Un défaut annexe est corrigé : `toggleFloating` centrait une fenêtre flottante de taille minimale sur une petite tuile près du bord, ce qui la faisait sortir de l'écran ; elle est maintenant ramenée dans la zone (test ajouté). Si l'on veut que les flèches atteignent aussi les fenêtres flottantes, ce sera une décision Gnosix : un `movefocus` propre, au-delà de Hyprland.

**Super+maintien sur une fenêtre** (opérateur : « clic maintenu → anneau minuteur → la fenêtre devient une appcard saisie par le curseur » ; déclencheur décidé : **Super+maintien, partout**).
- Super+clic maintenu sans bouger remplit l'anneau (`winHoldMs`, 520 ms, réglable dans Fenêtres › Général). Bouger avant la fin donne le déplacement normal (`bindm movewindow`), comme pour Super+clic droit bref ou glissé.
- Quand l'anneau est plein, la fenêtre quitte sa tuile (la mosaïque se referme) et se plie en carte sous le curseur. Ce sont les contrats `desktop.window → held.card` et `held.card → desktop.window`.
- Déposer la carte :
  - dans le jeu : elle reste rangée, et sa carte se pose dans la poche ;
  - sur une tuile : elle s'y place, avec l'aperçu exact ;
  - sur un espace de la Bar : elle y est envoyée ;
  - sur la défausse (en maintenant) : elle est fermée ;
  - sur rien, ou avec Échap : elle se déplie à sa place exacte (instantané de la disposition).

Vérification : `node --test` 91/91, `qa/run.cjs` 95/95 (anneau puis carte, Échap qui rend la place exacte, dépôt dans le jeu).

### Tour 6 — J10 revu, deux sorties (étape 1)

**Revue de J10 (cartes locales).** Deux défauts sont corrigés et un manque est comblé.
- *Désarmer* agissait sur tous les écrans : une carte armée sur un écran disparaissait aussi de l'autre. Désarmer agit maintenant dans la portée où l'on voit la carte : une carte locale ne quitte que cet écran, une carte commune ne quitte que la main commune.
- *Réordonner par glisser* ne faisait rien sur une carte locale, parce que le déplacement ne cherchait que dans la main commune. Chaque carte se déplace maintenant dans sa propre portée : une carte commune parmi les communes, une carte locale parmi les locales de cet écran. Armer une carte dans la main commune retire aussi ses copies locales, devenues redondantes.
- *Le manque :* le labo n'avait qu'une sortie (`S.screen` toujours à `main`). On ne voyait donc jamais J10 à l'œuvre.

**Deux sorties côte à côte (opérateur : « vraies sorties, par étapes », géométrie réglable).**

*Étape 1, faite.* Chaque sortie est un moniteur au sens de Hyprland.
- Ce qui est propre à chaque sortie : sa racine (une copie de `#screen`), sa taille, son espace actif (et son espace spécial), sa Bar, son Deck, ses panneaux, ses vols, le geste en cours et le focus clavier.
- Ce qui est commun aux deux : les fenêtres, la main commune, la cache et les réglages.
- J10 : les cartes locales sont rangées sous l'identifiant de la sortie, sans code de plus.
- Le focus : le curseur fait passer le focus d'une sortie à l'autre, et le clavier va à la sortie focalisée.
- Un espace n'est montré que sur une sortie. Super+n, un point de la Bar ou un focus qui suit une fenêtre vers l'espace qu'une autre sortie montre focalise cette sortie, comme le fait Hyprland par défaut. On n'obtient jamais deux vues du même espace.
- Les notifications s'affichent sur la sortie focalisée.
- La mémoire de disposition garde l'espace de chaque sortie.
- Un nouveau moniteur reçoit le premier espace qu'aucune sortie ne montre, vide si possible.

Réglages (inspecteur › Labo) :
- « Second écran » : aucun, portrait 1080×1920 (par défaut), paysage 1920×1080 ou paysage 2560×1440 ;
- son côté : à droite ou à gauche.

Les deux sorties sont centrées l'une sur l'autre verticalement.

Code : `src/ui/10b-outputs.js`. Le code qui dessine tourne sur une sortie à la fois : `useOutput(o)` charge l'état de cette sortie dans les globales de la page, et `$` cherche d'abord dans sa racine. Entre deux images et deux événements, la page reste posée sur la sortie focalisée.

*Étape 2, à venir.* Glisser une carte ou une fenêtre d'une sortie à l'autre. Pour l'instant, un geste reste sur la sortie où il a commencé.

Ouvert (à proposer) : distinguer à l'œil une carte locale d'une carte commune dans le Deck, et faire passer une carte armée de commune à locale, ou l'inverse, depuis sa fiche.

Vérification : `node --test` 91/91, `qa/run.cjs` 106/106. Les nouvelles assertions couvrent :
- désarmer sur un écran laisse la carte de l'autre ;
- le réordonnancement par portée ;
- une seconde sortie portrait sur son propre espace ;
- le curseur qui focalise ;
- une carte locale visible dans son seul Deck ;
- la main commune visible sur les deux ;
- Super+n vers l'espace de l'autre sortie, qui la focalise ;
- le changement de forme ;
- « aucun », qui laisse une seule sortie.

La QA existante passe telle quelle avec la seconde sortie présente.

### Tour 7 — traverser d'un écran à l'autre (étape 2), la Bar au survol

**Étape 2, faite.** Ce que le pointeur porte passe sur l'autre sortie, et toutes les cibles y deviennent celles de cette sortie (son Deck, ses tuiles, sa Bar). Les coordonnées changent de repère, puisque chaque sortie compte depuis son propre coin.
- **Une carte saisie** traverse, qu'elle vienne du Deck, de l'AppStack ou d'une fenêtre tenue comme carte. Lâchée sur le bureau de l'autre sortie, elle lance l'application sur son espace.
- **Une carte locale lâchée dans le Deck de l'autre sortie** y devient locale et quitte l'écran d'origine (J10). Une carte commune ne fait qu'y prendre sa place.
- **Une fenêtre déplacée** (Super+glisser) rejoint l'espace que montre l'autre sortie, avec la remise en mosaïque en direct. Échap ou clic droit la ramène chez elle, et chaque disposition traversée est rétablie à l'identique.
- **Ce qui reste sur sa sortie :** un appui pas encore saisi, un réordonnancement dans un Deck, un redimensionnement.

**La Bar affichée au survol, par défaut (BAR-03A, comme le livre le shell).**
- Elle se cache en ne laissant que le cadre, et sort quand le curseur atteint son bord. Le capteur est la bande du cadre tant qu'elle est cachée, puis la Bar elle-même une fois sortie.
- Elle passe par-dessus les fenêtres, sauf si le réglage « Sortie, elle réserve sa place » est actif. Dans ce cas, la mosaïque réserve sa place d'un coup, à la sortie.
- Elle reste sortie tant qu'un de ses popovers, les Réglages, le clavier ou une carte tirée vers un espace la retient.
- Elle repart après `barHideMs` (450 ms).
- Chaque sortie a sa propre Bar. Les réglages sont dans l'inspecteur, section Cadre.

Parité avec le shell : relevé et plan dans `decklabv2-parite-gnosix.md`.

Vérification : `node --test` 91/91, `qa/run.cjs` 115/115.

### Tour 8 — les panneaux des modules dans une enveloppe, la cache réparée

**Panneaux des modules : une enveloppe (B, choix de l'opérateur, par défaut).**
- Une seule surface sort de la Bar. Ses onglets nomment les modules qu'elle porte : Session, Espaces, Tableau, Utilitaires, Notifs.
- Survoler un autre module, ou un onglet, la fait glisser et se redimensionner vers lui. Elle ne se referme pas, et c'est le même ressort que le panneau du Deck.
- Les panneaux s'ouvrent au survol par défaut, après 180 ms d'attente. Une carte saisie n'en ouvre jamais.

Réglages (inspecteur › Cadre) :
- « Panneaux des modules » : une enveloppe, ou un par module (A, le shell aujourd'hui, où chaque panneau sort à neuf) ;
- « Ouvrir un panneau » : au survol, ou au clic ;
- l'attente au survol.

Le rail de tuiles (C) viendra dans une tranche à part.

**La cache (retour de l'opérateur : « mauvais rendu de la matière et artefact visuel sur la cache »).** Deux défauts sont corrigés.
- *La lèvre de la poche coupait les cartes.* Au tour 5, je l'avais mise au-dessus de toutes les cartes, et la vague du Deck grossissait aussi les cartes pliées. Leur moitié haute passait donc sous la barre claire de la lèvre, et la carte survolée était coupée en deux. Désormais, les cartes pliées ne grossissent plus : elles restent dans leur poche, à demi enfoncées. La carte survolée sort de la poche et passe devant la lèvre.
- *Une carte sortie de la poche dépassait de la matière.* La matière ne suivait que le fond de la poche. Elle enveloppe maintenant aussi la carte sortie : une seule forme, rien ne dépasse, et le contrôle « marge matière ≥ m » le vérifie.

Défaut annexe corrigé : repasser la Bar sur « toujours » laissait son décalage de survol, et la Bar restait cachée.

Vérification : `node --test` 91/91, `qa/run.cjs` 121/121.

### Tour 9 — les Réglages à la structure du shell

Les Réglages reprennent les catégories et les pages du shell, dans son ordre (`settings_pages.rs` : `PageId`, `Category`) :
- **Apparence :** Apparence, Fond d'écran et style ;
- **Connectivité :** Réseau, Bluetooth ;
- **Système :** Affichage, Audio, Alimentation, Mises à jour, Langue, Verrouillage, Applications, Notifications ;
- **Shell :** Bar, Deck, Surfaces, Comportement, Dictée, Extensions, Avancé ;
- **À propos.**

Les pages propres au labo (Fenêtres/Hyprland, Mouvements, Contrôles) sont rangées dans Shell et marquées « labo » : ce sont des propositions.

Ce que chaque page simule :
- **Affichage** dessine les sorties à l'échelle, telles que le labo les place, et règle le second écran. Il rappelle que le shell désigne une sortie par sa description (DISPLAY-02).
- **Bar** réunit le bord, l'épaisseur, l'affichage au survol, la réservation de place, les panneaux (enveloppe ou un par module), l'ouverture au survol ou au clic, le coin et le cube.
- **Réseau, Bluetooth, Audio et Notifications** pilotent l'état de la session (Wi-Fi, BT, volume, muet, ne pas déranger), et la Bar suit.
- **Verrouillage** verrouille tout de suite.
- **Applications** reprend la liste des applications masquées de l'AppStack.
- **Comportement** reprend le geste des cartes et le focus.
- **Avancé** reprend le cadre et la matière.

Une page que le labo ne simule pas encore dit « en construction » et nomme ce qu'elle attend, comme le fait le shell (D02).

Vérification : `node --test` 91/91, `qa/run.cjs` 124/124 (les 5 catégories et les 23 pages visitées, Affichage avec les deux sorties, les contrôles en direct dont l'i18n).

### Tour 10 — la cache à la taille de la main, la fenêtre en carte sans modificateur (2026-12-09)

Retours de l'opérateur : « la cache dessine des cartes plus petites que la main ? je veux pas vraiment » et « click&hold + grab une fenêtre depuis le bureau ; une fois devenu une carte, clic droit pour la mettre en cache ».

**La cache.** Les cartes pliées gardaient la moitié de leur hauteur (le bas enfoncé dans la poche, J3/J8). Elles prennent maintenant la taille de la main : mesuré en unités non mises à l'échelle, 48 × 67 px pour une carte de la main comme pour une carte pliée (avant : 48 × 39). La lèvre de la poche est retirée pour les formes `pile`, `row` et `spines` — elle traverserait les faces ; seule la `sleeve` la garde, comme devant d'enveloppe. Le survol soulève la carte d'un huitième de hauteur au lieu de la sortir à moitié. La poche reste la cible de dépôt.

**La fenêtre en carte, sans modificateur.** Un appui maintenu sur une fenêtre remplit l'anneau puis la transforme en carte en main, comme le faisait Super+maintien : le maintien simple fonctionne désormais aussi (`win-hold` avec `plain: true`). Bouger avant la fin de l'anneau annule la saisie et ne déplace pas la fenêtre : le déplacement reste sur Super+glisser. Mesuré : anneau affiché à 300 ms, `gesture.phase = 'grabbed'` à 650 ms, `source.pile = 'desktop'`, `fromWindow = true`.

**Clic droit pour ranger.** Une fois la fenêtre devenue carte, un clic droit la dépose dans la cache sans viser le Deck. Chromium n'émet pas de `pointerdown` pour le second bouton pendant un maintien : l'action est donc branchée sur `contextmenu` (le `pointerdown` reste en garde). Mesuré après le clic droit : geste terminé, fenêtre sur l'espace `stash`, carte pliée présente dans le Deck.

Vérification : `node --test` 93/93, `qa/run.cjs` 126/126 (taille des cartes de cache, maintien simple, clic droit).
