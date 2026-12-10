# Revue v3 — 03 · Accessibilité (decklabv2)

**Référentiel :** WCAG 2.1 AA, rapporté à un shell de bureau.
**Date :** 2026-12-09.

**Méthode :**
- lecture de `template.html` et de `src/ui/*.js` ;
- un balayage automatique dans le navigateur headless, sur le bureau, les Réglages et l'AppStack : noms accessibles, tailles de cible, contraste approché, rôles ARIA, ordre de Tab.

**Limites :**
- aucun lecteur d'écran n'a été passé ;
- le contraste des couleurs `color-mix()` n'est qu'approché, et doit être remesuré en v3.

## Synthèse

Le labo a un bon squelette : un graphe de focus aux flèches, Échap qui rend le focus, un focus visible et un mouvement réduit qui suit l'OS. En revanche, il n'expose presque aucune **sémantique** : un seul rôle ARIA (`switch`) dans tout le labo, des menus sans rôle et des onglets sans `tablist`. Le shell revendique « l'accessibilité mécanique » (traversée, focus, noms AT-SPI bornés). La v3 doit donc sortir les rôles du même modèle que le graphe de focus.

| | Nombre |
|---|---|
| Bloquants | 3 |
| Majeurs | 5 |
| Mineurs | 4 |

## Constats

### Perceptible
| # | Constat | Critère | Gravité | Proposition |
|---|---|---|---|---|
| P1 | 18 textes du bureau sont sous 11 px (26 dans les Réglages, 82 dans l'AppStack) : légendes des cartes, onglets, `small`, coins des cartes. | 1.4.4 / lisibilité | 🟡 | Une échelle de texte en jetons, avec un plancher de 11 px pour le texte et 12,5 px pour une action. Les coins des cartes sont décoratifs, et donc `aria-hidden`. |
| P2 | Textes atténués par `opacity` (onglets à 0,62, `small`, en-têtes de catégorie `h5` en `color-mix` à 55 %). Mesure approchée, à confirmer. | 1.4.3 | 🟡 | En v3, aucune atténuation par `opacity` : des couleurs `--ink-2` et `--ink-3` mesurées à 4,5:1 ou plus sur `--surface`, avec un contrôle de contraste dans la QA. |
| P3 | La cache en paquet et les tranches de couleur portent l'information « quelle application » par la couleur seule. | 1.4.1 | 🟡 | Toujours une icône, et le nom dans l'étiquette. La couleur reste un renfort. |

### Utilisable
| # | Constat | Critère | Gravité | Proposition |
|---|---|---|---|---|
| U1 | Cibles trop petites : les points des espaces dans la Bar font 8 px (5 sur le bureau), les entrées de navigation des Réglages font environ 21 px de haut (47 cibles sous 24 px dans les Réglages), et les jetons des modules font 24 px et se chevauchent. | 2.5.5 (2.5.8 en WCAG 2.2) | 🔴 | 24 px au minimum, 32 px pour les cibles principales. La zone sûre de chaque entité est déclarée dans la topologie, qui la protège (pas de chevauchement). |
| U2 | Tab et le graphe aux flèches sont deux ordres concurrents. Tab passe par `superBtn`, puis les modules de la Bar, puis les points des espaces. Les flèches suivent le graphe `focusNodes`. Les deux peuvent diverger. | 2.4.3 | 🟡 | Un seul ordre, issu de la topologie : Tab et Maj+Tab passent d'une région à l'autre (Bar, Deck, surface ouverte, fenêtres), les flèches se déplacent à l'intérieur d'une région, comme BAR-02B dans le shell. |
| U3 | La fiche ouverte à la souris ne se ferme pas avec Échap tant que le clavier reste sur une carte (audit 03, B1). | 2.1.1 | 🔴 | Échap ferme d'abord la surface ouverte la plus haute, puis rend le focus. Une seule pile de surfaces par sortie. |
| U4 | Les surfaces au délai (`idle` 3 s, OSD 1,3 s) se ferment sans laisser de répit ; un utilisateur lent perd la fiche. | 2.2.1 | 🟢 | Le délai se suspend tant que le pointeur ou le clavier est dans la surface (c'est déjà en partie le cas), et la page Comportement permet de l'allonger. |
| U5 | Le focus visible est désactivé sur `[data-fk]` (`outline:none`) au profit de l'anneau du shell (`kfocus`). Il disparaît si `shellRing` est éteint. | 2.4.7 | 🟡 | L'anneau du shell est le seul indicateur, et il est toujours dessiné quand le clavier est l'origine du focus. Éteindre `shellRing` ne doit pas l'enlever. |

### Compréhensible
| # | Constat | Critère | Gravité | Proposition |
|---|---|---|---|---|
| C1 | Les pages « en construction » des Réglages sont bien annoncées (D02). | — | ✅ | Garder. |
| C2 | Les commutateurs (`.sw`) n'ont pas de nom : le libellé de la ligne n'y est pas relié. | 3.3.2 / 4.1.2 | 🟡 | `aria-labelledby` vers le libellé de la ligne, que `srow` génère. |

### Robuste
| # | Constat | Critère | Gravité | Proposition |
|---|---|---|---|---|
| R1 | Un seul rôle dans tout le labo (`switch`). La fiche n'est pas un `menu`, ses lignes ne sont pas des `menuitem`, les onglets de l'enveloppe et la navigation des Réglages ne sont pas des `tablist` ou `tab`, et les surfaces ne sont pas des `dialog` ou `region`. | 4.1.2 | 🔴 | Le rôle appartient au **type d'entité** de la scène (fiche → `menu`, enveloppe → `tablist` plus `tabpanel`, panneau → `dialog` non modal, carte → `button` avec son état « armée » ou « rangée »). Le moteur de rendu le projette, il ne l'invente pas : c'est le même principe que le contrat in.gnu6. |
| R2 | Le module d'état de la Bar (Wi-Fi, BT, volume, batterie) n'est qu'un bouton d'icônes, sans nom. | 4.1.2 | 🟢 | Un nom composé : « Wi-Fi gnu6-lab, Bluetooth activé, volume 62 %, secteur ». |
| R3 | Les cartes et les tuiles n'annoncent pas leur état (armée, locale à cet écran, rangée, nombre dans la pile). | 4.1.2 | 🟢 | `aria-description` venant du modèle de la carte. |

## Clavier : tableau cible pour la v3

| Région | Tab | Flèches | Entrée / Espace | Échap |
|---|---|---|---|---|
| Bar | entre dans la Bar | module suivant ou précédent ; Maj+flèches réordonnent | ouvre le panneau du module | rend le focus |
| Enveloppe | entre dans les onglets | onglet suivant (sans refermer) | — | ferme l'enveloppe |
| Deck | entre dans la main | carte suivante ; à la fin de la main, passe à la cache puis aux modules | clic de la carte ; Espace saisit | rend le focus |
| Fiche | (piège non modal) | ligne suivante | exécute | ferme, puis rend le focus à la carte |
| Fenêtres | — | movefocus (Hyprland) | — | — |

## Mouvement réduit

- **Acquis :** `P.reduced` suit `prefers-reduced-motion` jusqu'à ce que l'opérateur le règle, les ressorts se posent d'un coup et les contrats de mouvement passent en « snap » ou « short ».
- **Manque :** les `transition` CSS restantes (`#pocket`, les segments) ne sont pas toutes couvertes par la media query. En v3, aucune transition CSS : tout passe par les contrats de mouvement, qui connaissent le mode réduit.

## Priorités

1. **Les rôles viennent du modèle (R1).** C'est ce qui sépare le labo du shell, qui revendique des noms AT-SPI bornés.
2. **Les cibles et les zones sûres (U1).** Elles relèvent de la topologie : une entité déclare sa zone sûre, et la scène l'empêche de chevaucher une autre.
3. **Échap et une pile de surfaces par sortie (U3)**, puis un ordre clavier unique (U2).
