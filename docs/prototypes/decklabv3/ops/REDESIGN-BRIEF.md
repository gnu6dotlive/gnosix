# Refonte des composants — brief

**Date :** 2026-12-10. **Signalement :** I6 / `DL-006`. **Périmètre :** les composants visibles du
labo v3, comparés aux contrats `gnosix.ds` et à `caelestia` (pour mesurer l'écart, pas pour imiter).
**But :** sortir la grammaire des contrôles de Material 3 de base et de caelestia-shell, sans casser
la matière ni les contrôles mesurés.

## 1. Inventaire

Les composants sont dans `v3:template.html:68` à `v3:template.html:230` et dans
`v3:src/render/settings.js:51`. Les jetons sont dans `v3:src/render/tokens.js:4`.

| Famille | Où | Forme actuelle | Ce qu'elle dit |
|---|---|---|---|
| Bouton de module / ligne de menu | `.eb`, `.mi` | fond transparent, rayon 8, survol `surface-2` + `outline` 2 px | Material « text button » |
| Bouton de panneau / segment | `.btn`, `.seg [role=radio]` | primaire plein ou pilule segmentée | Material « filled button » / « segmented button » |
| Interrupteur | `.sw i`, `.ssw i` | piste 34×20, pastille 14, rayon 10 | Material 3 switch |
| Glissière | `.rng input` | `input[type=range]` natif, `accent-color` | contrôle du navigateur, pas une matière |
| Puces / étiquettes | `.st`, `.lab`, `.badge`, `.count` | pilule 999 px, texte 11 px | Material « assist chip » / badge |
| Barre de titre de groupe | `.gtab` | onglet plat, `aria-selected` en fond | onglets de navigateur |
| Carte du Deck | `.deck .card` | rayon 5, nom 11 px, icône | proche de la carte à jouer (v2) |
| Surface | `.panel`, `.envelope`, `.sheet`, `.appstack` | rayon 18, un seul bloc extrudé | la matière Gnosix |
| Focus | `:focus-visible` | `outline: 2px solid var(--primary)` | anneau générique |
| Séparateurs | aucun dans la v3 | — | la v3 a déjà supprimé le trait `sep` de la v2 |
| Typographie | `var(--sans)`, `var(--mono)` | 11 / 12,5 / 14 / 16 px | échelle courte, non ratifiée |

**Ce qui est déjà bon, et qu'il ne faut pas perdre :** un seul bloc de matière par surface, pas de
bordure indépendante, pas de transition CSS, pas d'ombre portée générique, des rayons nommés
(`r-card`, `r-control`, `r-surface`), et des contrôles dont la taille est mesurée par la topologie
(`v3:src/render/settings.js:59`).

## 2. Diagnostic : ce qui fait « Material 3 »

1. **L'interrupteur.** Piste ovale, pastille ronde, glissement horizontal : c'est la forme M3, et
   caelestia la reprend avec `StateLayer` et `radiusMorph` (`cael:shell/components/controls/ButtonBase.qml:1`).
2. **Le segmenté.** Fond `surface-2`, sélection en pilule pleine avec un liseré : la « segmented
   button » M3. Le contrôle est bon (radiogroup ARIA) ; c'est la forme qui parle M3.
3. **Le bouton plein.** `.btn` est un rectangle primaire avec texte `on-primary` : la « filled
   button ». Il n'a pas de matière ; il flotte sur la surface.
4. **Les puces.** `.st` et `.lab` sont des pilules 999 px, forme M3 par défaut.
5. **La glissière.** `accent-color` laisse le navigateur dessiner la piste et le pouce ; aucune
   continuité avec les rayons et la lumière de la matière.
6. **L'anneau de focus.** `outline` 2 px est un trait indépendant ; gnosix.ds demande que la
   courbure et le trait soient **une** autorité, pas un contour posé par-dessus (`ds:core/ENVELOPE.md:1`).
7. **La palette.** `primary #c2c1ff`, `tertiary #f5b2e0`, fond `#0b0b0e` : une palette violette de
   laboratoire, pas les familles `gnosix.ds` (Anthracite, Shell White, Signal Orange, Beret Green,
   Royal Blue), et pas la typographie Space Grotesk / IBM Plex Mono (`ds:core/TOKENS.json:1`).
8. **Les icônes.** Tabler, comme le shell ; ce n'est pas un écart.

**Ce qui rappelle caelestia** : la pastille d'interrupteur, le segmenté, les puces, et une certaine
idée du « state layer » (fond de survol). caelestia utilise Material Symbols Rounded
(`cael:shell/README.md:305`) ; le labo utilise Tabler, donc l'écart est dans la **forme**, pas dans
l'icône.

## 3. Trois directions de langage visuel

Chacune doit rester compatible avec : une seule matière, pas de fondu, des cibles 24/32 px, le
contraste AA, et les jetons comme seule source.

### Direction A — « Matière et congé » (recommandée)

Le contrôle n'est pas un objet posé sur la matière : c'est une **modification locale** de la matière.
- L'interrupteur devient une **encoche** qui coulisse dans une rainure ; l'état « marche » est une
  lumière au fond de l'encoche, pas une pastille verte.
- Le segmenté devient une **découpe** : la sélection est un creux, pas un bouton plein.
- Le bouton primaire est une **bosse** avec un liseré de lumière sur le côté éclairé ; le texte reste
  le texte.
- La glissière est une **gorge** avec un cran ; le pouce est un bloc de la matière, pas un cercle.
- Les puces sont des **grains** (rayon `r-card`, pas 999 px) ou du texte avec un filet de 1 px.
- Le focus est un **congé éclairé** : on épaissit la lumière du bord, pas un `outline` ajouté.

**Pour :** c'est la seule direction qui prolonge vraiment la thèse du labo (une matière, des
extrusions) et qui se distingue de M3 et de caelestia. **Contre :** demande de modéliser la lumière
et les creux (coût de rendu, tests de contraste). **Risque :** devenir « skeuomorphique » si la
lumière est trop littérale.

### Direction B — « Chrome discret »

Une grammaire d'outil, presque imprimée.
- Traits de 1 px, rayons 2–4 px, pas de pilules.
- Cartes ivoire (`ivory` existe déjà) pour les surfaces de contenu ; le chrome reste anthracite.
- Interrupteur = case à cocher carrée avec un trait ; segmenté = onglets à filet bas.
- Typographie : Space Grotesk, chiffres tabulaires pour les valeurs.
- Focus : un filet de 2 px qui **remplace** le bord, pas qui s'ajoute.

**Pour :** très lisible, très stable, facile à mesurer. **Contre :** moins « Gnosix » ; risque de
ressembler à un panneau de réglages générique. **Risque :** les traits multiples que gnosix.ds
interdit (`SUR-002` : un seul chemin, un seul propriétaire).

### Direction C — « Instrument »

Un langage de console, pour les pages avancées (Fenêtres, Mouvements, Contrôles).
- Étiquettes en mono, valeurs tabulaires, échelles graduées.
- Segmenté = barre de crans ; glissière = fader à crans ; interrupteur = levier à deux positions.
- La matière reste le fond ; les contrôles sont des **instruments** posés dessus.
- Focus : un halo de la couleur primaire, jamais un rectangle.

**Pour :** excellent pour les pages labo et les valeurs numériques. **Contre :** trop lourd pour les
24 pages des Réglages ; à réserver. **Risque :** deux grammaires dans le même panneau.

**Recommandation :** A comme langue principale, C comme **variante locale** pour les pages
« labo » (`Fenêtres`, `Mouvements`, `Contrôles`), B comme garde-fou de lisibilité. Une seule
direction doit être ratifiée avant la tranche 8r (`Q-08`).

## 4. Ce qui doit être décidé

- **La palette** : garder la palette violette du labo (elle distingue le labo du shell) ou passer aux
  familles `gnosix.ds` ? Recommandation : garder une palette de labo **dérivée** des familles
  (Anthracite + un accent), pour que le portage soit une traduction, pas une rupture.
- **La typographie** : Space Grotesk est le contrat ; le labo charge `var(--sans)`. Vérifier la
  police réellement chargée et la fixer.
- **Les rayons** : `r-card` 5, `r-control` 8, `r-surface` 18. La refonte doit-elle réduire
  `r-control` (plus « matière ») ou l'augmenter (plus « bouton ») ?
- **Les icônes** : Tabler reste ; ne pas mélanger avec Material Symbols.
- **Les états** : Focus, survol, pressé, désactivé, sélectionné, armé. Aujourd'hui, plusieurs sont
  confondus (fond + liseré). Il faut une **grammaire d'état** unique.

**Résolu pour 8r (2026-12-10).** Palette Anthracite + Orange Signal ; rayons carte/contrôle/surface
6/6/20 px ; Space Grotesk réellement disponible ; IBM Plex Mono réservé aux pages Instrument.

## 5. Comment le mesurer

1. **Contraste** : les 8 paires de `v3:src/render/tokens.js:10` restent la base ; toute nouvelle paire
   entre dans `CONTRAST_PAIRS` et dans le test.
2. **Cibles** : 24 px pour une ligne de menu, 32 px pour un contrôle principal (déjà vérifié par
   `v3:src/render/view.js:554`). La refonte ne doit pas les réduire.
3. **Cohérence des jetons** : aucun couleur/rayon en dur hors de `tokens.js` ; un contrôle de la QA
   ou de `check_ops.py` peut le vérifier.
4. **Forme** : les contrôles ne changent pas la topologie quand ils changent d'état (paint) ; les
   contrôles vivants de la QA (régularité, marge, confinement) restent verts.
5. **Mouvement** : aucune transition CSS ; le mode réduit reste une image.
6. **Perception** : une revue humaine sur captures (1920×1080 et portrait), avec une grille de
   critères : hiérarchie, lisibilité, continuité de la matière, absence de « Material ».

## 6. Ce que la refonte ne doit pas faire

- Introduire une ombre portée, un dégradé de marque ou un « state layer » qui n'existe pas dans la
  matière.
- Ajouter une bordure indépendante autour d'une surface (contredit `SUR-002`).
- Changer les tailles mesurées sans refaire la mesure (la topologie en dépend).
- Mélanger deux familles d'icônes.
- Copier caelestia : il est ici un **comparateur**, pas une source d'autorité.
