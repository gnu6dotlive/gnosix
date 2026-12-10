# Revue v3 — 01 · Code (decklabv2/src)

Cette revue de correction, de niveau moyen, porte sur tout `docs/prototypes/decklabv2/src` : la logique pure (`wm.js`, `motion.js`, `cards.js`, `focus.js`, `springs.js`) et l'interface (`src/ui`). Les défauts 1 et 3 ont été **reproduits dans node**. Les autres viennent de la lecture du code.

| # | Gravité | Où | Défaut | Scénario | Pour la v3 |
|---|---|---|---|---|---|
| 1 | 🔴 | `wm.js:656` `toggleGroup` | **L'onglet se fige.** La boucle `while (wm.groups[gid]) nextGroup++` ne reconstruit jamais `gid` (c'est un `const`). | Grouper une fenêtre (g1), recharger la page (le compteur repart à 1), grouper une autre fenêtre : boucle infinie. | Des identifiants frais, garantis par l'état restauré, sans compteur de module. |
| 2 | 🔴 | `wm.js` `importLayout` → `resetIds` | Le compteur de groupes repart à 1 après import, et un nouveau groupe peut écraser g1. | Deux groupes sauvés, rechargement, nouveau groupe : g1 est écrasé. | idem |
| 3 | 🟡 | `wm.js` `exportLayout` | Ni `stashedFrom` ni l'ordre `wm.stash` ne sont sauvés. Après un rechargement, « ressortir sur l'espace d'origine » disparaît et l'ordre de la cache est perdu. | Ranger depuis l'espace 3, recharger : plus d'action « ressortir sur 3 ». | La mémoire de disposition est un instantané complet du modèle, avec un aller-retour testé sur tout l'état. |
| 4 | 🟡 | `motion.js:144/147` | `held.card → desktop.window` est déclaré deux fois. Le retournement (flipY) écrase le pliage : une fenêtre tenue que l'on lâche dans le vide se retourne au lieu de se replier. | Super+maintien, puis lâcher dans le vide. | Le registre refuse un doublon au lieu de remplacer en silence. |
| 5 | 🟡 | `10b-outputs.js` `carryTo` | Le vol de saisie reste sur la première sortie et lit le `held` global, qui a changé. Il part vers (0,0), et la carte peut rester cachée sur l'autre sortie. | Super+maintien, puis traverser pendant le vol (moins de 460 ms). | Pas d'état global échangé : chaque vol tient ses références (topologie par sortie). |
| 6 | 🟡 | `07c-motion.js` `play` | Une reprise garde la position mais remet la bascule à 0° et revient à la face de départ. On voit un saut de face, ce que les contrats interdisent. | Ressortir une carte, puis la replier à 70 % du vol. | La reprise conserve l'angle et la face (continuité de bout en bout). |
| 7 | 🟡 | `wm.js` `importLayout` | Le focus de repli est `ids[0]`, même pour une fenêtre rangée ou cachée. | Recharger avec un focus nul et w1 rangée : les actions visent la fenêtre pliée. | Une seule règle de focus de repli. |
| 8 | 🟢 | `07d-winhold.js:66` | Le rectangle de départ est centré sur la taille non mise à l'échelle : la carte saute quand l'échelle n'est pas 1. | Échap avec une carte à l'échelle 0,8 au-dessus d'une cible. | La géométrie vient du rectangle dessiné, pas d'un recalcul. |
| 9 | 🟢 (existant) | `wm.js` `importLayout` | Un groupe absent de `groups` plante le chargement. | Sauvegarde ancienne ou modifiée à la main. | Un instantané validé par schéma : ce qui est invalide est refusé, pas appliqué à moitié. |
| 10 | 🟢 | `06-actions.js:67` | `movetoworkspace special:stash` (sans `silent`) laisse le clavier sur la fenêtre pliée. | Raccourci utilisateur. | Une seule règle de focus clavier après un rangement. |

## Lecture transversale

Huit défauts sur dix ont la même racine : **un état mutable partagé et réinitialisé à la main** (compteurs de module, globales échangées par `useOutput`, `held` global, reprise de vol recalculée). Les deux autres viennent d'un registre qui remplace en silence et d'une sauvegarde incomplète. La v3 doit avoir :
- un modèle explicite par sortie, et non des globales échangées ;
- des identifiants dérivés de l'état ;
- des instantanés complets, validés par schéma, avec un test d'aller-retour ;
- des registres qui refusent les doublons.

## Correctifs en v2 ?

Les défauts 1 et 2 (onglet figé) touchent la v2 telle que l'opérateur l'utilise aujourd'hui. Les corriger dans la v2 coûte une ligne chacun. Le reste est absorbé par la conception de la v3.
