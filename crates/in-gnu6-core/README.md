# in-gnu6-core

Le cœur d'in.gnu6 porté en Rust (Q5, `docs/MAQUETTE.md` du dépôt `gnu6/desk`).

`in.gnu6` reste la référence : cette crate porte ses lois de scène, son moteur
transactionnel, sa hiérarchie, son cycle de vie et sa dynamique analytique
(ressort exact), et reproduit les vecteurs de conformité exportés par le moteur
TypeScript (`ENGINE-CONFORMANCE-v1`). Elle ne connaît ni produit, ni rendu : une
scène est un graphe attribué fini `G = (E, R)`, et une mutation ne s'engage que
si l'état résultant satisfait toutes les lois.

## Ce que la crate porte

- `types` : `EntityId`, `Vec2`, `Pose2`, `Velocity2`, `Shape2`, `SceneRole`,
  `SceneRelation`, `SpringConfig`, `SpringState`, `PoseTarget`, `RadialField`,
  `SceneEntity`, `SceneState`, `SceneMutation` — mêmes noms de champs JSON que
  `src/algebra/types.ts`.
- `laws` : `inspect_scene_laws`, `assert_scene_laws`, `as_entity_id` — les neuf
  lois d'admissibilité (ordre injectif et permutation des entités, pose finie à
  échelle positive, parent dans l'ensemble, hiérarchie acyclique, genre de
  relation, relations ensemble, extrémités existantes, propriétaire exact de
  cible), dans l'ordre du moteur de référence.
- `math` : vecteurs, borne, pose valide, accélération et intégration
  semi-implicite.
- `spring` : ressort analytique — `canonical`, `valid_spring`, `propagator`,
  `spring_step`, `spring_step_ramp`, `spring_settled`, `AnalyticSpring`.
- `engine` : `SceneEngine` transactionnel — `mutate`, `set_target`,
  `clear_target`, `set_shape`, `settle_target`, `step` (borné à `[0, 1/15]`),
  `is_target_settled`.
- `hierarchy` : `compose_pose`, `world_pose`, `assert_acyclic_hierarchy`.
- `lifecycle` : `diff_scene_lifecycle` (né, persistant, terminé).

## Conformité

- Vecteurs : `tests/fixtures/engine-conformance.v1.json`, contrat
  `ENGINE-CONFORMANCE-v1`, exportés par `in.gnu6` (`scripts/engine-conformance.ts`,
  commit `af48fea3cc16`), SHA-256
  `8c23e3dee0cd86eb81d525a737d8f347e650210686056d75381c8d6acb7a1b56`.
- `tests/conformance.rs` rejoue chaque section avec cette crate (nombres à la
  tolérance déclarée, le reste exactement). La CI de `in.gnu6` tient le moteur
  TypeScript sur les mêmes vecteurs : une loi qui bouge rougit des deux côtés.
- Pour régénérer : dans `in.gnu6`,
  `node --import ./scripts/ts-extensions.mjs scripts/engine-conformance.ts`,
  `npx biome format --write tests/fixtures/engine-conformance.v1.json`, puis
  recopier le fichier ici et mettre à jour le SHA ci-dessus.

## Limites

- `SceneState.targets` est une liste de cibles (une par `entity_id`) : la loi
  `TARGET_HAS_EXACT_ENTITY_OWNER` y est garantie par construction pour le
  propriétaire, et vérifiée pour l'existence de l'entité. Un propriétaire
  incohérent (clé de Map ≠ `entityId` du moteur TS) n'est pas représentable ici
  et n'a pas de vecteur.
- Les vecteurs couvrent les états sérialisables en JSON (pas de `NaN` ni
  d'`Infinity`).
- Le cœur s'arrête à la scène, à la dynamique et à la hiérarchie : la topologie
  de matière, l'extrusion et les adaptateurs d'in.gnu6 ne sont pas portés ici.
