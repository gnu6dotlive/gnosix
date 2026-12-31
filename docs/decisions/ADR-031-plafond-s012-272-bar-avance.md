# ADR-031 — Plafond SUR-012 ajusté à 272 contrôles (Bar et Avancé complets)

- **Status:** accepted (2026-12-30, décisions de l’opérateur : « ADR-031 :
  plafond 271 », puis correction de mesure « ADR-031 : plafond 272 »).
- **Changes:** SUR-012 — le plafond passe de **23 pages / 253 contrôles**
  (ADR-025) à **23 pages / 272 contrôles** sur les faits par défaut. Aucune
  page nouvelle.
- **Amende:** ADR-025 (plafond 253) sur le nombre de contrôles seulement ;
  ses règles de comptage et ses invariants restent en vigueur.

## Context

La maquette Agnosix des pages **Réglages › Bar** et **Réglages › Avancé**
n’était pas entièrement portée. Le portage visuel Q9 des deux pages a montré
deux écarts réels, pas des différences de fixture :

- **Bar** : la page native exposait l’ancienne projection du profil
  (`Edge`, `Always visible`, `Workspaces shown`, …) et 1 contrôle compté
  (`Lock the Bar layout`) au lieu des lignes de modules (`Bar`/`Deck`/
  `Off`, zone `Start`/`Centre`/`End`, flèches) et des 17 contrôles de la
  maquette (`Spread`, `Bar side`, `Bar thickness`, `Display`, `Reserve its
  space`, `Delay before hiding`, `Module panels`, `Open a panel`, `Hover
  delay`, `Panels snap to the corner`, `Snap distance`, `Panel glide`,
  `Modules as bumps`, `Direct manipulation`, `Budding modules`, `Drops`,
  `Cube animation`). Les lignes de modules ne sont pas comptées, comme le
  kind `Module` existant.
- **Avancé** : la page native utilisait des `Stepper` (plus/moins) et des
  `Choice` cycliques, sans les curseurs ni les segments de la maquette.
  Le portage complet passe de 11 à 14 contrôles : les 9 curseurs
  (`Fillet`, `Round`, `Margin around the cards`, `Cards’ inset from the
  edge`, `Stiffness`, `Damping`, `Mass`, `Frame thickness`, `Frame
  rounding`) et 5 segments (`Extrusion style`, `The content`, `Matter
  spring`, `Hole corners`, `Material rendering`), en ajoutant les champs
  persistés `extrude_style`, `extrude_content` et `matter_render`.

Mesure exacte sur les faits par défaut :
`253 − 1 (anciennement Bar) + 17 (Bar) + 3 (Avancé) = 272`.

La première décision opérateur retenait 271 sur une décomposition erronée
(16 contrôles Bar) ; la correction à 272 a été soumise et acceptée avant
de modifier le ratchet.

## Decision

1. **Plafond SUR-012 : 23 pages / 272 contrôles** sur les faits par défaut.
   `SETTINGS_CONTROLS_RATCHET = 272`.
2. **Décomposition :** Avancé +3, Bar −1 +17 ; les lignes `ModuleRow` de
   modules ne sont pas comptées (comme le kind `Module` existant), tandis
   que les autres contrôles de la page Bar restent comptés par kind
   (`Segment`, `Slider`, `Toggle`), comme sur les autres pages.
3. **Aucun autre contrôle n’est ajouté** sur les pages existantes sans un
   nouvel ADR SUR-012.
4. Les pages Bar et Avancé utilisent le layout à lignes flex de la maquette
   (`layout_deck`, contrôles à droite ou dessous, aide repliée dans la
   colonne du libellé) et les largeurs de segments mesurées en Space Grotesk
   Medium 12,5 px.

## Consequences

- Les paires Q9 `reglages-bar` et `reglages-advanced` passent en pleine
  image, rail, nav et crop de page (preuves dans
  `docs/evidence/q9-v2/reglages-bar/` et
  `docs/evidence/q9-v2/reglages-advanced/`).
- Les nouveaux champs `SurfacePrefs.bar`,
  `SurfacePrefs.extrude_style`, `extrude_content` et `matter_render` sont
  validés, persistés et relus ; leur consommation complète par le rendu
  (négociation de la Bar, styles d’extrusion, rendu WebGL/SVG) reste
  ouverte et documentée dans l’audit de parité.
- Le placement `Deck` d’un module de Bar arbitraire et le module labo
  `Clipboard` ne sont pas inventés côté natif : l’action `ModulePlace(_, 1)`
  renvoie `None` et la ligne `Clipboard` reste inerte hors de sa zone.
