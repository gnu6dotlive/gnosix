# ADR-019 — AppStack : quatre suites et ★ Jokers

- **Status:** accepted (portage Agnosix, 2026-12-30 ; V-008, ADR-018 close).
- **Keeps:** SUR-012 — aucun contrôle ni page de Réglages en plus (21 pages /
  123 contrôles sur les faits par défaut).

## Context

L'AppStack natif classait les applications selon neuf catégories
freedesktop (`stack_content::AppCategory`) et n'affichait dans son rail que
celles présentes dans le catalogue, sans rubrique Jokers. La maquette
(`gnu6/desk` `src/render/seed.js` `CATEGORIES`, `src/appstack/search.js`)
utilise quatre suites — ♦ Internet, ♠ Développement, ♥ Multimédia,
♣ Système — puis une dernière rubrique **★ Jokers** (macros de la table de
raccourcis) toujours présente, marquée vide sans macro.

Gnosix n'a pas encore d'autorité des macros ni de table de raccourcis signée
(S-006, page Contrôles) : aucune carte Joker ne peut être produite.

## Decision

> **Mise à jour 2026-12-30 (ADR-021)** : l’autorité des macros et les
> Jokers étant portés, ★ Jokers n’est plus vide : il liste la table des
> macros (Focus mode, Morning), cherchée par nom seulement ; le message de
> repli `NoMacros` ne sert plus qu’à un registre vide.

1. **`AppCategory` passe à quatre variantes** (`Internet`, `Development`,
   `Media`, `System`), libellés `Internet`, `Development`, `Multimedia`,
   `System`, slugs `internet`, `development`, `media`, `system`. Le mapping
   depuis les catégories freedesktop regroupe :
   - ♦ Internet : Network, WebBrowser, Email, Chat, InstantMessaging ;
   - ♠ Développement : Development, IDE, Debugger ;
   - ♥ Multimédia : AudioVideo, Audio, Video, Music, Player, Graphics,
     Photography, 2DGraphics, 3DGraphics, RasterGraphics, VectorGraphics,
     Game ;
   - ♣ Système : System, Settings, TerminalEmulator, Monitor, FileManager,
     Office, WordProcessor, Spreadsheet, Presentation, Calendar, Utility,
     Accessories, TextEditor, Archiving, Calculator, Clock ; une entrée sans
     catégorie reconnue tombe dans Système (plus de catégorie « Autres »).
2. **`StackTab::Jokers`** est ajouté, en dernière position de
   `StackTab::SCOPES` (6 entrées : All, ♦, ♠, ♥, ♣, ★). Le rail émet
   toujours All, les suites présentes dans le catalogue, puis Jokers ; sans
   macro il est sélectionnable, ne produit aucune tuile et affiche le repli
   documenté `StackEmpty::NoMacros` (« Aucune macro pour l'instant :
   l'autorité des macros de Contrôles n'est pas portée. »). Les largeurs de
   libellés mesurées passent de `[f32; 10]` à `[f32; 6]`.
3. **`rail_suit` et `deck::suit_for_categories`** suivent les quatre
   suites (♦ ♠ ♥ ♣ ; ★ pour Jokers) ; les coins des cartes du Deck gardent
   ce mapping.
4. **Repli documenté** : aucune règle de macro, aucun joker dans la
   recherche ni dans les cartes du Deck tant que l'autorité des macros
   n'existe pas ; le branchement futur se fera dans `rail_entries`/`lay_out`
   sans changer le modèle de rail.

## Consequences

- `stack_content.rs`, `stack.rs`, `stack_view.rs`, `deck.rs`,
  `scene_runtime.rs`, `fr.json` (libellés Multimédia/Jokers, message de
  repli ; anciens libellés de catégories retirés) portent le changement.
- Tests : mise à jour des tests de catégories/rail, nouveaux
  `jokers_is_always_last_and_selectable_empty` et
  `the_jokers_scope_is_selectable_and_says_no_macro` ; paire Q9
  `applications` recapturée **PASS** (`mae=0.019496`,
  `changed=0.055316`, `luma=0.018897` ; rail `0.010049`/`0.032422`/`0.010024`),
  preuve `docs/evidence/q9-v2/applications/`. Les quatorze autres états Q9 v2
  restent passants.
- Limites : pas de cartes Jokers (macros absentes) ; les noms/catégories
  de fixture diffèrent toujours entre la maquette et les applications
  installées ; pastilles à icône installée contre glyphes Tabler.
