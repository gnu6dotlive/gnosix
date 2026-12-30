# ADR-022 — Matière hors champ : loi matière sur photo (V-009)

- **Status:** accepted (2026-12-30 : le chemin photo du wallpaper applique la
  même loi matière que le fond analytique `lueur`).
- **Keeps:** SUR-012 — aucune page ni aucun contrôle de Réglages en plus
  (21 pages / 123 contrôles sur les faits par défaut).

## Context

V-009 notait que la loi matière (`edge_light_bp`, `light_pct`/angle,
`grain_bp`, `glass_px`, teinte/opacité, flou) n’était rendue que sur le fond
par défaut `lueur` : avec une photo de fond, `shell_field_paint::paint` ne
peignait que la couleur de surface et la ligne de contour, sans lumière,
verre ni grain. La photo préparée par `wallpaper::prepare` est déjà au format
de sortie (image PNG mise en cache par taille et fit).

## Decision

1. **Source photo dans le cache matière** : `ShellFieldCache::material_image_photo`
   accepte une `image::RgbaImage` et sa clé de source ; la clé du cache
   matière inclut la clé de la photo (chemin préparé + taille de sortie), de
   sorte qu’un changement de photo ou de taille invalide l’image.
2. **Même loi** : `MaterialLook` est inchangée ; le fond procédural
   `wallpaper_at` est remplacé par l’échantillon de la photo (coordonnées
   décalées par le verre, bornées) ; `saturate3`, la teinte/opacité, la
   lumière directionnelle, le grain PCG et la ligne de contour s’appliquent
   comme sur `lueur`. Un flou séparable (rayon `matBlur`, borné 0–48 px) est
   calculé une fois par image en cache pour la photo vue à travers la matière.
3. **Chemin scène** : `SceneHost::wallpaper_material_photo(viewport)` lit la
   photo préparée (`desktop_state.wallpaper_key`), la redimensionne à la
   taille de sortie si besoin et la met en cache par clé
   `(chemin@WxH)` ; le champ shell l’utilise quand une photo est en force
   (`uses_default_wallpaper()` faux) et garde `None` (repli `paint` couleur +
   contour) si le décodage échoue. Le creux reste transparent : la photo
   posée par la couche bureau apparaît nette dans le creux.
4. **Harnais** : `tools/nested-interact.sh` accepte
   `GNOS_INTERACT_WALLPAPER` (écrit `wallpaper.json` dans le XDG isolé) et
   l’arrêt `matiere-photo` attend `GNOS_UX_WALLPAPER … outcome=ready` puis
   capture `01f-matiere-photo.png`.

## Consequences

- `shell_field_paint.rs` (`material_image_photo`, `render_material_rgba`,
  `blurred_photo`, test photo), `scene_runtime.rs` (champ cache photo),
  `scene_runtime/desktop.rs` (`wallpaper_material_photo`), harnais.
- Vérifié en imbriqué : photo affichée nette dans le creux, matière teintée
  et floutée sur le cadre/rail, `MATIERE_PHOTO_OK` ; Q9 `matiere`, `ivoire`,
  `bureau-nu` recapturés passants (chemins par défaut inchangés).
- Limites restantes V-009 : transition de Bar (armes peintes sur le cadre nu)
  hors champ matière ; pas de shader GPU (image CPU mise en cache à la
  résolution logique) ; alpha des ombres native inchangé ; couleurs hors
  tokens inchangées.
