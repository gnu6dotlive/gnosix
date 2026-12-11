# Risques

**Date :** 2026-12-10. **Échelle.** Probabilité : faible / moyenne / élevée. Impact : faible / moyen /
élevé. Chaque risque a une parade et, quand il y en a une, la tranche ou la question qui le traite.

## Tableau

| # | Risque | Prob. | Impact | Parade |
|---|---|---|---|---|
| R1 | **Divergence labo ↔ shell** : la v3 est une réécriture JS, le shell est Rust/GPUI ; les contrats, les noms et les formes s'éloignent | élevée | élevé | `CAPABILITY_MATRIX.md` + `shell:docs/status/STATUS.md` comme frontière ; toute capacité dit « labo » ou « shell », jamais les deux ; revue de parité avant chaque tranche |
| R2 | **Le focus au pointeur et la fermeture se contredisent** (déjà un bogue, `DL-002`) | élevée | élevé | tranche 8i : une seule autorité (`focusBy`), politique par surface, tests avant code (`FOCUS-AUDIT.md`) |
| R3 | **Les modules Deck↔Bar touchent trop de couches** et cassent la scène, `tx`, `view` et la QA | élevée | moyen | décider le modèle (`Q-07`) avant le code ; commencer par un type `module` à contenant ; tests node de la transaction avant le rendu |
| R4 | **La refonte des composants casse les mesures** (tailles, rayons, contenu coupé) | moyenne | élevé | procéder par familles ; garder la QA verte à chaque pas ; les contrôles vivants (régularité, marge, confinement) sont la garde |
| R5 | **Le défaut « une sortie » traverse la graine, la QA et Affichage** | élevée | moyen | rendre la QA paramétrique ; ne pas supprimer les assertions « deux sorties », les rejouer avec `side` activée |
| R6 | **La confusion v2/v3** fait perdre du temps et fausse les retours | élevée | moyen | `Q-01` : un labo quotidien, l'autre marqué archive ; titre, bandeau, lien ; `DL-015`, `DL-019` |
| R7 | **Le labo est pris pour le shell** (sur-revendication) | moyenne | élevé | vocabulaire d'état ; `STATUS.md` dit « labo » ; aucune capacité du labo n'est présentée comme PROVEN du shell |
| R8 | **La dette de test du rendu** : `main.js` et `view.js` ne sont prouvés que par la QA navigateur | élevée | moyen | extraire les décisions pures (politiques, focus) en modules testables ; ne pas attendre le portage |
| R9 | **La QA dépend de la machine** (chemin du navigateur, `playwright-core` hors dépôt, pas de conteneur) | moyenne | moyen | 8t : `tools/ci.sh` et chemins paramétrables (`DECKLAB_CHROME`, `DECKLAB_PLAYWRIGHT`), versions affichées ; **pas de conteneur** (limite écrite) |
| R10 | **Le total de QA varie** (736/737) et masque une régression | faible | moyen | 8t : `decklab.checks()` donne les mêmes lignes à chaque appel ; l'horloge à chasse fixe ne fait plus tourner la topologie à la minute |
| R11 | **Pas de baseline visuelle** : une régression de rendu passe ; un nom ou un rôle, non (baseline ARIA, 8t) | moyenne | moyen | `Q-18` : arbre ARIA comparé exactement ; **les pixels ne sont pas comparés** (limite écrite) : les captures se regardent à chaque tranche |
| R12 | **Le temps** : les tranches 8j et 8r sont longues et dépendent de décisions | moyenne | moyen | ordonner : 8i et 8m d'abord (petits, visibles), 8j et 8r ensuite ; ne pas paralléliser deux tranches qui touchent `main.js` |
| R13 | **La dette documentaire** : cette suite périme vite | élevée | faible | `00-INDEX.md` nomme qui met à jour quoi ; `check_ops.py` casse quand un renvoi meurt |
| R14 | **La perte de disposition** : un instantané corrompu ou une migration de format | faible | moyen | `importLayout` refuse en bloc et garde la graine (7h) ; toute nouvelle forme de cache ou de module doit rester dans le schéma vérifié |
| R15 | **Le mode réduit ou la langue** changent des tailles sans remesure | faible | moyen | 8b remesure tout ; tout nouveau texte passe par `tr()` et une remesure ; la QA langue balaie les 23 pages |
| R16 | **Les notifications simulées sont prises pour le service réel** | moyenne | moyen | le centre est une simulation ; le shell est le service (`shell:docs/status/STATUS.md:31`) ; `CAP-20` reste ◐ |

## Les trois risques qui décident de l'ordre

1. **R2 (focus)** : il rend le labo désagréable et il est déjà observé. Il passe avant tout le reste.
2. **R3 (modules)** : c'est la plus grosse tranche et la plus structurante ; elle mérite une décision
   explicite, pas un correctif opportuniste.
3. **R4 (refonte)** : elle peut défaire les mesures qui font la qualité du labo ; elle doit venir
   après les décisions de forme, pas avant.

## Risques écartés (et pourquoi)

- **Fuite de données** : le labo ne lit aucun fichier de l'utilisateur, ne parle à aucun service ; son
  seul stockage est `localStorage`, et l'instantané est validé.
- **Privilèges** : aucune élévation, aucun `sudo` ; le navigateur sans tête n'a pas de privilège.
- **Réseau** : la page est hors ligne ; aucune requête sortante.
- **Publication accidentelle** : cette suite n'écrit ni commit, ni push, ni issue ; le registre reste
  local (`Q-12`).
