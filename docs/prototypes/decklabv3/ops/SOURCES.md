# Sources

**Date de consultation :** 2026-12-10, sauf mention contraire. **Classe :** `SOURCE-QUALIFIÉ` pour les
sources externes ; `QUALIFIÉ` pour les contrats locaux, lus dans le dépôt et non recopiés.

## Sources externes

| # | Titre | URL | Date / version | Ce qu'elle établit | Usage ici |
|---|---|---|---|---|---|
| S1 | Hyprland Wiki — Dispatchers | https://wiki.hypr.land/configuring/core/dispatchers/ | page modifiée 2026-12-09 | Les dispatchers de groupe : `togglegroup`, `changegroupactive`, `moveintogroup`, `moveoutofgroup`, `movewindoworgroup` ; les groupes à onglets. | Justifie le modèle de `CAP-16` et les touches de `v3:src/wm/wm.js:706`. |
| S2 | Hyprland Wiki — Config options | https://wiki.hypr.land/configuring/core/config-options/ | page modifiée 2026-12-09 | La page documente les options de configuration hors layout. | Contexte des options du wm ; les clés exactes du labo sont celles de `v3:src/wm/hyprconf.js:1` (QUALIFIÉ local), pas une citation de la page. |
| S3 | W3C WAI-ARIA APG — Dialog (Modal) Pattern | https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/ | © 2026 W3C, consulté 2026-12-10 | Un dialogue modal rend le contenu extérieur inerte ; Échap le ferme ; à la fermeture, le focus revient à l'élément qui l'a ouvert ; `aria-modal` ne se pose que si le comportement est réellement modal. | Modèle cible de `FOCUS-AUDIT.md` ; la mise en garde sur `aria-modal` explique pourquoi la v3 ne le pose pas partout. |
| S4 | W3C WAI-ARIA APG — Menu Button Pattern | https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/ | © 2026 W3C, consulté 2026-12-10 | Un bouton ouvre un menu ; Entrée/Espace ouvrent et placent le focus sur le premier item ; `aria-haspopup` et `aria-expanded`. | Justifie l'ouverture de la fiche et de l'enveloppe au clavier (`v3:src/render/main.js:276`). |
| S5 | W3C WAI-ARIA APG — Disclosure (Show/Hide) Pattern | https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/ | © 2026 W3C, consulté 2026-12-10 | Un bouton disclosure porte `aria-expanded` ; le contenu est montré/caché par le bouton. | Modèle des panneaux de la Bar si l'on retire les onglets (`Q-04`). |
| S6 | freedesktop.org — Desktop Notifications Specification | https://specifications.freedesktop.org/notification-spec/latest/ | version 1.3, publication 2024-08-18 | Un standard de service de notifications asynchrones (`org.freedesktop.Notifications`) ; il ne définit pas de centre de notifications. | Frontière de `CAP-20` : le shell est le service (`shell:docs/status/STATUS.md:31`), le centre du labo est une simulation. |
| S7 | IBM Carbon Design System — Toggle | https://carbondesignsystem.com/components/toggle/usage/ | dernière mise à jour 2026-09-30 | Un interrupteur binaire, avec label et texte d'état, clavier Entrée/Espace, états on/off/focus/disabled. | Comparateur de la refonte (`DL-006`) : Carbon nomme l'état, le labo ne le fait pas encore. |

**Ce que ces sources ne disent pas.** Aucune ne prescrit l'apparence du labo, ni sa matière, ni ses
contrôles. Elles établissent des **contrats de comportement** (dispatchers, dialogue, menu, disclosure,
service de notifications) et un **comparateur** (Carbon). Les décisions de forme restent à l'opérateur
(`Q-08`).

## Contrats locaux (QUALIFIÉ, pas SOURCE-QUALIFIÉ)

| # | Contrat | Chemin | Ce qu'il établit | Usage |
|---|---|---|---|---|
| L1 | gnosix.ds — jetons | `ds:core/TOKENS.json:1` | Anthracite, Shell White, Signal Orange, Beret Green, Royal Blue ; Space Grotesk + IBM Plex Mono ; poids et features. | Diagnostic de la palette et de la typographie (`REDESIGN-BRIEF.md`). |
| L2 | gnosix.ds — visuel | `ds:core/VISUAL.md:1` | Familles de matière, chrome, profondeur, mouvement ; une seule famille de display. | Principes de la refonte. |
| L3 | gnosix.ds — enveloppe | `ds:core/ENVELOPE.md:1` | Une seule frontière canonique, une seule peinture, une seule autorité de courbure, pas de primitive de transition résidente. | Interdit une bordure indépendante ou un `outline` ajouté (`DL-006`). |
| L4 | gnosix.ds — composants | `ds:core/COMPONENTS.json:1` | Les composants sont déclarés par rôles, états, jetons et accessibilité ; le style est projeté. | Cible d'un inventaire de composants. |
| L5 | caelestia — bouton de base | `cael:shell/components/controls/ButtonBase.qml:1` | `ButtonType`, `radiusMorph`, `StateLayer` : une grammaire de bouton à state layer et rayon morphique. | Comparateur de ce qui « fait caelestia ». |
| L6 | caelestia — icônes | `cael:shell/README.md:305` | Material Symbols Rounded. | Le labo utilise Tabler : l'écart est dans la forme, pas dans l'icône. |
| L7 | Le shell — frontière des affirmations | `shell:docs/status/STATUS.md:26` | Ce que le shell revendique (Bar, Deck, AppStack, notifications, session, Réglages, langues…) et ses obligations ouvertes. | Frontière de `STATUS.md`, `CAPABILITY_MATRIX.md` et `RISKS.md`. |

## Ce qui n'a pas été consulté, et pourquoi

- **La documentation Hyprland des binds** (syntaxe `bind =`) n'a pas été ouverte séparément : les
  dispatchers et les options suffisent aux affirmations de cette suite ; la table du labo est lue dans
  `v3:src/controls/controls.js:1`.
- **Les centres de notifications de GNOME/KDE** n'ont pas été ouverts : la spec freedesktop établit le
  service, pas une convention de centre ; toute affirmation sur un « centre Wayland » resterait une
  HYPOTHÈSE.
- **Les systèmes de design autres que Carbon** n'ont pas été consultés : Carbon suffit comme
  comparateur non-Material ; en ajouter un second sans besoin serait du remplissage.
