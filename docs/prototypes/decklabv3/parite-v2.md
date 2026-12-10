# Parité v2 → v3 — la QA de la v2 comme suite

**Date :** 2026-12-09.

**Sources :** `decklabv2/qa/run.cjs` (100 contrôles, 126 assertions avec les contrôles vivants) et
`decklabv3/qa/run.cjs` (328). La v2 est la référence de comportement ; la v3 est la réécriture.

**Méthode.** Les contrôles de la v2 sont regroupés par comportement, pas rejoués à l'identique : les deux
labos n'ont ni le même DOM ni la même API. La colonne « où » nomme le contrôle v3 qui exécute le
comportement, ou la fonction qui manque. Une ligne se met à jour quand le trou se ferme ; la suite v3
reste la partie exécutable.

Légende : ✅ couvert · ◐ partiel · ✖ absent · ⇄ divergent (une décision est nécessaire).

| Comportement (v2) | v3 | Où |
|---|---|---|
| **Session** : cube, menu fusionné au coin, cinq actions (1–8) | ◐ la tab Session de l'enveloppe rend les cinq actions, mais `envelopeAct` ne traite que `ws.*` et `status.*` : **les boutons ne font rien** ; pas d'état verrouillé | `bar.js:26`, `main.js:567` |
| **Focus au pointeur** : survol, épinglage, `mouse_refocus` (9–18) | ⇄ un seul modèle clavier par régions, pas de focus au survol ni d'option `mouse_refocus` | `a11y/a11y.js` ; décision |
| **Groupes** : Super+G, barre d'onglets, onglet suivant (19–23) | ✖ pas d'interface ; le wm a `toggleGroup`, `changeGroupActive`, `moveIntoGroup` | `wm/wm.js` |
| **Redimensionnement au bord** (24–25) | ✖ pas de bord redimensionnable | — |
| **Déplacement de fenêtre** : aperçu exact, annulation (26, 79–82) | ✅ 7e : Alt+glisser (le Super du labo), reflow direct, Échap/clic droit rendent tout | QA · traversée de fenêtre |
| **Options et règles** : bloc signé, flottante, épinglée, règle (27–30) | ◐ la page Fenêtres règle le wm ; pas de règles d'application ni d'export des options | `settings.js` page `windows` |
| **Deck et cache** : plier, poche, sortir, dessiner (31–39, 72, 95–97) | ✅ la pile, les vols, la fiche de cache, la carte pleine taille ; ◐ les formes de cache de la v2 (`perApp`, `sleeve`, `spines`, `row`) n'existent pas | QA · cache ; 7f |
| **Modes de carte** : rejoindre / lancer (40–41) | ◐ la fiche offre Ouvrir/Nouvelle fenêtre ; pas de mode par carte | `main.js` `act` |
| **Fiches** : clic droit, un menu à la fois, Échap, focus (42–48, 75–78, 83–85) | ✅ clic gauche et **clic droit** (7i), Échap, focus rendu ; ◐ `closeOnGrab` et « l'AppStack reste ouvert » ne sont pas repris | QA · fiche ; 7i |
| **J10** : armer ici, désarmer dans la portée, ordre commun (49–55) | ✅ 7g : `hand.arm` / `hand.disarm`, portées commune et locale, ordre commun suivi | QA · AppStack |
| **Deux sorties** : sortie portrait, focus au pointeur, J10 par sortie, traversées (56–63, 73–74) | ✅ ; ◐ la page Affichage dessine les sorties mais n'a pas le choix « aucune » (v2 : « off leaves one output ») | QA · deux sorties, 7d–7e |
| **Bar au survol** : cacher, sortir, réserver (43–46, 64–69) | ✅ | QA · Bar |
| **Enveloppe** : onglets, panneaux, clavier (47–49, 53–60) | ✅ ; ◐ les actions de session (voir ligne 1) | QA · enveloppe |
| **Réglages** : 5 catégories, 23 pages, contrôles en direct (70–71, 73, 83–85) | ✅ les 23 pages sont visitées, contenues et titrées ; les pages non simulées disent ce qu'elles attendent | QA · Réglages |
| **Fenêtre tenue en carte** : anneau, repli, cache, annulation (88–93) | ✅ 7f | QA · fenêtre en carte |
| **Fuzz** : 400 intentions au hasard (86) | ✖ pas de fuzz dans la v3 | — |
| **Rechargement** : disposition conservée (87) | ✅ 7h : `localStorage`, `importLayout` vérifié entier, cache recalculée | QA · mémoire |
| **Langue** fr/en (98–99) | ✖ la v3 n'est qu'en français ; la page Langue est « en construction » | `settings.js` page `lang` |
| **Toasts** : armer, désarmer, quitter (v2) | ✖ la v3 arme et désarme sans notification | — |

## Ce qui est déjà couvert

La matière et la forme unique, les vols par contrat, la cache, l'enveloppe de la Bar, les 23 pages des
Réglages, deux sorties et leurs traversées (cartes et fenêtres), J10 et l'AppStack, la fenêtre tenue en
carte, le clic droit des fiches, la mémoire de disposition, l'accessibilité par régions et le budget de
forme. La suite v3 les exécute à chaque passage.

## Trous, par ordre de gêne

1. **Les actions de session ne font rien** : cinq boutons visibles, aucun effet — c'est un défaut, pas
   un manque de parité. Verrouiller, veille, fermer, redémarrer, éteindre demandent un état de session
   simulé (au minimum un voile de verrouillage et une remise à zéro).
2. **La langue** : la v3 n'est qu'en français. C'est le plus gros écart avec le shell, et il traverse
   toutes les surfaces.
3. **Groupes, redimensionnement, règles** : le wm sait les faire, aucune interface ne les expose.
4. **Le fuzz** : 400 intentions au hasard gardent les tuiles, le focus et le clavier valides ; la v3 n'a
   pas cet harnais.
5. **Formes de cache, recherche de l'AppStack, toasts** : du confort, pas des blocages.

## Décisions à prendre

- **Le clic gauche d'une carte** : la v2 lance/rejoint, la v3 ouvre la fiche (le clic droit aussi, depuis
  7i). Faut-il garder la fiche au clic gauche, ou revenir au modèle v2 (clic gauche lance, clic droit fiche) ?
- **Le focus au pointeur** : la v3 a un modèle clavier unique ; la v2 laisse le curseur prendre le focus.
  Le shell tranchera ; le labo doit montrer une seule règle.
