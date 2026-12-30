# ADR-023 — Matière du shell sur la Bar en transit (V-009)

- **Status:** accepted (2026-12-30 : les armes de la Bar en transit entrent
  dans le champ shell, la loi matière s’y applique comme sur le cadre).
- **Keeps:** SUR-012 — aucune page ni aucun contrôle de Réglages en plus
  (21 pages / 123 contrôles sur les faits par défaut).

## Context

La Bar se déplace d’un bord à l’autre du cadre en plusieurs segments
(`BarPlacementTransition` : glissement source, transfert de coin avec deux
armes, glissement cible). Pendant ce transit, `native_material` garde le cadre
nu (bordure 10 px sur les quatre côtés) et la Bar est peinte comme des armes
clippées dans le creux du cadre. Le champ shell (`ShellField`) était désactivé
pendant le transit (`!transition_active`) et les armes recevaient un
remplissage plat `frame_joint_path(inner, flush)` à la couleur `material.surface`,
sans teinte sur photo, sans lumière de bord, sans verre, sans grain ni ligne
de contour — seule la bordure du cadre gardait la loi matière.

## Decision

1. **Armes membres du champ** : `shell_field_paint::bar_travel_members(arms,
   hole)` clippe chaque arme au creux du cadre (mêmes bornes que l’ancien
   `frame_joint_path`) et la pousse dans le cadre par son rayon sur ses côtés
   affleurants (`member_flush`). Le champ trace ainsi le cadre et les armes en
   un seul contour, avec le même congé de jointure que les autres surfaces
   extrudées. Une arme entièrement hors du creux ne produit aucun membre.
2. **Même loi matière** : `field_shape` n’exclut plus `transition_active` ;
   quand des armes sont en transit, elles sont ajoutées aux membres et
   l’image matérielle (`material_image` ou `material_image_photo`) couvre le
   cadre et les armes. Le cache du champ et celui de l’image incluent les
   coordonnées des membres : chaque image de transit est recalculée et
   invalidée quand une arme bouge.
3. **Chemin de repli intact** : le remplissage plat des armes
   (`frame_joint_path`) ne reste que lorsque le champ est désactivé
   (`field_shape.is_none()` : préférence shell-field off ou rail non natif).
4. **Harnais** : `tools/nested-interact.sh` accepte `GNOS_INTERACT_SCENE_ARGS`
   (arguments supplémentaires passés à la scène, par exemple
   `--qualify-bar-transition=left:bottom --qualify-bar-duration-ms=10000`) et
   l’arrêt `bar-travel` capture `01g-bar-travel.png` pendant le transfert de
   coin ; le parsing des modules de Bar est toléré vide pendant le transit.

## Consequences

- `shell_field_paint.rs` (`bar_travel_members`, deux tests :
  `the_travelling_rails_arms_join_the_frame_as_one_material_piece`,
  `the_field_material_cache_follows_the_travelling_arms`),
  `scene_runtime.rs` (membres de transition, condition de peinture plate),
  harnais.
- Imbriqué `bar-travel` (`left:bottom`, 10 s) : `GNOS_UX_TOPO_TRANSITION`
  `SourceSlide`/`CornerTransfer` (armes gauche+bas) puis `GNOS_UX_SHELL_FIELD
  members=2/3 edge_loops=1 continuous=true`, `BAR_TRAVEL_CAPTURE_OK`,
  capture `docs/evidence/bar-travel/01g-bar-travel.png` ; le cadre et les deux
  armes partagent la matière teintée/verre/grain/contour.
- Coût mesuré sur le transit 900 ms (`GNOS_UX_QUALIFY_PERF=1`) :
  `GNOS_UX_FRAME_STATS frames=56 interval_ms_median=7.9 p95=35.0 max=67.8
  fps_median=126.7` ; pas de shader GPU (image CPU en cache à la résolution
  logique), limite déjà connue de V-009.
- Limites V-009 restantes : pas de shader GPU, alpha des ombres native
  conservé, couleurs hors tokens inchangées.
