# Matière sur photo (V-009, ADR-022) — capture imbriquée du 2026-12-30

**Commande :**

```bash
GNOS_INTERACT_STOP=matiere-photo \
GNOS_INTERACT_WALLPAPER=/tmp/opencode/wallpaper-photo.png \
GNOS_NESTED_SURFACES_JSON='{"material":{"translucent":true,"shell_opacity_pct":70,"blur":true,"tint":"graphite","blur_radius_px":12,"edge_light_bp":80,"light_pct":60,"light_angle_deg":45,"grain_bp":6,"glass_px":12}}' \
  tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais pose `wallpaper.json` (photo, fit cover) dans le XDG isolé ;
la scène prépare la photo (`GNOS_UX_WALLPAPER size=916x1042 fit=Cover
outcome=ready`), puis la loi matière de la maquette s’applique sur la photo
dans le champ shell : flou de la photo vu à travers la teinte (70 %),
lumière de bord, verre, grain et ligne de contour ; le creux reste
transparent, la photo y apparaît nette. Capture `01f-matiere-photo.png` ;
sortie `MATIERE_PHOTO_OK`.

**Tests :** `shell_field_paint::tests::a_photo_wallpaper_takes_the_same_material_law`
(photo vs fond procédural, creux transparent, opacité 100 % cache la photo
sous la teinte, lumière/verre/grain agissent, flou borné) ; suite
`gnos-ux-gpui --lib --features component-lab` : **1122 passés, 1 ignoré**.

**Q9 v2 non-régression (captures par défaut inchangées) :** `matiere`
PASS (`mae=0.0100`/`changed=0.0315`/`luma=0.0098`), `ivoire` PASS
(`0.0074`/`0.0387`/`0.0072`), `bureau-nu` PASS
(`0.0093`/`0.0273`/`0.0092`).
