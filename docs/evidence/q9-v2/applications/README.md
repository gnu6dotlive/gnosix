# Q9 v2 — paire `applications` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state applications \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre l’AppStack depuis son jeton Applications du Deck
(`GNOS_INTERACT_STOP=applications`, capture `08c-appstack.png`) ; la maquette
clique `.deck [data-entity="card.main.module.apps"]`, attend `.appstack` puis
écarte le pointeur. L’état web garde `reducedMotion: always`.

**Alignement de fixture :** la fixture de référence contient 10 applications
d’exemple en deux sections (6 + 4). Pour comparer la même forme de grille, le
config isolé du harnais retire les autres entrées par la préférence native
`appstack.hidden_apps` (`GNOS_INTERACT_KEEP_APPS` : `0ad`,
`org.gnome.design.AppIconPreview`, `ai.storyteller.artcraft-launcher`,
`blender`, `blueman-manager`, `btop`, `io.github.Faugus.faugus-launcher`,
`com.github.Alcaro.Flips`, `com.mitchellh.ghostty`, `gnusnip`). C’est un
réglage de capture, pas le défaut produit : sur la machine réelle les 23
applications installées remplissent la grille et le corps plafonne à 70 % de
la hauteur utile avant défilement.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019496** | **0.055316** | **0.018897** | **pass** |
| rail gauche 60×1042 | **0.010049** | **0.032422** | **0.010049** | **pass** |

Ce qui a été aligné pour cette paire :

- l’AppStack quitte l’ancienne enveloppe qui élargissait et repliait la
  rangée du Deck : c’est désormais le panneau flottant Agnosix au-dessus du
  Deck inchangé (même matière de shell, membre du champ à coins 10 px,
  chevauchement de 4 px sur la base du Deck pour une seule couture) ;
- en-tête « Applications » 16 px semigras + bouton croix 32×32 (actif : un
  clic ferme le panneau), champ de recherche 40 px dans le puits `#0d1013`
  à coins 6 px avec loupe 18 px, anneau primaire 2 px au focus, placeholder
  « Search for an application » et raccourci `Ctrl Space` ;
- rail de catégories à gauche : entrées 32 px espacées de 2 px, puits et
  texte primaire pour l’entrée courante, suits ♦ ♠ ♥ ♣, pas de colonne de
  compteur réservée hors recherche ;
- grille d’appcards 76×97 (pas 82 px, gap 6 px) : face ivoire 48×67 à coins
  5 px, bord `#a1a6ad`, ombre 0 3 10, pastille colorée 24 px, nom 11 px
  centré avec ellipse, marques 18×18 en haut à droite ; en-têtes de section
  11 px semigras `ink-2` ; le corps est le plus grand des deux contenus
  (rail, grille) plafonné à 70 % de la hauteur du trou ;
- le catalogue des catégories du rail ne liste plus que celles des
  applications visibles (les applications masquées ne laissent plus de
  catégories vides) ;
- le module Applications reste visible dans la rangée du Deck pendant que le
  panneau est ouvert, et le champ de recherche vit dans le panneau au lieu
  d’étirer la rangée.

**Écarts résiduels documentés :** la nav de catégories native garde les neuf
catégories freedesktop contre les quatre familles + « ★ Jokers » de la
maquette, et les macros/Jokers ne sont pas encore portées
(`PORTAGE-MAQUETTE.md §3`) ; les pastilles affichent l’icône installée de
l’application sur une couleur dérivée de l’entrée, là où la fixture montre
ses glyphes Tabler et ses noms d’exemple ; les marques suivent les cartes
épinglées natives (Ghostty, Chrome…) contre les cartes armées de la fixture.

**Non-régression (même binaire, après le panneau AppStack) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `bureau-nu` | 0.016858 | 0.039636 | 0.016662 | 0.010158 | 0.008602 |
| `bar-menu` | 0.017062 | 0.041484 | 0.016855 | 0.010674 | 0.009105 |
| `bar-edition` | 0.016898 | 0.040839 | 0.016702 | 0.011493 | 0.009933 |
| `utilities` | 0.017576 | 0.042582 | 0.017383 | 0.010698 | 0.009123 |
| `reglages` | 0.018376 | 0.065898 | 0.017769 | 0.013110 | 0.011571 |

Le harnais complet `tools/nested-interact.sh` (menu, édition, Utilities,
Réglages › Fenêtres, cache, glisser-déposer) rend `INTERACT_OK`.

**V-008 catégories et Jokers (2026-12-30)** : le rail de l’AppStack suit
désormais les **quatre suites** de la maquette — ♦ Internet, ♠ Développement,
♥ Multimédia (graphismes, jeux, médias), ♣ Système (bureau, utilitaires,
système, autres) — puis **★ Jokers** toujours en dernier. Faute d’autorité
des macros dans Gnosix, Jokers est présent, sélectionnable et vide avec le
message de repli « Aucune macro pour l’instant : l’autorité des macros de
Contrôles n’est pas portée. » ; aucune carte Joker n’est produite (limite
documentée). Tests : `categories_map_and_the_rail_lists_only_what_holds_an_application`,
`the_rail_lists_all_then_the_catalogue_s_categories_in_order`,
`jokers_is_always_last_and_selectable_empty`,
`the_jokers_scope_is_selectable_and_says_no_macro`. La paire `applications`
recapturée reste **PASS** (`mae=0.0195`, `changed=0.0553`, `luma=0.0189` ;
rail `0.0100`/`0.0324`/`0.0100`) ; les 14 autres états restent passants.
