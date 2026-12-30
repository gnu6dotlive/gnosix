# ADR-026 — V-009 : matière hybride (image CPU par défaut, shader GPU optionnel)

- **Status:** accepted (2026-12-30, décision opérateur : option « Hybride
  (CPU par défaut, GPU optionnel) »).
- **Changes:** V-009 — la loi matière reste rendue par l’image CPU en cache
  par défaut ; une voie shader GPU **optionnelle** est admise en labour
  derrière une capacité explicite, sans changer le défaut produit ni les
  paires Q9. Aucun nouveau contrôle/pages SUR-012 tant qu’un ADR dédié ne
  l’autorise pas.
- **Revue :** `docs/workstreams/AUDIT-PORTAGE-UIUX.md`.

## Contexte

La loi matière de la maquette (`matter-gl.js` / `material-law.js` : lueur,
teinte/opacité, lumière de bord directionnelle, verre, grain PCG, contour
`edge_light_bp × 22 %`) est portée en Rust dans `shell_field_paint.rs` sous
forme d’une **image CPU en cache** à la résolution logique, par forme et
préférences. Les paires Q9 `matiere` et `ivoire` passent, y compris la
matière sur photo (ADR-022), la transition de Bar (ADR-023) et les ombres
Ivory alignées sur `tokens.js`.

Le shader GPU (WebGL dans le labo / maquette) reste une limite connue : GPUI
n’expose pas aujourd’hui de pipeline shader direct pour un champ matériel
arbitraire, et ajouter une dépendance GPU au chemin par défaut exposerait le
produit à des régressions de rendu et de machine sans gain de parité mesuré.

## Décision

1. **Défaut : image CPU en cache.** Le chemin par défaut de la matière reste
   `shell_field_paint` (image CPU par forme et préférences, cache par
   résolution logique). C’est la référence Q9 et le repli garanti.
2. **GPU optionnel, hors défaut.** Une voie shader GPU pourra être ajoutée
   comme option **explicite** (capacité/capability détectée, jamais choisie
   par défaut, jamais imposée au produit), avec repli automatique sur
   l’image CPU si le GPU/la surface ne la porte pas. Elle ne doit pas
   régresser `matiere`, `ivoire`, `bureau-nu` ni la photo.
3. **Périmètre produit.** Tant qu’aucun ADR SUR-012 ne l’autorise, la voie
   GPU n’ajoute ni page ni contrôle dans Réglages ; elle reste un chantier
   d’optimisation/expérimentation interne.
4. **V-009 est clos sur le défaut** : la décision tranche le shader GPU
   (hybride, CPU par défaut), avec la limite documentée ; le chantier GPU
   optionnel est suivi séparément.

## Conséquences

- `AUDIT-PORTAGE-UIUX.md` et `AUDIT-PARITE-AGNOSIX.md` referment V-009 avec
  cette réserve explicite (pas de shader GPU par défaut ; voie optionnelle à
  ouvrir plus tard).
- Les paires Q9 `matiere`/`ivoire` restent la référence de parité ; un futur
  chemin GPU devra produire les mêmes pixels ou être comparé au CPU avec les
  mêmes seuils.

## Livraison 2026-12-30 — voie GPU optionnelle

- `shell_field_paint/material_gpu.rs` + `material_gpu.wgsl` : compute shader
  wgpu/WGSL (capacité explicite `GNOSIX_MATERIAL_GPU=1`, jamais par défaut) ;
  même loi matière que `material_pixel` (lueur, teinte/opacité, lumière de
  bord, verre, grain PCG, contour, photo lissée) ; géométrie (distance signée
  et normale au bord) préparée par le CPU, stockée en storage buffer ; sortie
  relue et convertie en BGRA droit comme le CPU. Absence d’adaptateur ou
  erreur → `GNOS_UX_MATERIAL_GPU state=fallback`, l’image CPU est peinte.
- `material_image_over` garde l’image CPU par défaut ; la clé de cache
  inclut le mode GPU (`gpu=true|false`).
- Tests `gpu_material_matches_the_cpu_law_or_falls_back` (écart max ≤ 4/255,
  moyenne ≤ 0,6/255 ; repli si pas d’adaptateur) et
  `gpu_material_is_explicit_opt_in_never_the_default`.
- Q9 recapturés : `matiere` GPU `0.009920`/`0.031096`/`0.009650` **pass**,
  `ivoire` GPU `0.006972`/`0.029511`/`0.006621` **pass**, `matiere` CPU
  défaut `0.010149`/`0.031380`/`0.009877` **pass** ; reçus
  `GNOS_UX_MATERIAL_GPU state=used path=shader` ; preuve
  `docs/evidence/v009-material-gpu/`.
