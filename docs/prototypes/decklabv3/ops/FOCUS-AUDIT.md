# Audit du focus et de la fermeture

**Date :** 2026-12-10. **Périmètre :** decklabv3 (actif) et decklabv2 (référence gelée).
**Méthode :** lecture du code (`v3:src/a11y/a11y.js:18`, `v3:src/render/main.js:258`,
`v3:src/render/view.js:333`, `v3:src/render/main.js:409`) et scénarios sans tête, avec l'élément actif
relevé après chaque pas. Les scénarios sont reproductibles avec `qa/run.cjs` et les sondes décrites
dans `DEVOPS.md`.

## Le modèle actuel, en une page

1. **Une pile de surfaces par sortie** (`surfaceStack`, `v3:src/a11y/a11y.js:18`) : l'ordre est
   `openedAt`, le dernier ouvert est au sommet.
2. **Échap** ferme le sommet et rend le focus à `returnTo` ou `attachedTo`
   (`v3:src/a11y/a11y.js:71`).
3. **Le clic** ne traite que `[data-entity]` (`v3:src/render/main.js:340`) : un clic hors surface ne
   ferme rien.
4. **Le survol** : la Bar se révèle près du rail, et une enveloppe ouverte au survol (ou par clic)
   doit se fermer `barHideMs` après le départ du pointeur (`v3:src/render/view.js:351` à
   `v3:src/render/view.js:354`).
5. **Le focus au pointeur** (7k) donne le clavier à l'élément survolé (`v3:src/render/main.js:409`) ;
   une touche l'épingle. C'est un second propriétaire du focus, à côté du focus clavier.
6. **Le verrou** rend le bureau `inert` ; Entrée, Échap ou le bouton déverrouillent
   (`v3:src/render/main.js:182`).

## Matrice surface × déclencheur

`OBSERVÉ` = reproduit ici. `CIBLE` = ce que le modèle devrait faire, à décider (`Q-02`, `Q-03`).
`n/a` = le déclencheur n'a pas de sens pour cette surface.

| Surface | Clic extérieur | Échap | Perte du survol | Ouverture d'une autre | Changement de sortie |
|---|---|---|---|---|---|
| **Fiche de carte** (`sheet`) | OBSERVÉ : reste | OBSERVÉ : ferme, focus à la carte | n/a | OBSERVÉ : une autre fiche remplace la première (une par sortie) | OBSERVÉ : reste sur sa sortie |
| **Enveloppe ouverte au survol** | OBSERVÉ : reste si le focus au pointeur est sur le module ; se ferme après `barHideMs` si le clic a déplacé le focus hors de la Bar | OBSERVÉ : ferme, focus au module | **OBSERVÉ : ne ferme pas** (DL-002) | OBSERVÉ : coexiste avec le panneau Réglages | OBSERVÉ : reste sur sa sortie |
| **Enveloppe ouverte par clic / Super+N** | OBSERVÉ : reste | OBSERVÉ : ferme, focus au module | OBSERVÉ : reste (focus sur le module) | OBSERVÉ : coexiste | OBSERVÉ : reste |
| **AppStack** | OBSERVÉ : reste | OBSERVÉ : ferme, focus au Deck | n/a | OBSERVÉ : coexiste avec le panneau et l'enveloppe | OBSERVÉ : reste ; le clavier peut passer à l'autre sortie sans fermer |
| **Panneau Réglages** | OBSERVÉ : reste | OBSERVÉ : ferme, focus à la carte | n/a | OBSERVÉ : coexiste | OBSERVÉ : reste |
| **Toast** | OBSERVÉ : un clic ouvre le centre ; un clic ailleurs ne le ferme pas (minuteur) | OBSERVÉ : hors pile, Échap ne le ferme pas | OBSERVÉ : le pointeur posé le retient | OBSERVÉ : le centre s'ouvre | OBSERVÉ : il vit sur sa sortie |
| **Écran de verrouillage** | OBSERVÉ : le bureau est `inert`, rien ne passe | OBSERVÉ : déverrouille | n/a | n/a | n/a |

### Ce que la matrice révèle

- **Un seul vrai bogue de fermeture** : l'enveloppe ouverte au survol qui ne se ferme pas parce que le
  focus au pointeur est traité comme un focus clavier (`DL-002`).
- **Un choix, pas un oubli** : l'AppStack et le panneau Réglages ne ferment pas au clic extérieur. La
  v2 le fait exprès (`pol_appstack`, `pol_controls`, `pol_settings` = `persist`,
  `v2:src/ui/00-core.js:53`) ; la v3 n'a simplement aucune politique. Le shell, lui, ferme le panneau
  du Deck sur un clic extérieur (`shell:docs/status/STATUS.md:26`).
- **Une coexistence non décidée** : l'AppStack, le panneau et l'enveloppe peuvent être ouverts
  ensemble. Le shell a **un** panneau de Deck dont le contenu change (DECK-PANEL-01), pas trois
  surfaces superposées.
- **Un conflit de sortie** : le clavier suit le pointeur (`pointerenter` met `kbOut` à la sortie,
  `v3:src/render/main.js:175`). Observer : AppStack ouvert sur `main`, pointeur sur `side`, Échap ne
  ferme rien, car Échap s'applique à la pile de `side`. C'est une conséquence directe du « curseur
  d'abord » (7k), et elle n'est pas traitée.

## Les conflits, nommés

| # | Conflit | Preuve | Effet | Résolution proposée |
|---|---|---|---|---|
| C1 | 7b « seul un focus clavier retient la Bar » contre 7k « le pointeur donne le clavier » | `v3:src/render/view.js:336` et `v3:src/render/main.js:409` ; observé `fv:true` après le départ du pointeur | l'enveloppe au survol ne se ferme jamais | suivre `focusBy` (`'kb'` / `'ptr'`), pas `:focus-visible` ; un focus donné par le pointeur ne retient pas la Bar |
| C2 | Le clic extérieur ne ferme rien, alors que le shell ferme le panneau du Deck | `v3:src/render/main.js:340` ; `shell:docs/status/STATUS.md:26` | les surfaces s'empilent et masquent le bureau | une politique par surface, appliquée sur `pointerdown`, avec le clic qui fait aussi son travail (ou qui est consommé sur un élément du shell) |
| C3 | Trois surfaces de Deck coexistent, le shell n'en a qu'une | observé AppStack + panneau + enveloppe ; `v3:src/render/main.js:918`, `v3:src/render/main.js:942` | l'écran se couvre, l'ordre d'Échap devient arbitraire | décider : un panneau de Deck qui change de contenu (comme DECK-PANEL-01), ou des surfaces séparées avec une politique explicite |
| C4 | Le clavier suit le pointeur, même quand une surface a le focus | observé `keyboard().output` passe à `side` ; Échap sans effet | Échap agit sur la mauvaise sortie | tant qu'une surface a le focus, garder la sortie de cette surface ; le pointeur peut survoler l'autre sans voler le clavier |
| C5 | Le toast n'est pas dans la pile d'Échap | `v3:src/scene/kinds.js:19` (région `notice`) | on ne peut pas le fermer au clavier | assumé : le centre (onglet Notifications) est la surface clavier ; le toast est une annonce |
| C6 | Le focus au pointeur suspend les vols, mais pas les fermetures | `v3:src/render/main.js:412` | pendant un geste, une surface peut se fermer sous la main | une seule règle : pas de changement de surface pendant un geste |

## Modèle cible (règles écrites, testables)

1. **Un seul propriétaire du focus.** `focusBy` vaut `'ptr'` ou `'kb'`. La Bar, l'enveloppe et les
   surfaces ne se retiennent que si `focusBy === 'kb'`. `:focus-visible` n'est plus une autorité ; il
   reste un style.
2. **Une politique par surface, déclarée dans le modèle, pas dans le gestionnaire de clic.**
   - `transient` : fiche, enveloppe ouverte au survol, toast. Fermeture au clic extérieur, à Échap,
     et (pour l'enveloppe) après `barHideMs`.
   - `explicit` : AppStack, panneau Réglages, enveloppe ouverte par clic ou raccourci. Fermeture au
     clic extérieur et à Échap ; jamais à la perte du survol.
   - `pinned` : une surface tenue par l'utilisateur (le centre ouvert exprès, `held`). Échap ferme,
     le clic extérieur ne ferme pas tant qu'elle est tenue.
3. **Un clic extérieur ferme le sommet de la pile** de la sortie sous le pointeur, et le clic fait son
   travail. Sur un élément du shell (une carte, un module), le clic ferme **et** agit ; sur le bureau,
   il ferme seulement. C'est la séquence hybride de la v2 (`v2:src/ui/03-surfaces.js:167`).
4. **Échap ferme le sommet de la pile de la sortie qui a le clavier**, pas celle du pointeur. Le focus
   revient à `returnTo` ou `attachedTo`, et la sortie du focus redevient la sortie clavier.
5. **Un panneau de Deck, ou une règle explicite.** Si le shell doit être imité, l'AppStack et les
   Réglages partagent un panneau qui change de contenu par redimensionnement (DECK-PANEL-01). Sinon,
   la coexistence est un choix, et elle est écrite.
6. **Le toast reste hors de la pile.** Le centre est la surface clavier ; le toast est une annonce
   (`role=status` sur la région vivante).
7. **Aucun changement de surface pendant un geste** (carte tenue, fenêtre portée, redimensionnement).

## Ce qu'il faudra tester

- Survoler un module, s'éloigner, vérifier la fermeture **sans** clic (DL-002).
- Cliquer sur le bureau avec chaque surface ouverte ; vérifier fermeture, focus rendu, et que le clic
  a bien fait son travail (ou a été consommé) (DL-003).
- Ouvrir AppStack puis Réglages puis l'enveloppe ; vérifier l'ordre d'Échap et la décision C3.
- Ouvrir une surface sur `main`, pointer `side`, presser Échap ; vérifier que la surface de `main`
  ferme (C4).
- Vérifier que le pointeur ne vole pas le clavier à une surface ouverte tant qu'aucune touche n'a été
  pressée.
- Vérifier que le verrou reste `inert` et qu'aucune de ces règles ne perce l'écran de verrouillage.
