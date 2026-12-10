# Revue v3 — 02 · Critique de design (decklabv2)

Cette critique porte sur des captures du labo : decklabv2 en 1920×1080, sur un seul écran, avec la Bar toujours affichée. Elle relève ce que la v3 doit corriger ou garder.

États capturés :
- le bureau ;
- le survol d'une carte ;
- la fiche d'une carte ;
- l'AppStack ;
- les Réglages, page Bar ;
- l'enveloppe des modules de la Bar.

Priorités : 🔴 bloquant pour la v3 · 🟡 à corriger dans la refonte · 🟢 finition.

## Impression d'ensemble

Le labo a une identité forte : le jeu de cartes, une matière unique sombre, et des surfaces qui sortent de la Bar et du Deck. Le principal chantier est le contrat entre la **forme** et le **contenu**. Le contenu déborde de la forme qui est censée le porter, et le contour de la matière fait des marches. Les deux relèvent de la topologie, que la v3 rend obligatoire.

## Utilisabilité

| Constat | Gravité | Proposition |
|---|---|---|
| **Le contenu déborde de sa surface.** Réglages › Bar : les segments sont coupés à droite (« au survol d… », « une envel… », « Gauche »), et deux lignes n'affichent pas leur contrôle (« Ouvrir un panneau », « Popovers collés au coin »). L'AppStack coupe la dernière colonne (« Disc… ») et l'indice `Super`. L'enveloppe de la Bar coupe l'onglet « Notifs ». | 🔴 | La surface prend la taille que son contenu mesure, et non une taille fixe écrite à la main (`surfaceSize`). Elle reste bornée par la zone sûre de la sortie. Au-delà, le contenu passe en colonnes ou défile, mais n'est jamais coupé. Un contrôle QA vérifie qu'aucun nœud ne sort de sa forme. |
| **Le contour fait des marches.** Au survol, la matière monte autour de la carte survolée, mais la première carte reste dans un palier plus bas, avec une encoche à gauche. C'est le défaut ouvert du shell (« contour irrégulier à côté de la première carte »). | 🔴 | Un profil continu calculé par le moteur de topologie : enveloppe lissée avec un rayon minimal de courbure, sans palier de moins d'un congé, et des congés de même rayon partout. Un contrôle mesure la courbure. |
| **La cache en paquet est illisible au repos.** Les tranches colorées se chevauchent, et la pastille du nombre est coupée par le bord de la carte. | 🟡 | Au repos, montrer l'icône de l'application du dessus et le nombre dans la forme, et non à cheval sur le bord. Dans la v3, la cache est une entité contenue par la poche, qui ne déborde pas. |
| **Les jetons des modules se chevauchent** (quatre disques de 24 px). Les icônes sont minuscules et les cibles serrées. | 🟡 | Un pas minimal entre les jetons, et une cible de 32 px au moins (c'est la zone sûre de chaque jeton). Le jeton s'étale au survol comme aujourd'hui, mais part d'un état sans chevauchement. |
| **Les lignes de la fiche ont une hauteur variable.** « Nouvelle fenêtre dans l'espace spécial » passe sur deux lignes et son icône s'aligne sur le milieu du bloc. | 🟢 | La fiche mesure sa largeur sur son libellé le plus long, dans des bornes, et les lignes gardent une seule hauteur. Le libellé peut aussi être raccourci (« … dans l'espace spécial » → « Nouvelle, espace spécial »). |
| **Fenêtres sous le Deck.** La bordure active d'une fenêtre passe derrière la bosse du Deck, et la coupure se voit. | 🟢 | C'est le comportement attendu du Deck qui recouvre les fenêtres. On garde, mais la bordure s'arrête sous la matière avec la même marge que les cartes, au lieu d'être tranchée. C'est une question de topologie et de réservations (TOPO-01). |

## Hiérarchie visuelle

- **Ce qui attire l'œil d'abord :** les cartes ivoire du Deck. C'est juste, puisque le jeu est l'objet principal. La bordure dégradée de la fenêtre active vient ensuite.
- **Lecture des Réglages :** le titre de page (« BAR », en petites capitales grises) est plus faible que l'entrée choisie dans la navigation. La page doit avoir un vrai titre (corps 16, graisse 600), et les rangées doivent être groupées par blocs (Affichage de la Bar, Panneaux, Cube).
- **Onglets de l'enveloppe :** l'onglet actif n'est marqué que par un trait. Il gagnerait à prendre la même pastille que l'entrée de navigation active des Réglages : une grammaire pour toute « sélection dans une surface ».

## Cohérence

| Élément | Écart | Proposition |
|---|---|---|
| Sélection | Trois grammaires : trait sous l'onglet (enveloppe), barre gauche plus fond (navigation des Réglages), fond plein (segments). | Une seule : le fond plus le liseré `--primary`. Ce sont les jetons de design de l'audit 01. |
| Rayons | Fiche 18, panneaux 18 à 25, cartes 5 à 8, jetons ronds, segments 7. | Une échelle de rayons nommée (`r.card`, `r.control`, `r.surface` = congé de la matière). |
| Tailles de texte | 10 à 13 px mêlés dans une même surface. | Une échelle (11 / 12.5 / 14 / 16), et rien sous 11 px dans le shell. |
| Indices de raccourci | `Super` en boîte grise dans l'AppStack, `kbd` numérotés dans la session. | Un seul composant `kbd`. |

## Accessibilité

- **Contraste :** les textes atténués (`opacity .62` des onglets, `small` des Réglages, la ligne d'aide de l'AppStack) sont proches de la limite sur le fond graphite. Il faut les mesurer en v3 et viser 4,5:1 pour le texte courant.
- **Cibles :** jetons de 24 px, points des espaces de 8 px, et dans la Bar verticale, icônes d'état de 17 px empilées sans espace. Viser 24 px au minimum, 32 px pour une cible principale.
- **Lisibilité :** le titre de fenêtre pivoté dans la Bar verticale et l'horloge empilée (« 20 / 12 ») tiennent, mais le titre pivoté de 11 px est dur à lire. Il faut le tronquer plus tôt, ou le montrer au survol.

## Ce qui marche

- La fusion de l'enveloppe avec le coin du cadre : l'extrusion est continue, sans congé du côté du coin. C'est le meilleur exemple de matière unique du labo.
- Le panneau des utilitaires : des tuiles claires et un état lisible (« gnu6-lab », « coupé »).
- La fiche qui sort du Deck au-dessus de la carte : une forme qui raconte d'où elle vient.
- Le jeu de cartes (couleur, enseigne, icône) : lisible et propre au produit.

## Priorités pour la v3

1. **Le contenu est contenu par la forme.** La taille d'une surface vient de la mesure de son contenu, et la forme le découpe, sans rideau ni débordement. Ce sont le moteur de topologie et la négociation d'espace.
2. **Un contour régulier.** Le profil est continu, les congés ont le même rayon, et aucune marche ne fait moins d'un congé. Un contrôle de courbure le vérifie.
3. **Une grammaire unique.** Les jetons de design s'appliquent partout : sélection, rayons, échelle de texte, `kbd`, cibles.
