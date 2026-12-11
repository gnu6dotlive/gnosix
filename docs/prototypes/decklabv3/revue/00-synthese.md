# Revue v3 — 00 · Synthèse à arbitrer

**Date :** 2026-12-09.

**Sources :**
- `01-code.md` : correction du code ;
- `02-critique-design.md` : captures en 1920×1080 ;
- `03-accessibilite.md` : WCAG 2.1 AA ;
- `04-architecture.md` : ADR du découpage.

## Ce que disent les quatre revues ensemble

Les quatre revues mènent aux mêmes racines.

| Racine | Constats | Réponse v3 |
|---|---|---|
| **Un état global échangé** (`useOutput`, compteurs, `held`) | 8 défauts de code sur 10 | un `Output` explicite par sortie ; des identifiants dérivés de l'état |
| **Une forme composée à la main** | débordements, contour en marches, cibles qui se chevauchent | un profil unique calculé par la topologie ; le contenu mesuré dicte la taille ; des contrôles de palier, de courbure et de confinement |
| **Pas de modèle sémantique** | un seul rôle ARIA, deux ordres clavier, Échap incomplet | le rôle, la région et la cible viennent du type d'entité (vocabulaire in.gnu6) |
| **Pas de classes de transaction** | une remesure à chaque événement, comme le défaut du shell | `topology` / `motion` / `paint` / `semantics`, avec un compteur `topologyRevision` vérifié |

## Décisions proposées

| # | Décision | Recommandation | Alternative |
|---|---|---|---|
| D1 | Architecture | **Option B** : un moteur de scène pur et un rendu projeté (ADR-DL3-01) | A : refactoriser en place · C : bâtir sur in.gnu6 |
| D2 | Ordre des tranches | **le moteur d'abord** (scène, transactions, puis profil), le rendu ensuite | l'écran d'abord, le moteur extrait au fil de l'eau |
| D3 | Surface trop grande pour la zone sûre | **colonnes, puis défilement** en dernier recours ; jamais coupée. C'est un réglage par surface. | défilement seul |
| D4 | Grammaire visuelle | **des jetons uniques** : sélection = fond + liseré `--primary` (le liseré est interdit depuis le 2026-12-11, `Q-26`) ; rayons `r.card`, `r.control` et `r.surface` ; texte 11 / 12,5 / 14 / 16 ; un seul `kbd` ; cibles de 24 px au minimum, 32 px pour les cibles principales | garder les variantes actuelles |
| D5 | Transitions CSS | **aucune** : tout mouvement passe par `motion`, qui connaît le mode réduit | tolérer les transitions courtes |
| D6 | La v2 | **figée comme référence**, avec un correctif des défauts 1 et 2 (onglet figé, groupe écrasé) | figée sans correctif |

## Ce qui reste hors de cette revue

- Il n'y a pas eu de passage au lecteur d'écran. Le contraste `color-mix` est à remesurer en v3.
- Le budget par image du profil unique sur deux sorties est à mesurer en tranche 3.
- Le carnet de parité Gnosix (`decklabv2-parite-gnosix.md`) passe en tranche 8, sur la base v3.
