# Stratégie de QA — couches, couverture, angles morts

**Date :** 2026-12-11. **Chiffres de référence (après 9e, en local) :** 232 tests node, QA 1741/1741
sur la graine 7 (1668/1668 sur les trois graines après 9d) ; `tools/ci.sh` les joue d'une commande. Voir `STATUS.md` pour la date et la tête.

## 1. Les couches

| Couche | Ce qu'elle exerce | Où | Coût | Ce qu'elle ne voit pas |
|---|---|---|---|---|
| **Node pur** | scène, tx, wm, topologie, profil, mouvement, a11y, contrôles, notifications, gestes, réglages | `tests/*.test.js` | ~1 s | le DOM, le vrai pointeur, le rendu |
| **QA navigateur** | la page construite : rôles, formes, surfaces, gestes, clavier, langue, mémoire, fuzz | `qa/run.cjs` | quelques minutes | la perception, un autre navigateur, le lecteur d'écran |
| **Contrôles vivants** | régularité du contour, marge, confinement, cibles, contenu coupé | `decklab.checks()` appelé par la QA | plus cher | la sémantique profonde, les noms |
| **Fuzz node** | 3 × 2 000 intentions (main, surfaces, traversées, paint, clavier) | `tests/fuzz.test.js` | ~1 s | le DOM |
| **Fuzz navigateur** | 400 pas d'utilisateur (clics, menus, touches, groupes, redimensionnement, AppStack, notifications, préférences) | `qa/run.cjs` section 8e | quelques secondes | la perception |
| **Suite documentaire** | ids, renvois, JSON, références de code, attribution | `ops/tools/check_ops.py` | < 1 s | la vérité des affirmations |

**Principe.** Une couche basse prouve un contrat borné ; elle ne prouve pas la couche haute. Un test
node vert ne dit rien du rendu ; une QA verte ne dit rien de l'usage par une personne.

## 2. Couverture par capacité

`✅` = au moins un test ou un contrôle exécuté ; `◐` = couvert indirectement ; `—` = non couvert.

| Capacité | Node | QA | Contrôles vivants | Note |
|---|---|---|---|---|
| `CAP-01` forme unique | ✅ `profile.test.js` | ✅ | ✅ régularité, marge | le cœur du labo |
| `CAP-02` mouvement | ✅ `motion.test.js` | ✅ vols | — | pas de vérification perceptuelle |
| `CAP-03` Deck/main/cache | ✅ `tx.test.js`, `deck-layout.test.js` | ✅ | ✅ | |
| `CAP-04` formes de cache | — | — | — | absent de la v3 |
| `CAP-05` lancer une carte | ✅ `drag.test.js` | ✅ | ✅ | chronologie : `DL-008` |
| `CAP-06` fiche | ✅ `a11y.test.js` | ✅ | ✅ cibles | fermeture extérieure : `DL-003` |
| `CAP-07` J10 | ✅ `tx.test.js` | ✅ | — | |
| `CAP-08` AppStack recherche | — | — | — | absent de la v3 |
| `CAP-09` cartes-modules | ◐ | ✅ | ✅ cibles | type `deckmodule` |
| `CAP-10` modules Deck↔Bar | — | — | — | absent de la v3 |
| `CAP-11` Bar au survol |— | ✅ | ✅ rail | fermeture : `DL-002` |
| `CAP-12` enveloppe | — | ✅ | ✅ | onglets : `DL-001` |
| `CAP-13` Réglages | ✅ `settings.test.js` | ✅ | ✅ contenu | |
| `CAP-14` session | — | ✅ | — | le verrou est testé au navigateur |
| `CAP-15` focus au pointeur | — | ✅ | — | conflit : `DL-002` |
| `CAP-16` groupes | ✅ `wm.test.js` | ✅ | ✅ | |
| `CAP-17` bord | ✅ `resize.test.js` | ✅ | ✅ | |
| `CAP-18` options/règles | ✅ `hyprconf.test.js`, `wm-options.test.js` | ✅ | — | |
| `CAP-19` raccourcis | ✅ `controls.test.js` | ✅ | — | macros : `DL-011` |
| `CAP-20` notifications | ✅ `notify.test.js` | ✅ | ✅ toast | règles par app : `DL-012` |
| `CAP-21` deux sorties | ✅ `tx.test.js`, `wm.test.js` | ✅ | ✅ | défaut une sortie : `DL-005` |
| `CAP-22` langues | — | ✅ | — | pas de test node du dictionnaire |
| `CAP-23` mémoire | — | ✅ | — | import vérifié par `scene.test.js` |
| `CAP-24` fuzz | ✅ `fuzz.test.js` | ✅ | ✅ | |
| `CAP-25` accessibilité | ✅ `a11y.test.js` | ✅ | ✅ cibles | pas de lecteur d'écran |
| `CAP-26` habillage | — | — | — | absent de la v3 |
| `CAP-27` une sortie | — | — | — | absent des deux labos |

## 3. Le graphe des modules, et où les tests s'arrêtent

**Modules purs, testés en node :**

```
scene/ids, kinds, schema      ← tests/scene.test.js
tx/tx                         ← tests/tx.test.js, tests/fuzz.test.js
wm/wm                         ← tests/wm.test.js, tests/wm-options.test.js
wm/hyprconf                   ← tests/hyprconf.test.js
topology/profile              ← tests/profile.test.js
topology/rail                 ← tests/rail.test.js
topology/negotiate            ← tests/profile.test.js (fit, colonnes, scroll)
motion/motion                 ← tests/motion.test.js
a11y/a11y                     ← tests/a11y.test.js
render/deck-layout            ← tests/deck-layout.test.js
render/settings (structure)   ← tests/settings.test.js
render/tokens                 ← tests/a11y.test.js (contraste)
gesture/drag                  ← tests/drag.test.js
gesture/resize                ← tests/resize.test.js
controls/controls, sha256     ← tests/controls.test.js
notify/notify                 ← tests/notify.test.js
```

**Modules de rendu, sans test node dédié :**

| Module | Lignes | Ce qui le couvre | Risque |
|---|---|---|---|
| `v3:src/render/main.js` | 1329 | QA navigateur seulement | le plus gros fichier ; les gestes, le focus, les réglages y vivent |
| `v3:src/render/view.js` | 593 | QA + contrôles vivants | projection, mesure, enveloppe, AppStack, panneau |
| `v3:src/render/bar.js` | 106 | QA + `notify.test.js` (rail, toast) | le rendu de l'enveloppe et des panneaux |
| `v3:src/render/seed.js` | 49 | QA (chaque chargement) | la graine n'est pas assertée directement |
| `v3:src/render/flights.js` | 57 | QA (vols) | le runtime des vols |
| `v3:src/render/i18n.js` | 214 | QA langue | pas de test de complétude du dictionnaire |
| `v3:src/icons.js` | 13 | build seulement | une icône inconnue arrête le build |
| `v3:build.py` | — | build seulement | pas de test du HTML produit |

**Conséquence.** Les capacités qui vivent dans `main.js` et `view.js` (focus, fermeture, enveloppe,
AppStack, panneau) ne sont prouvées **que** par la QA navigateur. C'est acceptable pour un labo, pas
pour une bibliothèque. Si le labo doit être porté, extraire d'abord les décisions pures (politiques de
fermeture, focus) dans des modules testables en node.

## 4. Zones sans test, assumées

- **La perception** : pas de comparaison d'images (`Q-18`, limite écrite) ; les captures se regardent.
- **L'arbre d'accessibilité** : une baseline ARIA (`qa/aria/*.yml`, 8t) fixe les rôles et les noms de
  la sortie, d'une fiche, de l'AppStack, des Réglages et de la barre latérale ; aucun lecteur d'écran.
- **Le clavier réel d'un utilisateur** : la QA simule des événements ; les particularités de focus
  (par exemple `:focus-visible` selon le dernier périphérique) ne sont pas toutes couvertes — c'est
  précisément le conflit `DL-002`.
- **Le réseau, le stockage, les permissions** : le labo n'en a pas.
- **Le shell réel** : aucun test du labo ne s'exécute contre Hyprland ou GPUI.

## 5. Contrôles instables connus

| Contrôle | Symptôme | Cause | État |
|---|---|---|---|
| Changement de page = paint | échouait quand la minute tournait | la taille de l'horloge est une entrée de topologie | corrigé en 8h : le journal porte l'id de l'entité et le contrôle ignore l'horloge |
| Total de la QA | 737 ou 736 selon la graine | une ligne de profil de rail manquait quand une Bar était cachée | corrigé en 8t (`DL-016`) : lignes fixes, 1448 sur les trois graines |
| Survol et relevé = paint | échouaient quand la minute tournait, ou juste après l'allumage d'une sortie | la largeur de l'horloge changeait avec ses chiffres ; une sortie allumée mesurait son horloge au tic suivant | corrigé en 8t : chiffres à chasse fixe, horloge mesurée avec la sortie |
| Attentes `waitForTimeout` | peut devenir lent sur une machine chargée | la QA attend des animations de 180–480 ms | à surveiller ; pas d'échec observé |
| Captures | écrites, jamais comparées | `Q-18` : la baseline est l'arbre ARIA, pas les pixels | limite écrite |
| Heure du calendrier / verrou | dépend de la date | locale du jour | testé par présence, pas par valeur exacte |

## 6. Ce qu'il faut ajouter, par priorité

1. **Un test node des politiques de fermeture** (transient/explicit/pinned) quand la 8i les extrait.
2. **Un test de complétude du dictionnaire** : toute clé française rendue doit avoir une entrée, ou
   être listée comme identique ; la QA le fait déjà à l'écran, pas en node.
3. **Un contrôle de cohérence des jetons** : aucune couleur/rayon en dur hors de `tokens.js`.
4. ~~**Une baseline**~~ : l'arbre ARIA en 8t (`Q-18`) ; les pixels restent une limite.
5. ~~**Un total de QA stable**~~ : fait en 8t (lignes fixes).
