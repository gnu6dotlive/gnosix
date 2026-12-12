# Parité v2 → v3 : le design de la v2, réglage par réglage

**Date :** 2026-12-11. Remplace la version du 2026-12-09, qui comparait les deux suites de QA.

**Mandat (`Q-31`).** La v3 est une v2 meilleure : tout le design de la v2 y revient. Chaque choix de la
v2 est un réglage. Les apports de la v3 restent comme garde-fous et ne retirent jamais rien.

**Source de vérité.** La v2 figée (`decklabv2/src/ui/00-core.js`, ses défauts `P`, et
`04-panels.js`, ses pages). La colonne « QA » nomme le contrôle v3 qui exécute le comportement
(`qa/run.cjs`, section « port campaign » sauf mention).

Légende : ✅ porté · ⇄ divergence écrite (une décision la nomme).

## Apparence et matière

| Choix de la v2 | Réglage v3 (défaut) | État | QA |
|---|---|---|---|
| Teinte graphite, sarcelle, ivoire | « Teinte » : Graphite, Ardoise produit, Ivoire (Graphite) | ✅ l'ivoire est un thème clair entier, tous les jetons, chaque paire de contraste testée (`Q-34`) | P1, P9 ; `tests/a11y.test.js` |
| Opacité, flou, lumière du bord | « Opacité », « Flou du fond », « Lumière du bord » | ✅ | P1 |
| Fond d'écran, faces des fenêtres | le fond de la v2 et une face par application | ✅ | P1 |
| Marge, lissage, congé (`margin`, `smooth`, `shoulder`) | Avancé › « Marge autour des cartes », « Arrondi », « Congé », gardés | ✅ dans les plages que les contrôles vivants tiennent (garde-fou) | P15 |
| Retrait des cartes (`pad`) | Avancé › « Retrait des cartes du bord » (10 px) | ✅ | P15 |
| Cadre et arrondi du trou | Avancé › « Épaisseur du cadre », « Arrondi du cadre » | ✅ | P5, P15 |

## Bar

| Choix de la v2 | Réglage v3 (défaut) | État | QA |
|---|---|---|---|
| Épaisseur, apparition au survol, réserver | « Épaisseur de la Bar », « La Bar », « Réserver sa place » | ✅ | P1 ; Bar |
| Une enveloppe (B) ou un panneau par module (A) | « Panneaux des modules » (Une enveloppe) | ✅ A sort à neuf ; B glisse, et une fois ouverte se déplace au survol même au clic | P14 |
| Au survol ou au clic, délai | « Ouvrir un panneau », « Délai » | ✅ | Bar |
| Glissement de l'enveloppe | « Glissement du panneau » (140 ms, 0 = coupe) | ✅ cadre qui glisse, contenu sur une bande (`Q-32`) | P7 |
| Collage au coin | « Panneaux collés au coin », « Distance de collage » | ✅ (`Q-29`) | 9d |
| Cube Gnosix animé | « Animation du cube » : couvercle, rotation, aucune (couvercle) | ✅ cube dessiné, exception écrite à Tabler (`Q-35`) | P10 |
| Tray (Discord, Spotify) | une icône par app de tray qui tourne (Discussion, Musique), son menu : afficher, muet ou lecture, quitter | ✅ | P11 |
| OSD du volume | la molette sur le module d'état, le niveau 1,3 s | ✅ (`role="status"`) | P11 |
| Réglages rapides : Wi-Fi, Bluetooth, Ne pas déranger, muet, volume, luminosité, batterie | le panneau d'état | ✅ | P11 |
| Musique dans l'horloge | la rangée média du panneau Agenda | ✅ | P11 |

## Deck

| Choix de la v2 | Réglage v3 (défaut) | État | QA |
|---|---|---|---|
| Bord, masqué jusqu'au bord, réserver | « Bord du Deck », « Masqué jusqu'au bord », « Réserver sa place » | ✅ | P1, P6 |
| Forme, face, taille des cartes | « Forme des cartes », « Face des cartes », « Taille des cartes » | ✅ (8v) | 8v |
| Rangée ou éventail, arc, rotation, élévation | « Composition de la main » et ses trois réglages | ✅ (8v) | 8v |
| Grossissement, portée, tempo | « Grossissement au survol », « Portée de la vague », « Tempo » | ✅ | P2 |
| Nom au survol (`tab`, 26 px) | « Nom au survol », « Hauteur du nom » ; Surfaces › « Nom au survol » (En sortant) | ✅ une languette de la matière, cachée des aides techniques | P12 |
| Modules : jetons, cartes, bouton + menu, selon la place | « Forme des modules » (Jetons), « Taille des jetons », « Jetons serrés au repos », « Seuil du menu » | ✅ (`Q-33`) ; garde-fou : jamais sous la cible minimale, les modules du menu sortent du parcours clavier | P8 |
| Cache : paquet, pile par app, pochette, tranches, rangée | « Forme de la cache », « Piles au plus », « S'ouvre au survol », « Pastille du nombre » | ✅ (`Q-15`, `Q-36`) ; une pile reste une cible avec sa fiche | 8q, P13 |
| Groupes | « Entre les groupes » : un espace ou un sillon, jamais un trait | ✅ (`Q-10`) | 8l |

## Comportement, surfaces, mouvements

| Choix de la v2 | Réglage v3 (défaut) | État | QA |
|---|---|---|---|
| Appui, tolérance, sortie du Deck, inclinaison, vols, retournement | Comportement › « Les cartes » | ✅ | P3, P5 |
| Tenue d'une fenêtre (`winHoldMs`) | Comportement › « Les fenêtres » | ✅ | P3 |
| Le curseur d'abord, reprise, champ rempli | Comportement › « Le curseur » | ✅ (7k, 8w, 8y) | focus au pointeur |
| Cadre de focus sur le shell, flèches vers la Bar et le Deck | Comportement › « Le clavier » | ✅ (`Q-35`) ; garde-fou : sans anneau, la sélection garde sa matière | P10 |
| Politiques des surfaces et délai | Surfaces › AppStack, Réglages, Fiches, Nom au survol, « Délai d'inactivité » | ✅ | P4 |
| Contrats de mouvement | Mouvements : durée, trajet, bascule, rétablir | ✅ | P2 |

## Fenêtres, écrans, labo

| Choix de la v2 | Réglage v3 (défaut) | État | QA |
|---|---|---|---|
| Bordure active en dégradé, angle, inactive | Fenêtres › « Cadre de focus » | ✅ et `col.active_border` dans `hyprland.conf` | P5 |
| Options et règles Hyprland | Fenêtres | ✅ (8f, 8g) | règles |
| Second écran | Affichage | ⇄ un écran au démarrage (`Q-05`), la forme change sur place (`Q-23`) | 8z |
| Contrôles, macros, jokers, reçus | Contrôles | ✅ (8g, 8o, 8u, 9b) | raccourcis |
| Inspecteur, préréglages, tracés, modificateur | barre latérale, Labo | ✅ (8s, 9a) | 8s, 9a |
| Langue | Langue | ✅ (8b) | langue |
| Défausse (anneau à la saisie) | — | ⇄ non portée : remplacée par I7 de l'opérateur (`Q-37`) | — |

## Garde-fous de la v3

Ils s'ajoutent à la v2 et n'en retirent rien :

- une seule forme de matière ;
- des contrôles vivants (contour, marge, cibles minimales, contenu contenu) ;
- l'accessibilité par régions, avec des noms composés ;
- aucun fondu ;
- l'anneau de focus en ombre intérieure ;
- aucun liseré (`Q-26`) ;
- les couleurs des seuls jetons.

## Décisions prises (2026-12-09)

- **Clic gauche d'une carte = son action principale** (ouvrir/rejoindre). Le clic droit ouvre la fiche,
  Maj+F10 au clavier. Appliqué en 7j.
- **Le curseur d'abord, réglable.** Le pointeur donne le clavier (fenêtres, cartes, modules, surfaces) et
  une touche l'épingle. La reprise se règle (`mouseRefocus`, 8 px) et la portée peut se limiter aux
  fenêtres. Appliqué en 7k.
- **Les cartes-modules du Deck** : AppStack et Réglages dans la rangée, clic pour ouvrir. Ctrl+Espace
  reste un raccourci. Appliqué en 7j.
