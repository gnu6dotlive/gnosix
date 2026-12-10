# decklabv2 ↔ Gnosix : la parité

**But :** decklabv2 doit être une maquette complète du shell, pour que son outillage et sa nouvelle interface passent fidèlement dans gnos.ux (`crates/gnos-ux-gpui`) et dans Gnosix. Le labo simule tout ce que le shell fait, avec les mêmes noms, les mêmes réglages et les mêmes défauts. Il ajoute ce que le labo propose de nouveau (le jeu, la cache, les contrats de mouvement, les sorties multiples), chaque ajout étant marqué comme proposition.

**Sources :**
- `docs/status/STATUS.md` (26.11 « Ardoise ») ;
- `crates/gnos-ux-gpui/src` ;
- `settings_pages.rs` (`PageId`, `Category`).

Relevé du 2026-12-09.

## Le shell, capacité par capacité

| Capacité (shell) | Dans le shell | Dans decklabv2 | Écart |
|---|---|---|---|
| Bar : bords, densité, épaisseur, ordre des modules par glisser | QUALIFIED | bord, épaisseur | densité ; réordonner les modules |
| Bar affichée au survol (BAR-03A/B) | QUALIFIED, c'est le défaut livré | **fait (tour 7)** : survol du bord, par-dessus les fenêtres, réservation en option, maintenue par popover, Réglages, clavier ou carte | — |
| Bar au clavier (BAR-02B) | SOURCE-QUALIFIED | focus du curseur et graphe | les flèches entre modules, Maj+flèches pour réordonner, rendu au bout de 30 s |
| Deck : vague, épingles, AppStack, se cacher, une matière ou une forme à part, bord | QUALIFIED | oui, et plus (le jeu) | forme à part (16 px du bord) |
| Panneau du Deck : Réglages et AppStack dans la même enveloppe (DECK-PANEL-01) | QUALIFIED | surfaces séparées | une enveloppe dont le contenu change par redimensionnement |
| AppStack : rail des catégories, modes `@`, Maj+Tab | QUALIFIED | catégories, recherche | rail à gauche, modes `@`, compteurs |
| Dictée : carte du micro, bulle (suit le pointeur, sur la carte, ou dans un coin) | QUALIFIED | carte du micro | la bulle et ses trois formes |
| Utilitaires et OSD : NPD, rester éveillé, micro, Wi-Fi, BT, luminosité, volume | QUALIFIED | état et OSD sommaires | le panneau complet, rester éveillé, luminosité DDC |
| Session : verrouiller, veille, fermer la session, redémarrer, éteindre, actions lourdes à confirmer, bloqueurs | QUALIFIED | menu de session | maintien des actions lourdes, bloqueurs |
| Tableau de bord : calendrier, média MPRIS, ressources | QUALIFIED | popover de l'horloge | média et ressources |
| Espaces : gestionnaire avec vignettes vivantes | QUALIFIED | popover des espaces | les vignettes |
| Notifications : centre, règles par app, NPD | PROVEN | liste | règles par app, regroupement |
| Tray : menus | SOURCE-QUALIFIED | 3 entrées | menus des éléments |
| Verrouillage : PAM, verrouillage à l'inactivité | QUALIFIED | écran de verrouillage | réglages d'inactivité |
| Bureau : fond d'écran, modules (horloge, visualiseur audio) par sortie | QUALIFIED | fond d'écran | modules du bureau |
| Multi-sorties | PROVEN | **fait (tour 6–7)** : espace par sortie, traversées | — |
| Réglages : 20 pages en 5 catégories | QUALIFIED | 6 onglets du labo | la structure entière (ci-dessous) |

## Les Réglages du shell (`PageId`, par `Category`)

| Catégorie | Pages | Dans decklabv2 aujourd'hui |
|---|---|---|
| Apparence | Apparence, Fond d'écran et style | — |
| Connectivité | Réseau, Bluetooth | — |
| Système | Affichage, Audio, Alimentation, Mises à jour, Langue et région, Verrouillage, Applications, Notifications | Langue |
| Shell | Bar, Deck, Surfaces, Comportement, Dictée, Extensions, Avancé | Deck, Surfaces, Fenêtres |
| À propos | À propos | — |

Les pages propres au labo (Mouvements, Contrôles, Hyprland) n'ont pas d'équivalent dans le shell. Ce sont des propositions : elles iraient dans Shell › Mouvements et Système › Raccourcis.

Avec deux sorties, la page **Affichage** a enfin quelque chose à montrer : la disposition des moniteurs, la résolution, la fréquence, l'échelle et la rotation. Elle propose « conserver ou annuler » (DISPLAY-02), et chaque sortie y est désignée par sa description (fabricant, modèle, numéro de série), pas par son port.

## Ordre proposé

1. **Réglages à la structure du shell.** Les 5 catégories et les 20 pages. Les pages que le labo ne simule pas encore disent « en construction » et nomment ce qu'elles attendent, comme le fait le shell (D02).
2. **La recomposition des panneaux de modules** (décision de l'opérateur, maquettes : panneau par module, enveloppe unique, rail de tuiles). Les trois deviennent un réglage, puisque Gnosix est un environnement configurable ; il reste à choisir le défaut.
3. Remplir les panneaux : tableau de bord, utilitaires, centre de notifications, espaces avec vignettes, session avec maintien.
4. La bulle de dictée, l'AppStack v2 (rail, modes `@`), la Bar au clavier et le réordonnancement des modules.
5. Le bureau : ses modules sur chaque sortie.

Chaque tranche aura ses assertions QA, et le contrôle i18n restera vert.
