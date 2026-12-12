# decklabv3 — STATUS

**Date :** 2026-12-11. **Branche :** `campaign/decklab-v2-20261209`. **Tête :** 9e, la campagne de portage (commits locaux, pas encore poussés) ; `main` contient jusqu'à 9d (MR !10). **Worktree :** `decklabv1` (sous `~/Projects/gnosix`).
**Labo actif :** `docs/prototypes/decklabv3/` → `docs/prototypes/decklabv3.html`.
**Labo de référence gelé :** `docs/prototypes/decklabv2/` (décision D6).

## Ce qui est OBSERVÉ aujourd'hui

| Contrôle | Résultat | Commande |
|---|---|---|
| Construction | page de **610 KiB**, **35 modules**, **77 icônes** | `python3 build.py` |
| Tests node | **232 / 232**, dans 31 fichiers | `node --test tests/` |
| Chaîne locale | `tools/ci.sh` : build, node, QA × 3, `check_ops.py`, code de sortie 0 | `tools/ci.sh` |
| QA navigateur, graine 7 | **1741 / 1741** | `QA_FUZZ_SEED=<graine> node qa/run.cjs <hors-dépôt>` |
| QA navigateur, graines 2026 et 99 | à rejouer par `tools/ci.sh` à l'intégration de la campagne (1668 / 1668 après 9d) | idem |

Le total de la QA est le même sur les trois graines depuis 8t (`DL-016` : les lignes de
`decklab.checks()` sont fixes). Les chiffres ci-dessus sont ceux du 2026-12-11, après la campagne de
portage (9e, en local) ; ils sont à refaire à chaque tranche.

## Ce qui marche (OBSERVÉ ou QUALIFIÉ)

- **La forme unique** : profil calculé par la topologie, régularité, marge, confinement ; la vague
  de survol est une motion, sans révision de topologie (`CAP-01`, `CAP-02`).
- **Le Deck** : main commune et cartes locales, traversées de cartes et de fenêtres, cache, fiche,
  J10 (`CAP-03`, `CAP-05`, `CAP-06`, `CAP-07`) ; « Fermer les surfaces quand une carte est saisie » en réglage, activé par défaut (8w, `Q-02`) ; les formes de la v2 (tuile, carte, tarot), la face, la taille, une rangée par défaut et l'éventail en réglage (8v, `Q-20`).
- **Aucun liseré de bord (9c)** : la règle de gnosix.ds #1 ; la rangée courante des Réglages de la matière de la page, l'espace actif en arête, le préréglage en vigueur par une puce, la notification critique par la rangée de puces en alerte (`Q-26`–`Q-28`, `CAP-30`). Le col de l'enveloppe : fait en 9d.
- **La campagne de portage (9e, P1–P15)** : tout le dessin de la v2 est dans la v3, chaque choix en réglage (`parite-v2.md`) : quatre formes de modules, jetons par défaut, serrés au repos et qui s'écartent à l'approche (`Q-33`) ; le thème clair Ivoire entier (`Q-34`) ; l'anneau du shell, le shell dans le graphe du focus et le cube dessiné qui s'anime (`Q-35`) ; la zone de notification (icônes, menus, afficher, lecture, quitter), l'OSD du volume, les réglages rapides et la musique dans le panneau de l'horloge ; le nom au survol d'une carte ; la cache en pochette, en tranches ou en rangée (`Q-36`) ; un panneau par module à côté de l'enveloppe unique, qui glisse avec sa bande (`Q-32`) ; le clavier qui passe des fenêtres à la Bar et au Deck ; le retrait des cartes du bord et les rayons de la forme en réglages. La défausse de la v2 n'est pas portée : remplacée par I7 (`Q-37`).
- **Le col (9d)** : l'enveloppe se tient à son module, collée au coin près d'un bout, comme dans la v2 (réglages « Panneaux collés au coin », « Distance de collage ») ; une coupe d'un module à l'autre (`Q-29`, `Q-30`, `CAP-12`). La v3 la collait toujours au coin : régression levée.
- **Les reçus du bloc (9b)** : chaque écriture du bloc de raccourcis laisse un reçu relu dans le fichier (révision, raccourcis, conflits, raison), les six derniers dans Contrôles, comme dans la v2 (`CAP-19`).
- **Le Super du labo et ses tracés (9a)** : Alt, Ctrl+Alt ou le bouton seulement, et le verrou « Super » de l'en-tête, comme dans la v2 (`Q-24`) ; les guides, la chaleur de la marge et le graphe du focus, qui lisent la topologie de la v3 (`Q-25`, `CAP-29`).
- **Le second écran (8z)** : aucun (le défaut, `Q-05` A), portrait, paysage ou QHD, à droite ou à gauche, comme dans la v2 ; une forme changée le redimensionne sur place, sa main et ses fenêtres restent (`Q-23`, `CAP-21`).
- **« Master » entier (8y)** : `follow_mouse` (0–3) et le voile des fenêtres inactives, options du wm ; hors de 1, le curseur ne donne le clavier à rien (`Q-22`).
- **La dictée (8x)** : la carte du micro, la première des modules comme dans le shell ; les états du shell sur un éditeur simulé ; la bulle du shell (compagnon, carte, coin), qui grandit sans fondu et sort du Deck sur la carte (`Q-21`, `CAP-28`).
- **Les modules (8j)** : déplacement et réordonnancement Deck↔Bar ; place gardée par sortie et restaurable depuis Réglages › Deck (`CAP-10`).
- **Les composants (8r, accepté)** : « Matière et congé » dans les Réglages ; « Instrument » sur Fenêtres, Mouvements et Contrôles ; jetons Anthracite/Orange Signal, contrastes mesurés, focus creusé et cibles 32 px. Le code, la QA et la revue de perception sur captures sont validés ; `DL-006` est terminé dans le registre local.
- **L'AppStack (8n)** : tout le catalogue en cartes, modes `@` et score du shell, rail des quatre couleurs, Fréquentes puis A–Z, actions de carte, porter vers la main ou le bureau, clavier 2D ; « armée » seule par défaut (`Q-13`) ; la rubrique « ★ Jokers » de la v2, dernière du rail, hors de « Tout » (8u, `Q-19`) (`CAP-08`).
- **L'outillage (8t)** : `tools/ci.sh` (une commande, un code de sortie), un total de QA identique sur les trois graines, des attentes « Attend : » liées à leur page, et la baseline ARIA de cinq surfaces (`Q-18`, `qa/aria/`).
- **L'habillage (8s)**, d'après la v2 : une barre latérale à droite de la scène (les vérifications vivantes, neuf préréglages depuis 8v) et Réglages › Labo (mouvement réduit, aide, réinitialiser, copier, JSON) ; les réglages sont gardés d'une session à l'autre (`Q-06` C, `Q-17`, `CAP-26`).
- **Les contrôles (8o)**, d'après la v2 : les macros (pas à pas, jokers dans la main), les commandes et la recherche dans la table ; lanceurs, commandes et macros agissent dans le labo (`Q-16`, `CAP-19`).
- **La cache et les cartes (8q)**, d'après la v2 : « Un paquet » ou « Une pile par app », chaque pile avec sa fiche (`Q-15`) ; le mode de carte rejoindre/lancer, Maj+clic lance (`CAP-04`, `CAP-07`).
- **Les notifications (8p)**, d'après le shell : une règle par application, la critique qui passe « Ne pas déranger », les actions, le centre groupé par application (`CAP-20`).
- **La Bar** : révélation au survol, enveloppe, panneaux par module, notifications, toast
  (`CAP-11`, `CAP-12`, `CAP-20`).
- **Les Réglages** : 5 catégories, 23 pages, contrôles sémantiques, pages qui agissent ou qui disent
  ce qu'elles attendent (`CAP-13`).
- **Le wm** : options, règles par application, groupes, redimensionnement au bord, raccourcis et
  bloc signé (`CAP-16` à `CAP-19`).
- **Deux sorties** : Bar, Deck, surfaces, vols et traversées par sortie (`CAP-21`).
- **Les langues** : français et anglais entiers, page Langue réelle et retenue (`CAP-22`).
- **La mémoire** : disposition retenue, instantané vérifié entier (`CAP-23`).
- **La preuve** : fuzz node et navigateur, invariants, contrôles vivants (`CAP-24`) ;
  accessibilité par régions, rôles et contraste (`CAP-25`).

## Ce qui est partiel ou absent (voir `ISSUES.md`)

| Trou | Identifiant | Version |
|---|---|---|
| ~~Onglets de l'enveloppe~~ retirés en 8l | `DL-001` | v2 seulement (gelée) |
| ~~Surface au survol qui ne se ferme pas~~ fermé en 8i | `DL-002` | v2 seulement (gelée) |
| ~~Pas de fermeture au clic extérieur~~ fermé en 8i | `DL-003` | v2 seulement (gelée) |
| ~~Trait séparateur dans le Deck~~ v3 : espace ou sillon (8l) | `DL-004` | v2 seulement (gelée) |
| ~~Habillage de simulation~~ fait en 8s (barre latérale, page Labo) ; une seule sortie par défaut : faite en 8k | `DL-005` | v2 seulement (gelée) |
| ~~Refonte des composants~~ acceptée en 8r | `DL-006` | v2 seulement (gelée) |
| ~~Modules entre Deck et Bar~~ faits en 8j : deux types, conversion, sans anneau | `DL-007` | v2 seulement (gelée) |
| ~~Retuilage après le lancer~~ fermé en 8m : motion de 140 ms finie avant l'atterrissage | `DL-008` | v2 seulement (gelée) |
| Textes d'attente : corrigés en 8l ; le contrôle automatique reste pour 8t | `DL-009` | v3 |
| ~~AppStack : recherche et catégories~~ fait en 8n ; désarmer en glissant dedans : Q-14 | `DL-010` | — |
| ~~Contrôles : macros et commandes~~ faits en 8o (`Q-16`, joker compris) | `DL-011` | — |
| ~~Notifications : règles par application~~ faites en 8p (d'après le shell ; la v2 ne les avait pas) | `DL-012` | — |
| ~~Formes de cache~~ faites en 8q : paquet ou pile par app (`Q-15`) | `DL-013` | — |
| ~~Modes de carte (rejoindre/lancer)~~ faits en 8q (J1 de la v2) | `DL-014` | — |
| ~~Deux labos, deux titres~~ v3 quotidienne, v2 marquée archive (8k) | `DL-015` | — |
| ~~Total de QA dépendant de la graine~~ lignes fixes en 8t | `DL-016` | — |
| ~~Pas de CI locale~~ `tools/ci.sh` en 8t ; pas de conteneur (limite) | `DL-017` | v3 (conteneur) |
| ~~Pas de baseline ARIA~~ faite en 8t (`Q-18`) ; pas de baseline de pixels (limite) | `DL-018` | v3 (pixels) |
| ~~v3 non servie~~ `deck.lab.local` sert la v3, `labctl verify` le contrôle (8k) | `DL-019` | — |

## Limites connues, à ne pas promouvoir

- **Le labo n'est pas le shell.** C'est une page hors ligne qui simule la matière, la Bar, le Deck et
  un Hyprland ; il ne parle ni à Hyprland, ni à logind, ni au bus de notifications. Le shell réel est
  en Rust/GPUI (`shell:docs/status/STATUS.md:26`).
- **Pas de revue au lecteur d'écran.** L'accessibilité est mécanique (rôles, ordre, noms, contraste,
  cibles) ; l'usage réel par une personne avec un lecteur d'écran n'est pas revendiqué, comme pour le
  shell (`shell:docs/status/STATUS.md:51`).
- **Pas de test sur deux navigateurs.** La QA vise le Chromium sans tête épinglé par le chemin de
  `v3:qa/run.cjs:9` (ou `DECKLAB_CHROME`).
- **Pas de comparaison de pixels** (`Q-18`). L'arbre ARIA des surfaces clés est comparé à une
  baseline (`qa/aria/`) ; les captures sont écrites et se regardent à chaque tranche, sans comparaison
  automatique.
- **Pas de conteneur.** `tools/ci.sh` affiche les versions de node, python, Playwright et Chromium ;
  elles ne sont pas figées (`DL-017`).
- **La v2 est gelée** (D6) : archive, plus servie (`deck.lab.local` sert la v3 depuis 8k) ; ses défauts d'onglet figé et de groupe
  écrasé n'ont pas été corrigés ici.
- **Les chiffres de forme** (coût du profil) sont ceux de la QA et du journal ; ils ne sont pas un
  budget de production.

## Écarts avec le shell réel

Le `STATUS.md` du shell revendique : la Bar, le Deck et l'AppStack, les utilitaires, la session, le
tableau de bord, les espaces, les notifications (service de session), l'écran de verrouillage, les
Réglages, le bureau, les langues, les icônes, la fluidité, le routage multi-sortie, le profil durable,
l'activation d'espace et le cycle de session (`shell:docs/status/STATUS.md:26` à
`shell:docs/status/STATUS.md:51`). Le labo **montre** une partie de ces contrats ; il ne les prouve pas.

Écarts notables, qui deviennent des questions ou des risques :

1. **Le panneau du Deck.** Le shell ouvre Réglages dans l'enveloppe du Deck et le ferme sur Échap ou
   **sur un clic extérieur** (`shell:docs/status/STATUS.md:26`). La v3 a deux surfaces séparées
   (AppStack et panneau Réglages) et ne ferme pas au clic extérieur (`DL-003`).
2. **L'AppStack.** Le shell cherche, filtre par catégories et propose des modes ; la v3 liste les
   applications absentes (`DL-010`).
3. **Les notifications.** Le shell est le service `org.freedesktop.Notifications`, avec des règles par
   application ; la v3 simule une liste et un toast (`DL-012`).
4. **Les modules du Deck.** Le shell a trois cartes-modules (AppStack, Réglages, micro) et un ordre
   durable ; la v3 a deux cartes-modules, sans micro ; depuis 8j, les modules passent du Deck à la Bar et se réordonnent (`DL-007`), et leur place est gardée.
5. **La dictée, le fond d'écran, les modules de bureau** ne sont pas dans la v3.

## Frontière des affirmations

Tout ce qui précède vaut pour **ce labo, à cette tête, avec ces commandes**. Une capacité `✅` dans
`CAPABILITY_MATRIX.md` signifie « couverte par un test ou un contrôle exécuté ici », jamais « prête
pour la publication » ni « identique au shell ». Les états du shell restent ceux de son `STATUS.md`.
