# Audit 02 — Micro-animations de decklabv2

Lecture seule ; rien exécuté. « (inféré) » = déduit du code sans exécution. `T:n` = `template.html`, autres refs = `src/ui/…` sauf `springs.js`.

## 1. Moteur

`springs.js:5-22` : ressort masse unitaire, raideur `k`, amortissement `c = 2·√k·z`, sous-pas fixe 1/240 s, `dt` plafonné à 0,1 s (`:11`), paramètre `snap` pour le mouvement réduit. Pas de `prefers-reduced-motion` lu nulle part (grep vide) : seul `P.reduced` (réglage manuel « lab », `10-inspector.js:30`) agit.

Remarque : `k` pilote aussi la durée apparente (≈ 1/√k). `tempo` entre au carré (`09-frame.js:25` : `k = 260·tempo²`), `winAnimMs` aussi (`01-windows.js:58` : `300·winAnimMs²`). Les deux réglages sont indépendants : « tempo » n'agit pas sur fenêtres, flèche tenue, aperçu, cube, vols.

## 2. Ressorts (tous)

| # | Ressort | Où | k | z | Ce qu'il pilote |
|---|---|---|---|---|---|
| 1 | `dk.amt` | `09-frame.js:56` | 260·t² | .92 | vague/grossissement du Deck sous le pointeur (`02-deck.js:64`) |
| 2 | `dk.hide` | `09-frame.js:57` | 130·t² (k·.5) | .92 | repli du Deck au bord (`02-deck.js:82`) |
| 3 | `dk.us[key]` (1 par carte) | `02-deck.js:88-90` | 900·t² | 1 | position le long du bord de chaque carte (glissement des trous, réordonnancement) ; snap si `P.reduced \|\| !dt` |
| 4 | `Ext.span` | `03-surfaces.js:110`, step `09-frame.js:60` | 260·t² (×1,6 pour `discard`) | .92 | largeur d'une surface (le long du bord) |
| 5 | `Ext.ext` | idem | idem | .92 | profondeur d'extrusion : c'est **le** ressort d'ouverture/fermeture de toutes les surfaces |
| 6 | `Ext.c` | idem | idem | .92 | centre de la surface sur le bord (glisse d'une carte à l'autre) |
| 7 | `logoS` | `05-bar.js:15,19` | 900 | .62 | cube : couvercle / rotation 1/6 de tour (rebond voulu, z bas) |
| 8 | `wsOff[i]` | `01-windows.js:16,76` | 240·w² (300·.8) | 1 | décalage d'espace de travail (slide) |
| 9 | `wsFade[i]` | `01-windows.js:16,77` | 300·w² (×50 si pas de fondu) | 1 | opacité par espace (fade) ; ×50 = quasi-snap |
| 10 | `specialFade` | `01-windows.js:17,82` | 300·w² | 1 | espace spécial + voile `#specialDim` |
| 11 | `A.x/y/w/h` | `01-windows.js:47,123-124` | 300·w² | .95 | géométrie de chaque fenêtre ; snap si `moving` (Super+glisser) |
| 12 | `A.a` | `:125` | 300·w² | 1 | opacité de fenêtre |
| 13 | `A.s` | `:125` | 300·w² | .85 | échelle de fenêtre (popin `P.popin`/100 → 1) |
| 14 | `A.a`,`A.s` en fermeture | `:108` | 420·w² (×1,4) | 1 | fenêtre qui se ferme : opacité → 0, échelle → .86 |
| 15 | `held.x/y` | `07-gesture.js:236-237` | 2400 (souris) / 260 (clavier) | 1 | position de la carte tenue |
| 16 | `held.rot` | `:240` | 380 | .7 | inclinaison selon la vitesse |
| 17 | `held.sc` | `:242` | 500 | .8 | échelle de la carte (1,14 / .9 bureau / .8 poubelle / 1,05 réordonner) |
| 18 | `prev.x/y/w/h` | `:270` | 700 | 1 | rectangle d'aperçu du dépôt |
| 19 | `prev.a` | `:271` | 500 | 1 | opacité de l'aperçu |

Écarts de raideur pour des rôles proches :
- « une surface de la coque apparaît » : 260 (deck/bar, #4-6), ×1,6 = 416 pour la zone de poubelle seulement.
- « un rectangle suit sa cible » : 260 (surface), 300 (fenêtre), 700 (aperçu), 900 (cartes du Deck). Quatre valeurs pour le même rôle.
- « opacité d'un objet qui apparaît » : 300 (fenêtre, z1), 500 (aperçu, z1).
- Amortissement : .92 (surfaces, deck.amt/hide), .95 (géométrie fenêtre), 1 (le reste), .85/.8/.7/.62 (échelles et rebonds). `winAnimMs` et `tempo` ne partagent pas de base.
- La carte tenue passe de k 2400 (souris) à 260 (clavier) : c'est voulu, mais la même constante 260 réapparaît sans nom.

## 3. Transitions et animations CSS

| Sélecteur | Réf | Valeur | Remarque |
|---|---|---|---|
| `.dimmer` | T:44 + `01-windows.js:146` (`style.opacity`) | `opacity .2s` | **opacité seule**, durée fixe, hors ressorts ; `P.dimInactive` |
| `.wsd i` | T:84 | `all .2s` | taille/couleur du point d'espace ; **ne joue jamais** (§5) |
| `.sw::after` | T:247 | `left .15s` | pastille du switch ; **ne joue jamais** (§5) |
| `.toast` | T:301-303 | `animation: tin .25s ease-out` (translateY -8 → 0 + opacité 0 → 1) | entrée = fondu + glissé ; **sortie instantanée** ; rejoue sur tous les toasts (§5) |
| `.caret.on` | T:47-48 | `blink 1s steps(1)` | clignotement d'opacité du curseur terminal (affichage, non transition) |
| `.reduced *` | T:308 | `animation:none!important;transition:none!important` | porte sur `#screen` seulement (classe posée `10-inspector.js:97`), pas sur l'inspecteur |

Aucun `transition` sur hover/focus/on : tous les changements d'état de composants sont instantanés (voir audit 01).

## 4. Séquences par `setTimeout` / `setInterval` / minuteries

| Où | Durée | Rôle | Interruptible ? |
|---|---|---|---|
| `06-actions.js:42` | 30 ms | macro : après un `workspace` | non (aucun handle, `runMacro` ne s'annule pas) |
| `06-actions.js:44` | 160 ms (0 si reduced) | pas entre étapes de macro | non : fermer l'AppStack ou changer de macro ne l'arrête pas |
| `00b-wmopts.js:85` | débounce | `syncConfigSoon` (config Hypr) | oui (reset du timer) |
| `10-inspector.js:72` | 1200 ms | libellé « copié » | n/a (UI inspecteur) |
| `11-main.js` (`setInterval`) | 15 s | `renderBarSoon` : horloge | n/a |
| `policyFrame` `03-surfaces.js:197-207` | `pol_*Ms`, osd 1300, panneaux 400 | fermeture des surfaces : calculée **dans la boucle rAF**, pas par setTimeout (annulée dès que le pointeur revient : `awayAt = t0`) | oui |
| `toast` `03-surfaces.js:322` | `until = now()+4200` | disparition du toast | non pausable au survol (inféré : pas de test de survol) |
| Maintien (`holdMs`, `discardDwellMs`) | réglages | gestes (`cards.js`) | oui (relâcher annule) |
| `Escape` pendant geste | `08-input.js:329` | `cancelGesture` | oui |

Séquences **à durée fixe, hors ressorts** : vols (`07-gesture.js:170-211`, `P.flightMs` 460, `ease()` = smoothstep de `springs.js:26`). Un vol ne peut pas être interrompu : pas de clic ni Échap qui le coupe, il va au bout puis `onEnd` (`:208`) exécute l'action (`launchApp`…). Pendant le vol l'état logique est déjà modifié (`gesture = null`, `held.shown=false`) : la fenêtre n'existe pas encore (créée à `onEnd`, via `exec`), donc un deuxième geste peut démarrer sur les mêmes données (inféré).

## 5. Changements instantanés et re-rendus qui tuent le mouvement

Classés par visibilité.

1. **Barre (`renderBar`, `05-bar.js:38-79`)** : remplace `#bar.innerHTML` dès que la signature change. La signature contient `S.focus.keyboard` (`:47`), donc **chaque déplacement de focus clavier/curseur** (follow-mouse sur modules, points d'espace, cartes si `cursorScope=all`), l'heure, le nombre de notifications, l'état des surfaces. Conséquences, toutes déduites du code :
   - `.wsd i{transition:all .2s}` (T:84) ne peut pas jouer : le nouveau nœud naît déjà dans son état final (le point actif passe de 6 à 16 px sans transition). C'est le seul mouvement prévu du sélecteur d'espaces, il est mort.
   - Perte de `:hover` et de tout état pressé sous le pointeur à chaque re-rendu ; un clic dont le `pointerdown` et le `pointerup` tombent sur deux générations de nœuds n'est pas livré par le navigateur (inféré, comportement standard de `click`).
   - Les écouteurs sont ré-attachés à chaque rendu (`:67-78`), `title` natif réinitialisé (l'infobulle native se ferme).
   - Le cube est protégé : `logoFrame` relit le nœud à chaque image et le ressort `logoS` est global (`05-bar.js:20`), commentaire explicite `:9`. Bon pattern, non étendu aux autres éléments.
2. **Panneaux (`renderSurface`, `03-surfaces.js:219-246`)** : `inner.innerHTML` refait pour chaque action. Appelé après chaque clic sur seg/switch/onglet (`wireParams`, `wireControls`, `wireSettings`) et par `setP` (`10-inspector.js:47`).
   - Le switch `.sw` est recréé après le clic → `left .15s` ne joue pas : la pastille saute.
   - **Curseurs des Réglages/Contrôles** (`rng()` `04-panels.js:5`, sans `id`) : `oninput` → `setP` → `renderSurface('deck')` (`10-inspector.js:47`) recrée l'`<input>` pendant le glissement ; seule la restauration du focus par `id` existe (`03-surfaces.js:239,243`), les `range` n'en ont pas. Le geste de glisser est probablement interrompu après le premier pas (inféré, non reproduit).
   - Défilement : conservé via `data-scroll` (`:240-242`) mais la clé `set` est commune à tous les onglets de Réglages (`04-panels.js:336`) : le défilement d'un onglet est appliqué au suivant (inféré).
   - Recherche AppStack : chaque frappe recrée la grille de cartes (`04-panels.js:39`), les cartes réapparaissent sans transition.
3. **Deck (`syncDeckDOM`, `02-deck.js:171-179`)** : `#deck.innerHTML` refait quand la signature change (clés, nombre de fenêtres par app, `rev`, taille…). Une app lancée ajoute sa carte : le ressort de position `dk.us` est créé **à la position finale** (`:89`), la carte n'a donc aucune entrée ; une carte retirée disparaît sans sortie (`:100`). Les voisines, elles, glissent (ressort #3). Les pastilles `.dot` et la pile `.stack` sont aussi recréées.
4. **Toasts (`renderToasts`, `03-surfaces.js:326-333`)** : `innerHTML` complet à chaque ajout/retrait ; les toasts restants sont des nouveaux nœuds donc **`tin` rejoue** (glissé + fondu) sur tous (inféré, certain d'après la reconstruction). Sortie : retrait sec.
5. **Zone de poubelle** : `renderSurface('discard')` à chaque palier de dwell (20 par seconde max, `07-gesture.js:253-254`) ; l'anneau est mis à jour par recréation du SVG, sa taille (84→96) suit un ressort.
6. **Bascules d'affichage sans mouvement** : `#held` `display:none/block` (`07-gesture.js:222-243`), `#holdRing` (`:217-221`, apparaît dès `hold > .12` sans échelle), `#preview` `display` via seuil `prev.a > .01` (`:274`), `#lock` `display:none→grid` (`05-bar.js:196`) avec `backdrop-filter`, `.win` `display:none` hors espace (`01-windows.js:110`), `placeSurface` `display:none` quand `ext < .5` px (`03-surfaces.js:300`).
7. **États à bascule sèche** : bordure active de fenêtre (gradient posé en style, `01-windows.js:140`), `.card.active/.open/.rec/.lifting` (`02-deck.js:196-200`), `.kfocus` (`markKeyboard` `06-actions.js:139`), `.gx.open` drop-shadow (T:73), `#held.armed` opacité .6 (T:291), `.acard.held .slot .card{opacity:0}` (T:161).
8. **Jeton / trou du Deck** : `showsToken` remplace la carte par un `token` (clé `token:…`, `02-deck.js:36,106-110`) : nouveau nœud, nouvelle clé de ressort ; le rayon du matériau (`rr = min(a,b)·.62`) est substitué **sans ressort** (`:108`) → le contour de la coque saute à la prise (inféré). Le trou (`gap`) est animé indirectement par les ressorts de position des voisines.

## 6. Opacité comme transition principale (à qualifier)

- `.toast` `tin` : opacité + 8 px (T:303).
- Fenêtres : ouverture `A.a` 0→1 avec échelle popin, fermeture `A.a`→0 (`01-windows.js:108-125`) — comportement Hyprland (`popin 86 %`), accepté par la proposition (option `popin`).
- Espaces `fade`/`slidefade` : opacité par espace (`wsFade`), option de réglage (`wsAnim`), non défaut (`slide`).
- `#preview` : opacité par ressort **avec** géométrie (acceptable).
- `.dimmer` : fondu seul 0,2 s (T:44), non ressort.
- `#specialDim` : opacité seule par ressort (`01-windows.js:99`) : légitime (voile).
- `#held.armed`, `.acard.held` : opacité bascule sèche (pas de mouvement).
Seul `.toast` est un fondu « de nulle part » hors règle d'extrusion (voir audit 03).

## 7. Mouvement réduit (`P.reduced`)

Couvert : tous les `Spring.step(..., P.reduced)` listés §2 (snap), pas des macros (0 ms, `06-actions.js:44`), `flyBack` (`07-gesture.js:180`), vol vers rect de bureau (`:139`), CSS `.reduced *` sur `#screen`.
Trous :
1. **Vol vers un point d'espace ignore `reduced`** : `else if (tgt.kind === 'workspace') fly(...)` (`07-gesture.js:140`) s'exécute même si `P.reduced`, avec smoothstep 460 ms (inféré, `flightsFrame` ne teste pas `P.reduced`).
2. Aucune lecture de `prefers-reduced-motion` (pas de défaut système).
3. `flightsFrame` et les vols en cours ne se terminent pas quand `reduced` est activé en plein vol.
4. Inspecteur hors `.reduced` (hors périmètre produit).
5. `logoAnim` : respecte `reduced` (snap) mais le cube saute alors de 0 à 1 d'un coup (attendu).
6. Les minuteries `policyFrame` ne dépendent pas du mouvement : OK.

## 8. Interruptibilité

- Ressorts : tous interruptibles par retarget (`.t` modifié, vitesse conservée) — sauf `snapTo`, utilisé à : ouverture d'une surface (`openSurface` `03-surfaces.js:157` : `span.snapTo(min(span,60))`, `c.snapTo` `:292`), `held.*` à la prise (`07-gesture.js:21`), `prev.*` quand `prev.a < .05` (`:259,266`), `wsOff/wsFade` au changement d'espace (`01-windows.js:63-69`) : un changement d'espace pendant un slide **repart de snapTo** (saut de la position visible) (inféré).
- Non interruptibles : vols (§4), `tin` CSS, `runMacro` (timers sans handle), `blink` (n/a).
- `closeSurface` puis `openSurface` rapproché : `e.closing = null` à l'ouverture (`:150`), `ext` repart de sa valeur courante : interruptible.
- Fermeture d'une fenêtre pendant son ouverture : `A.a` repasse à 0 à partir de la valeur courante : interruptible.

## 9. Proposition : jeu de jetons de mouvement

Dérivé des valeurs existantes (arrondies à la plus proche, `k` avant facteur `tempo²`/`winAnimMs²`) :

| Jeton | k | z | Remplace | Usage |
|---|---|---|---|---|
| `follow` | 2400 | 1 | `held.x/y` | un objet colle au pointeur |
| `tap` | 900 | 1 (z .62 pour le cube) | `dk.us`, `logoS` | réponse locale rapide (cartes, cube) |
| `travel` | 300 | .95 | fenêtres, `wsOff`, `prev` (700 → 300 sauf aperçu) | un rectangle va vers sa cible |
| `reveal` | 260 | .92 | `Ext.span/ext/c`, `dk.amt`, `dk.hide` | la coque pousse/retire une surface |
| `settle` | 500 | .8 | `held.sc`, `held.rot` (380/.7), `prev.a` | accents d'échelle/inclinaison avec léger rebond |
| `flight` | 460 ms smoothstep | — | vols | à convertir en ressort `travel` pour être interruptible |

Règles associées : un seul facteur global `tempo` multiplie tous les `k` (aujourd'hui `tempo` et `winAnimMs` séparés) ; `reduced` = snap pour **tous** les jetons, y compris les vols ; conserver les `transition` CSS à `none` : tout mouvement de composant (switch, point d'espace, toast) passe par un ressort ou par un nœud **conservé** (voir §5 : arrêter de reconstruire `#bar`, les panneaux, les toasts ; mettre à jour par diff).
