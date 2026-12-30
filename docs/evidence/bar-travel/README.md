# Bar en transit dans le champ matière (V-009, ADR-023) — 2026-12-30

**Commande (capture, transfert de coin gauche → bas, 10 s) :**

```bash
GNOS_INTERACT_STOP=bar-travel \
GNOS_INTERACT_SCENE_ARGS="--qualify-bar-transition=left:bottom --qualify-bar-duration-ms=10000" \
GNOS_NESTED_SURFACES_JSON='{"material":{"translucent":true,"shell_opacity_pct":70,"blur":true,"tint":"graphite","blur_radius_px":12,"edge_light_bp":80,"light_pct":60,"light_angle_deg":45,"grain_bp":6,"glass_px":12}}' \
  tools/nested-interact.sh <gnos-ux-scene>
```

La scène passe par `SourceSlide` puis `CornerTransfer` avec deux armes
(gauche et bas) ; le champ shell logue `members=2/3 edge_loops=1
continuous=true` et l’image matérielle couvre le cadre et les armes. La
capture `01g-bar-travel.png` montre le cadre et les deux armes de la Bar en
transit dans la même matière graphite (teinte/opacité, lumière, verre, grain,
contour), le creux restant transparent sur le fond `lueur`. Sortie harnais :
`BAR_TRAVEL_CAPTURE_OK`.

**Perf (transit 900 ms, `GNOS_UX_QUALIFY_PERF=1`) :**
`GNOS_UX_FRAME_STATS frames=56 interval_ms_median=7.9 p95=35.0 max=67.8
fps_median=126.7` — le recalcul de l’image matérielle à chaque image reste
dans le budget de mouvement (image CPU en cache, pas de shader GPU).

**Tests :**
- `shell_field_paint::tests::the_travelling_rails_arms_join_the_frame_as_one_material_piece`
  (armes gauche+bas clippées au creux, un seul composant/creux, matière shell
  dans les armes, creux transparent, arme hors creux ignorée).
- `shell_field_paint::tests::the_field_material_cache_follows_the_travelling_arms`
  (cache réutilisé à forme égale, invalidé quand une arme bouge).
