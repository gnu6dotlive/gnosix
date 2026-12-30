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
