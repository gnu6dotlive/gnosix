# Matrice des capacités — v2, v3, shell réel

**Date :** 2026-12-10. **Source machine :** `data/capabilities.json` (vérifié par
`tools/check_ops.py`). **Référence comportement par comportement :** `parite-v2.md`, qui fait foi sur
un détail ; cette matrice est la vue d'ensemble et **absorbe** la parité sans la supprimer.

Légende : ✅ couvert · ◐ partiel · ✖ absent · ⇄ divergent (une décision est nécessaire) · — sans objet.
Les états du shell sont ceux de `shell:docs/status/STATUS.md:26` : PROVEN, QUALIFIED,
SOURCE-QUALIFIED ; « non revendiqué » signifie que le `STATUS.md` du shell ne le nomme pas.

**Comment lire une preuve.** `tests` = fichier node exécuté ; `QA` = nom de section ou de contrôle du
navigateur ; `refs` = le point du code où la capacité vit. Une capacité ✅ n'est pas une promesse de
production : c'est un contrat borné, exercé ici.

| ID | Capacité | v2 | v3 | Shell réel | Preuve | Note |
|---|---|---|---|---|---|---|
| **CAP-01** | Matière et forme unique | ◐ | ✅ | QUALIFIED | tests `tests/profile.test.js`<br>QA « contour régulier », « marge au-dessus des cartes »<br>`v3:src/topology/profile.js:1` · `v3:src/render/view.js:233` | La v2 portait déjà la matière ; son profil présentait une marche (13,3 px) que la v3 ferme par le congé. |
| **CAP-02** | Mouvement par contrats (aucun fondu) | ✅ | ✅ | PROVEN | tests `tests/motion.test.js`<br>QA « vols par contrat », « aucune transition CSS »<br>`v3:src/motion/motion.js:167` | Un objet, un vol ; les deux bouts nomment le contrat. Le shell revendique la fluidité (STATUS). |
| **CAP-03** | Deck, main commune, cache | ✅ | ✅ | QUALIFIED | tests `tests/tx.test.js`, `tests/deck-layout.test.js`<br>QA « la main », « la cache », « tranche 8v »<br>`v3:src/render/seed.js:35` · `v3:src/tx/tx.js:1` · `v3:src/render/deck-layout.js:13` | Une seule main commune ; une carte locale reste après les communes (J10). Les formes de la v2 (tuile, carte, tarot), la face ivoire ou sombre, la taille, le grossissement ; une rangée par défaut, l'éventail en réglage, qui n'incline que la main (8v, `Q-20`). |
| **CAP-04** | Formes de cache (pile, perApp, sleeve, spines, row) | ✅ | ◐ | non revendiqué | tests `tests/stash.test.js`<br>QA « tranche 8q »<br>`v2:src/ui/02-deck.js:44` · `v3:src/scene/stash.js:17` · `v3:src/tx/tx.js:255` | La v3 (8q, `Q-15`) : « Un paquet » ou « Une pile par app » (plafonnée, le reste dans « + »), chaque pile avec sa fiche ; un changement de piles est une topologie. `sleeve`, `spines` et `row` ne sont pas portés, par décision. Le shell n'a pas de cache. |
| **CAP-05** | Carte lâchée → fenêtre (lancement) | ✅ | ✅ | QUALIFIED | tests `tests/drag.test.js`<br>QA « bureau »<br>`v3:src/render/main.js:594` · `v3:src/motion/motion.js:167` | La v3 ouvre la fenêtre à la libération ; depuis 8m, les fenêtres déjà là glissent à leur tuile avant l'atterrissage (DL-008 fermé). |
| **CAP-06** | Fiche de carte : clic droit, Échap, retour du focus | ✅ | ✅ | QUALIFIED | tests `tests/a11y.test.js`<br>QA « fiche », « Échap », « tranche 8w »<br>`v3:src/render/main.js:332` · `v3:src/render/main.js:643` · `v3:src/a11y/a11y.js:71` | Un clic extérieur ferme la fiche depuis 8i (DL-003 fermé). Depuis 8w, le `closeOnGrab` de la v2 est un réglage (activé par défaut, `Q-02`) ; désactivé, seules les fiches se ferment à la saisie d'une carte. |
| **CAP-07** | J10 : armer et désarmer la main ; J1 : rejoindre ou lancer | ✅ | ✅ | QUALIFIED | tests `tests/tx.test.js`, `tests/stash.test.js`<br>QA « AppStack », « désarmer », « tranche 8q »<br>`v3:src/render/main.js:918`, `1538` · `v3:src/tx/tx.js:1` | Portées commune et locale, désarmement selon la portée. Depuis 8q, le mode de carte de la v2 (J1) : rejoindre par défaut, lancer, Maj+clic lance ; deux éléments radio dans la fiche. |
| **CAP-08** | AppStack : recherche et catégories | ✅ | ✅ | QUALIFIED | tests `tests/appstack.test.js`<br>QA « tranche 8n », « tranche 8u »<br>`v3:src/appstack/search.js:122` · `v3:src/render/view.js:545` · `v3:src/render/main.js` (`stackKey`) | La v3 (8n) : tout le catalogue en cartes, modes `@` et score du shell, rail des quatre couleurs, Fréquentes puis A–Z, actions de carte, porter vers la main ou le bureau, clavier 2D ; « armée » seule par défaut (Q-13). Désarmer en glissant dans l'AppStack (v2) : Q-14, réglage activé par défaut. La rubrique « ★ Jokers » de la v2 (8u, Q-19) : la dernière du rail, hors de « Tout », les macros de la table ; jouer, armer, désarmer, modifier, porter. |
| **CAP-09** | Cartes-modules du Deck (Dictée, Réglages, Applications) | ◐ | ✅ | QUALIFIED | QA « clics », « cartes-modules »<br>`v3:src/scene/kinds.js:7` · `v3:src/render/seed.js:41` | La v2 les portait comme jetons ; la v3 en fait un type `deckmodule`. Depuis 8x, la carte Dictée, la première, comme dans le shell. |
| **CAP-10** | Modules entre Deck et Bar (déplacement, réordonnancement) | ◐ | ✅ | QUALIFIED | tests `tests/modules.test.js`<br>QA « tranche 8j »<br>`v3:src/tx/tx.js:44` · `v3:src/render/main.js:39`, `739`, `1132` | La v3 (8j) : deux types, `module.convert`, sans anneau ; la place est gardée par sortie et se rétablit dans Réglages › Deck. Avant : la v2 déplace les jetons avec l'anneau de défausse ; la v3 ne saisit que les cartes d'application. |
| **CAP-11** | Bar au survol (révélation, fermeture) | ✅ | ✅ | QUALIFIED | QA « Bar »<br>`v3:src/render/view.js:333` | La révélation est une motion, jamais une réservation ; le défaut de fermeture (DL-002) est corrigé en 8i : seule une touche retient. |
| **CAP-12** | Enveloppe de la Bar (onglets par module) | ✅ | ✅ | QUALIFIED | QA « enveloppe »<br>`v3:src/render/bar.js:24` · `v2:src/i18n.js:131` | La v2 nomme deux onglets « Tableau » et « Utilitaires » ; la v3 « Agenda » et « Réglages rapides ». I1 demande de les retirer. |
| **CAP-13** | Réglages : 5 catégories, 23 pages | ✅ | ✅ | QUALIFIED | tests `tests/settings.test.js`<br>QA « Réglages »<br>`v3:src/render/settings.js:10` | Les pages non simulées disent ce qu'elles attendent (D02). |
| **CAP-14** | Session : verrouillage réel, actions simulées | ✅ | ✅ | QUALIFIED | QA « session »<br>`v3:src/render/main.js:182` | Verrouiller est réel ; veille, fermeture, redémarrage et extinction sont annoncés simulés. |
| **CAP-15** | Focus au pointeur (curseur d'abord) | ✅ | ✅ | QUALIFIED | QA « focus au pointeur », « tranche 8w »<br>`v3:src/render/main.js:409` · `v3:src/render/main.js:585` · `v2:src/ui/08-input.js:82` | Portée tout/fenêtres/non, épinglage, reprise à 8 px. Le conflit avec la Bar (DL-002) est résolu en 8i par `focusBy`. Depuis 8w, tout champ de texte rempli garde le clavier (`fieldHold`, `v2:src/ui/08-input.js:116`). |
| **CAP-16** | Groupes de fenêtres (onglets) | ✅ | ✅ | non revendiqué | tests `tests/wm.test.js`<br>QA « groupes »<br>`v3:src/wm/wm.js:706` | Alt+G, barre `tablist`, Alt+` / Alt+Maj+` et dépôt sur la barre. |
| **CAP-17** | Redimensionnement au bord | ✅ | ✅ | non revendiqué | tests `tests/resize.test.js`<br>QA « redimensionnement »<br>`v3:src/gesture/resize.js:1` · `v3:src/render/main.js:696` | Bande de 5 px dedans, 6 px dans l'interstice ; Échap ou clic droit rendent la disposition. |
| **CAP-18** | Options du wm et règles par application | ✅ | ✅ | non revendiqué | tests `tests/hyprconf.test.js`, `tests/wm-options.test.js`<br>QA « règles »<br>`v3:src/wm/hyprconf.js:1` | Une seule table ; les règles sont des données vérifiées ; la page écrit les lignes de hyprland.conf. |
| **CAP-19** | Table des raccourcis et bloc signé ; macros, jokers, commandes | ✅ | ✅ | non revendiqué | tests `tests/controls.test.js`, `tests/macros.test.js`<br>QA « raccourcis », « tranche 8o »<br>`v3:src/controls/controls.js:1` · `v3:src/render/main.js:1726` | La v3 (8o, `Q-16`) : la table de la v2 avec ses macros (pas à pas, jokers dans la main) et ses commandes, éditées dans Réglages › Contrôles, et sa recherche ; les lanceurs, commandes et macros agissent dans le labo, les autres actions sont écrites pour Hyprland. Les reçus de la v2 ne sont pas portés. |
| **CAP-20** | Notifications : centre, toast, Ne pas déranger, règles par application | ◐ | ✅ | PROVEN | tests `tests/notify.test.js`, `tests/notify-rules.test.js`<br>QA « notifications », « tranche 8p »<br>`v3:src/notify/notify.js:1` · `v3:src/render/bar.js:60` | Le shell est le service de notification de la session ; la v3 en simule le centre (8h) et, depuis 8p, les règles du shell : une par application (Afficher, Silencieuse, Coupée), la critique qui passe « Ne pas déranger », les actions (sur le toast et dans le centre ; une résidente reste), le centre groupé par application (trois en aperçu, dépliable, fermable). La v2 n'a ni règles, ni actions, ni groupes. |
| **CAP-21** | Deux sorties et traversées | ✅ | ✅ | PROVEN | tests `tests/tx.test.js`, `tests/wm.test.js`<br>QA « deux sorties »<br>`v3:src/render/seed.js:25` | Par sortie : Bar, Deck, surfaces, vols. Le défaut « une sortie » est DL-005. |
| **CAP-22** | Français et anglais, entiers | ✅ | ✅ | PROVEN | QA « langue »<br>`v3:src/render/i18n.js:1` | Le texte français est la clé ; la QA balaie les 23 pages et les noms accessibles. |
| **CAP-23** | Disposition retenue au rechargement | ✅ | ✅ | QUALIFIED | QA « mémoire »<br>`v3:src/render/main.js:34` | `localStorage`, import vérifié entier, cache resynchronisée. |
| **CAP-24** | Fuzz et invariants | ◐ | ✅ | non revendiqué | tests `tests/fuzz.test.js`<br>QA « fuzz »<br>`v3:tests/fuzz.test.js:1` · `v3:qa/run.cjs:1050` | 3 × 2 000 intentions en node ; 400 pas d'utilisateur dans le navigateur ; graine réglable. |
| **CAP-25** | Accessibilité : rôles, clavier, contraste | ◐ | ✅ | SOURCE-QUALIFIED | tests `tests/a11y.test.js`<br>QA « cibles à leur taille minimale », « contraste »<br>`v3:src/a11y/a11y.js:1` | Rôles projetés depuis le type ; ordre par région ; 8 paires de contraste. Pas de revue au lecteur d'écran. |
| **CAP-26** | Habillage de simulation (inspecteur, préréglages) | ✅ | ✅ | sans objet | tests `tests/presets.test.js`<br>QA « tranche 8s »<br>`v2:template.html:412` · `v2:src/ui/10-inspector.js:61` · `v3:template.html:364` · `v3:src/lab/presets.js:12` | 8s (`Q-06` C, `Q-17`) : barre latérale (vérifications, préréglages) et Réglages › Labo ; Tuiles, Éventail, Tarot ajoutés en 8v (`Q-20`), neuf préréglages. |
| **CAP-27** | Une seule sortie par défaut | ✖ | ✖ | non revendiqué | `v3:src/render/seed.js:25` · `v2:src/ui/00-core.js:58` | Les deux labos démarrent avec la sortie portrait ; la QA suppose deux sorties (DL-005). |
| **CAP-28** | Dictée : la carte du micro et sa bulle | ◐ | ✅ | SOURCE-QUALIFIED | tests `tests/dictation.test.js`<br>QA « tranche 8x »<br>`v3:src/render/dictation.js:33` · `v3:src/render/view.js:701` · `v3:src/render/main.js:1779` · `shell:crates/gnos-ux-gpui/src/dictation_bubble.rs:103` · `v2:src/catalog.js:34` | La v2 : la carte et la forme de la bulle, sans bulle. La v3 (8x) : les états du shell (indisponible, repos, écoute, transcription) sur un éditeur simulé, Super+D, le point de la Bar ; la bulle du shell (`place` porté avec ses tests), compagnon, carte ou coin ; elle grandit sans fondu et, sur la carte, sort du Deck (`Q-21`, divergence écrite). |

## Ce que la matrice ne dit pas

- Elle ne mesure pas la **qualité perçue** (rythme, lisibilité, plaisir) : c'est la revue de design
  (`revue/02-critique-design.md`) et, plus tard, une revue humaine.
- Elle ne dit pas **où** la capacité est prouvée pour le shell : le `STATUS.md` et ses `evidence/runs/`
  le font, et ils ne sont pas recopiés ici.
- Elle ne remplace pas `parite-v2.md` : une ligne ◐ de la matrice peut cacher plusieurs contrôles v2
  fermés et un seul ouvert.

## Les cinq écarts qui comptent

1. ~~**L'habillage de simulation** (`DL-005`)~~ : sortie unique en 8k, barre latérale et page Labo en 8s.
2. ~~**AppStack** (`DL-010`)~~ : fait en 8n.
3. ~~**Contrôles** (`DL-011`)~~ : faits en 8o.
4. ~~**Notifications** (`DL-012`)~~ : fait en 8p, d'après le shell.
5. **La revue visuelle automatisée** (`DL-018`) : pas de comparaison d'images ni d'instantané d'arbre d'accessibilité.
