# Parité v2 → v3 — la QA de la v2 comme suite

**Date :** 2026-12-09.

**Sources :** `decklabv2/qa/run.cjs` (100 contrôles, 126 assertions avec les contrôles vivants) et
`decklabv3/qa/run.cjs` (328). La v2 est la référence de comportement ; la v3 est la réécriture.

**Méthode.** Les contrôles de la v2 sont regroupés par comportement, pas rejoués à l'identique : les deux
labos n'ont ni le même DOM ni la même API. La colonne « où » nomme le contrôle v3 qui exécute le
comportement, ou la fonction qui manque. Une ligne se met à jour quand le trou se ferme ; la suite v3
reste la partie exécutable.

Légende : ✅ couvert · ◐ partiel · ✖ absent · ⇄ divergent (une décision est nécessaire).

| Comportement (v2) | v3 | Où |
|---|---|---|
| **Session** : cube, menu fusionné au coin, cinq actions (1–8) | ✅ 8a : verrouillage réel (écran de verrouillage daté, Entrée ou bouton, bureau inerte), les quatre autres actions disent « simulé dans le labo » | QA · session |
| **Focus au pointeur** : survol, épinglage, `mouse_refocus` (9–18) | ✅ 7k : fenêtre → focus du wm, carte/module/surface → clavier ; portée tout/fenêtres/non ; une touche épingle, reprise à 8 px ; 8w : un champ de texte rempli garde le clavier où qu'il soit (`fieldHold`), un champ vide ne retient rien ; 8y : `follow_mouse` (0–3) de la v2, option du wm qui commande le curseur (`Q-22`) | QA · focus au pointeur ; tranche 8w ; tranche 8y |
| **Groupes** : Super+G, barre d'onglets, onglet suivant (19–23) | ✅ 8c : Alt+G (le Super du labo) groupe ou défait, la barre de titre devient un `tablist`, un onglet cliqué montre son membre, Alt+` / Alt+Maj+` passent d'onglet, Alt+Maj+G sort un membre ; Alt+glisser sur la barre d'onglets rejoint le groupe en direct ; la mémoire de disposition garde le groupe | QA · groupes |
| **Redimensionnement au bord** (24–25) | ✅ 8d : le bord (5 px dedans, 6 px dans l'interstice) montre le curseur et déplace la cloison en direct ; une fenêtre flottante bouge le bord saisi ; Échap ou clic droit rendent la disposition ; Alt+Ctrl+flèches au clavier ; réglage « Redimensionner au bord » (page Fenêtres) | QA · redimensionnement |
| **Déplacement de fenêtre** : aperçu exact, annulation (26, 79–82) | ✅ 7e : Alt+glisser (le Super du labo), reflow direct, Échap/clic droit rendent tout | QA · traversée de fenêtre |
| **Options et règles** : bloc signé, flottante, épinglée, règle (27–30) | ✅ 8f : la page Fenêtres règle les options du wm depuis une seule table (`wm/hyprconf.js`), édite les règles par application (flottante, taille, épinglée, espace, sans y aller ; ajout et retrait) et montre les lignes de `hyprland.conf` ; options et règles retenues ; la calculatrice s'ouvre flottante en 360×520  ; 8g : le bloc est signé (sha256), les options et les règles d'abord | QA · règles ; QA · raccourcis |
| **Deck et cache** : plier, poche, sortir, dessiner (31–39, 72, 95–97) | ✅ la pile, les vols, la fiche de cache, la carte pleine taille ; 8q (`Q-15`) : « Un paquet » ou « Une pile par app » (plafonnée, le reste dans « + », une fiche par pile), un réglage de Réglages › Deck ; `sleeve`, `spines`, `row` non portés, par décision | QA · cache ; 7f ; « tranche 8q » ; `tests/stash.test.js` |
| **Modes de carte** : rejoindre / lancer (40–41) | ✅ 8q : le mode J1 de la v2, par app ; rejoindre (défaut) suit l'ordre de `joinOrLaunch` (ici, ailleurs, la cache, une nouvelle ; la suivante si déjà au focus), lancer, Maj+clic lance ; deux éléments radio dans la fiche, la marque « + » sur la carte | QA · « tranche 8q » |
| **Fiches** : clic droit, un menu à la fois, Échap, focus (42–48, 75–78, 83–85) | ✅ clic gauche = action de la carte, **clic droit** = fiche (7i), **Maj+F10** au clavier, Échap, focus rendu ; 8w : « Fermer les surfaces quand une carte est saisie » est un réglage (activé par défaut, `Q-02`), désactivé seules les fiches se ferment ; « l'AppStack reste ouvert » : `Q-14` | QA · fiche ; 7i–7j ; tranche 8w |
| **J10** : armer ici, désarmer dans la portée, ordre commun (49–55) | ✅ 7g : `hand.arm` / `hand.disarm`, portées commune et locale, ordre commun suivi | QA · AppStack |
| **AppStack** : recherche, catégories, armement depuis la pile (v2) | ✅ 8n : tout le catalogue en cartes, recherche floue et modes `@` du shell, rail des quatre couleurs avec comptes, « Fréquentes » puis A–Z, actions de carte, porter vers la main ou le bureau, clavier 2D, texte et catégorie gardés ; glisser une carte de la main dans l'AppStack la désarme (`Q-14`, réglage activé par défaut) | QA · tranche 8n (N1–N12) |
| **Cartes-modules du Deck** : AppStack, Réglages, micro (shell DECK-MOD-01) | ✅ 7j : Réglages et Applications dans la rangée, clic pour ouvrir ; 8x : la carte Dictée, la première (l'ordre du shell), et la bulle que la v2 attendait (`Q-21` : elle grandit sans fondu) | QA · clics ; tranche 8x |
| **Deux sorties** : sortie portrait, focus au pointeur, J10 par sortie, traversées (56–63, 73–74) | ✅ ; 8k : une sortie au démarrage ; 8z : le second écran de la v2 dans Affichage, aucun, portrait, paysage ou QHD, à droite ou à gauche ; une forme changée le redimensionne sur place (`Q-23`, divergence : la v2 refait la sortie) | QA · deux sorties, 7d–7e, tranche 8z |
| **Bar au survol** : cacher, sortir, réserver (43–46, 64–69) | ✅ | QA · Bar |
| **Enveloppe** : onglets, panneaux, clavier (47–49, 53–60) | ✅ ; ◐ les actions de session (voir ligne 1). Sa place : ✅ 9d (`Q-29`), à son module, collée au coin près d'un bout, avec les deux réglages de la v2 ; la v3 la collait toujours au coin. Le glissement de la v2 n'est pas porté (`Q-30` : une coupe) | QA · enveloppe, « tranche 9d » |
| **Réglages** : 5 catégories, 23 pages, contrôles en direct (70–71, 73, 83–85) | ✅ les 23 pages sont visitées, contenues et titrées ; les pages non simulées disent ce qu'elles attendent. La rangée courante : le liseré de la v2 est remplacé (9c, `Q-26`, gnosix.ds #1) par la matière de la page, ouverte sur elle quand elle la touche | QA · Réglages, « tranche 9c » |
| **Fenêtre tenue en carte** : anneau, repli, cache, annulation (88–93) | ✅ 7f | QA · fenêtre en carte |
| **Fuzz** : 400 intentions au hasard (86) | ✅ 8e : deux couches. En node, 3 × 2 000 intentions de scène (main J10, surfaces, traversées, paint, clavier). Dans le navigateur, 400 pas d'utilisateur (clics, clic droit, touches, groupes, redimensionnement, AppStack, actions, réglages), avec après chaque pas la scène, les transactions, le wm, la main et un focus réel, et tous les contrôles vivants tous les 40 pas. La graine se règle (`QA_FUZZ_SEED`). | QA · fuzz ; `tests/fuzz.test.js` |
| **Rechargement** : disposition conservée (87) | ✅ 7h : `localStorage`, `importLayout` vérifié entier, cache recalculée | QA · mémoire |
| **Langue** fr/en (98–99) | ✅ 8b : français et anglais, la page Langue bascule et retient le choix ; la QA balaie les 23 pages et les noms accessibles, seul « Français » et × restent | QA · langue |
| **Contrôles** : table des raccourcis, enregistrement, conflits, bloc signé, adoption et libération, retouche importée (v2 `controls.js`) | ✅ 8g : une table pilote les touches du labo, la page et le bloc ; enregistrer (accord pris refusé, Échap), retirer, ajouter, rétablir ; écarts relus et classés, adopter ou libérer ; retouche montrée, importée ou réécrite, jamais écrasée ; macros, commandes et recherche : ✅ 8o ; reçus : ✅ 9b | QA · raccourcis ; `tests/controls.test.js` |
| **Macros, jokers, commandes, recherche** (v2 `controls.js`, `06-actions.js` `runMacro`, `04-panels.js`) | ✅ 8o (`Q-16`) : macros dans la table, jouées pas à pas, éditées dans Contrôles ; le joker dans la main (clic, fiche, dépôt sur le bureau) ; commandes et lanceurs éditables, simulés ; la recherche dans la table. Les reçus du bloc : ✅ 9b, chaque écriture relue dans le fichier, les six derniers dans Contrôles. La rubrique « ★ Jokers » de l'AppStack : ✅ 8u (`Q-19`), la dernière du rail, hors de « Tout » ; jouer, armer, désarmer, modifier, porter | QA · « tranche 8o », « tranche 8u » ; `tests/macros.test.js`, `tests/appstack.test.js` |
| **Inspecteur : vérifications, préréglages, réglages, JSON, aide** (v2 `09b-checks.js`, `10-inspector.js`, `00-core.js` `PRESETS`) | ✅ 8s (`Q-06` C, `Q-17`) : barre latérale (vérifications, six préréglages dont Gnosix, Master, Bar en haut) et Réglages › Labo (mouvement réduit, aide, réinitialiser, copier, JSON) ; réglages gardés. Tuiles, Éventail, Tarot et les faces sombres de « Bar en haut » : ✅ 8v (`Q-20`). « Master » entier (`follow_mouse 2`, les inactives voilées) : ✅ 8y (`Q-22`). Le modificateur (Alt, Ctrl+Alt, bouton) et les tracés (guides, chaleur, graphe du focus) : ✅ 9a (`Q-24`, `Q-25`). |
| **Toasts et notifications** : armer, désarmer, quitter ; le centre, Ne pas déranger (v2) | ✅ 8h : un toast sort du rail (un bloc de la forme), le centre est l'onglet Notifications avec un module à cloche et compte ; Ne pas déranger, durée, essai ; armer, désarmer, fermer, session simulée, conflit de raccourci notifient ; 8p (au-delà de la v2, d'après le shell) : règles par application, critique à travers « Ne pas déranger », actions, centre groupé | QA · notifications ; `tests/notify.test.js` |

## Ce qui est déjà couvert

La matière et la forme unique, les vols par contrat, la cache, l'enveloppe de la Bar, les 23 pages des
Réglages, deux sorties et leurs traversées (cartes et fenêtres), J10 et l'AppStack, la fenêtre tenue en
carte, le clic droit des fiches, la mémoire de disposition, l'accessibilité par régions, le focus au pointeur, les cartes-modules du Deck, la session, les deux langues et le budget de
forme. La suite v3 les exécute à chaque passage.

## Trous, par ordre de gêne

1. **Formes de cache** : du confort, pas un blocage (la recherche de l'AppStack est faite en 8n).
2. ~~**Macros et commandes de la v2**~~ portées en 8o (`Q-16`).

## Décisions prises (2026-12-09)

- **Clic gauche d'une carte = son action principale** (ouvrir/rejoindre) ; le clic droit ouvre la fiche, et
  Maj+F10 au clavier. Appliqué en 7j.
- **Le curseur d'abord, réglable** : le pointeur donne le clavier (fenêtres, cartes, modules, surfaces), une
  touche l'épingle, la reprise se règle (`mouseRefocus`, 8 px), la portée peut se limiter aux fenêtres.
  Appliqué en 7k.
- **Les cartes-modules du Deck** : AppStack et Réglages dans la rangée, clic pour ouvrir ; Ctrl+Espace reste
  un raccourci. Appliqué en 7j.
