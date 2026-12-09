# Audit 03 — Continuité visuelle (extrusion de la matière)

Lecture seule, rien exécuté ; « (inféré) » = déduit du code. `T:n` = `template.html`, autres refs = `src/ui/…`.

## 1. Mécanique réelle d'une surface (ce que fait le code)

Trois emplacements `Ext` (`03-surfaces.js:107-117`) : `deck` (étiquette, fiche, AppStack, Contrôles, Réglages), `discard`, `bar`. Une surface = un `<div class="surf">` rectangulaire `overflow:hidden` (T:133) contenant un `.si` de la **taille cible finale** (`placeSurface` `03-surfaces.js:307-313`).

Ouverture (`openSurface` `:146-163`) :
1. `renderSurface` pose tout le contenu d'un coup (`innerHTML`, `:241`).
2. Si rien n'était ouvert ou `ext < 1` : `snapC` (centre posé d'un coup) et `span.snapTo(min(span,60))` (largeur de départ 60 px, ou pleine pour l'étiquette) (`:157`).
3. Les ressorts `span`/`ext`/`c` (k 260, z .92, `09-frame.js:58-61`) poussent la coque. `holePoints/materialPath` (`09-frame.js:93-94`) redessine la découpe unique, qui pilote `clip-path` du `#shell` (`:97`) et le contour `#edgePath` (`:98`).
4. `surfaceBlock` renvoie `null` tant que `ext < .5` px (`:291`) et `placeSurface` met alors `display:none` (`:300`).

Le contenu **ne bouge pas** avec la matière : il est ancré à l'arête d'où part l'extrusion (`st.bottom='0'` etc. `:310-313`) et le rect `.surf` qui grandit le **découpe** (rideau), au centre pour l'axe de la largeur (`left=(w-tw)/2`). À la fermeture le contenu reste entier et le rect se rétracte : même rideau à l'envers, texte et boutons coupés en cours de route.

Dérivation : flou et fond viennent d'une seule forme (`#shell` clip-path), c'est respecté pour les surfaces. En revanche `.surf` n'a ni `border-radius` ni `clip-path` suivant la forme (grep : seul `#shell` porte un `clip-path`, `09-frame.js:97`) : les coins carrés du contenu peuvent déborder des arrondis `rc`=18 / congés `rf` du contour (inféré ; masqué en pratique par les paddings de 8-16 px).

## 2. Séquences ouverture / fermeture, pas à pas

### 2.1 Étiquette de nom (`tab`)
- Ouvre : survol d'une carte (`09-frame.js:38-41`), si `dk.hide.v < .2` et pas de surface occupée. `span.snapTo(span)` (pleine largeur dès l'image 1) ; `ext` 0 → 26 par ressort ; texte en place immédiatement, dévoilé par la découpe.
- Change de carte : `openSurface('tab', …)` même emplacement : le **texte est remplacé d'un coup** (`:241`), `span` et `c` glissent vers la nouvelle largeur/position.
- Ferme : politique `leave`, délai 0 (`policyOf` `:190`) dès que le pointeur quitte la carte (`09-frame.js:51`) → `closeSurface` : `ext.t = 0`, `span.t = min(span,30)`.
- Ne s'ouvre pas si une fiche/panneau est ouverte (`deckBusy`).

### 2.2 Fiche (« sheet », clic droit sur une carte)
Ouvre : `onPointerDown` bouton 2 (`08-input.js:183`) → `toggleSurface('sheet', it)` ; contenu = `sheetHTML` (titre + lignes) ; taille `[260, rows*32+56]` (`:130`) ; centre ancré à la carte (`deckCentreFor` `09-frame.js:7-12`, clampé au Deck). Le contexte natif est bloqué (`11-main.js:33`). Si une étiquette était ouverte, elle **est remplacée** (même emplacement).
Pendant : la vague du Deck est coupée (`deckBusy`), l'étiquette n'apparaît plus.
Ferme, dans l'ordre du code :
1. Clic sur une ligne : `closeSurface(slot)` puis `r.run()` (`03-surfaces.js:278`). `r` est recalculé par `sheetRows(e.item)[index]` **au moment du clic** alors que le DOM date de l'ouverture : si le nombre de fenêtres de l'app a changé entre-temps (autre geste, macro), l'index peut viser une autre ligne ou `undefined` (→ `TypeError` sur `r.run`) (inféré ; la fiche n'est pas re-rendue sur changement de fenêtres, seul `rerenderKind` la ré-actualise pour `notifs`).
2. Politique par défaut `idle`, 3000 ms (`00-core.js:35`, `policyOf` `:191`) : `policyFrame` ferme quand le pointeur est resté hors du Deck **et** de la fiche (`deckHover` = `h.over || h.block || inRect(deck.rect)`, `09-frame.js:50`) pendant 3 s et que le clavier n'est pas dans la surface (`:202`). Le survol d'une carte ou de la fiche remet `awayAt` à zéro.
3. **Clic ailleurs : ne ferme pas** avec `idle`, `leave`, `persist`. Seule la politique `outside` ferme, via `policyPress` (`:209-216`), appelé en tête de `onPointerDown` (`08-input.js:175`) avant tout autre traitement : le clic fait ensuite son travail (rien n'est capturé), conforme au contrat « aucun verrou ».
4. Prise d'une carte (`onGrab` `07-gesture.js:93`) : ferme étiquette **et** fiche.
5. `Échap` : `08-input.js:339-341` ne ferme que si le focus clavier est `surf:…` (donc sur une ligne de la fiche). Si la fiche s'est ouverte à la souris, le focus n'y entre pas (seul `opts.keyboard` appelle `setKeyboard('surf:…')`, `:159-162`) ; il y entre seulement si le pointeur survole une ligne et que `cursorScope=all` (`hoverNode` `08-input.js:245-246`).
6. Changer de surface : `setP` ferme `deck` et `bar` sur changement d'arête/forme/taille (`10-inspector.js:46`), et aussi `renderSurface` si Réglages/Contrôles sont ouverts.

**Bugs / écarts dans ce comportement**
- (B1, visible) **Échap ne ferme pas la fiche ouverte à la souris tant que le focus est sur une carte du Deck** : branche `k.startsWith('deck:')` (`08-input.js:359`) : Échap ne fait que rendre le focus à la fenêtre, la fiche reste. Cas typique : clic droit sur une carte survolée (focus `deck:<clé>` par follow-mouse) puis Échap : rien ne se ferme. Pour la proposition (`decklabv2-proposition.md:152-153`, « Échap ne la ferme que si elle a le focus ») c'est cohérent à la lettre, mais l'utilisateur n'a aucun moyen clavier de la fermer sans passer le pointeur sur une ligne.
- (B2) **Pas de fermeture à la souris autre que le délai 3 s** par défaut : ni clic extérieur, ni ×, ni re-clic droit ailleurs. `idle` ne se déclenche jamais tant que le pointeur reste sur le Deck, même loin de la fiche : `deckHover` couvre tout le Deck.
- (B3) Avec `outside`, un clic droit sur **la même carte** ferme (via `policyPress`) puis `toggleSurface` voit `kind=null` et **rouvre** : on ne peut pas la refermer par le même geste (inféré, ordre `08-input.js:175` puis `:183`).
- (B4) Clic droit sur **une autre carte** pendant que la fiche est ouverte : `toggleSurface` → `openSurface` : contenu remplacé instantanément (`:241`) alors que `span`/`ext`/`c` glissent vers la nouvelle taille : saut de texte dans une découpe qui bouge.
- (B5) Clic droit sur une carte alors que l'**AppStack** est ouverte (même emplacement `deck`) : l'AppStack est détruite et remplacée par la fiche ; elle ne revient pas à la fermeture de la fiche.
- (B6) `onGrab` ferme la fiche (`:93`) : cohérent, mais sans cadrage : le contenu reste entier pendant que la découpe se rétracte.
- (B7) La fiche n'a pas `role=menu` et ses lignes pas `role=menuitem` (`sheetHTML` `:270-273`).

### 2.3 AppStack / Contrôles / Réglages (panneaux)
- Ouvre : `toggleSurface` (chord `appstack.toggle`, `06-actions.js:21-23`, ou module) ; 800×480 / 980×600 / 820×560 (`:132-134`). Départ 60 px de large, `c` snappé à la position de calcul (`deckCentreFor` centre le Deck, `09-frame.js:13-14`). La découpe pousse à partir d'un point milieu ; contenu tout entier dévoilé par rideau.
- Ferme : `persist` par défaut (`00-core.js:34`) : Échap focalisé (`08-input.js:340`), re-bascule du chord, lancement d'une app si `asCloseOnLaunch` (`06-actions.js:230`). Pas de bouton ×, pas de clic extérieur (les en-têtes `.ph` n'en ont pas, `04-panels.js:28,88,336`).
- **Permutation entre panneaux** (AppStack → Contrôles par exemple, ou « Ouvrir les contrôles » dans Réglages, `04-panels.js:396`) : même emplacement, `openSurface` rend le nouveau contenu **d'un coup** pendant que la taille glisse (`was` vrai et `ext ≥ 1` : pas de snap, `:157`). Le centre ne bouge presque pas (même `deckCentreFor`).
- Pendant : chaque action recrée le contenu (audit 02 §5).
- Poubelle/glisser : si une carte est tenue au-dessus du panneau AppStack, `.panel.dropping` ajoute un contour intérieur instantané (T:150).

### 2.4 Popovers de la Bar (session, horloge, tray, état, notifs, OSD, espaces)
- Ouvre : `openBarSurface` (`05-bar.js:87-96`) ; ancre relue chaque image (`09-frame.js:52-53`) puisque la Bar est reconstruite. Si l'ancre est proche d'un bout, la surface se **fusionne** au coin du cadre (`cornerSnap`, `:73-76`) : plus de congé de ce côté, bon exemple d'extrusion continue.
- Politique `leave` 400 ms (`00-core.js:35`) ; OSD `timer` 1300 ms (`:193`) sans prolongation au survol (`policyFrame` renvoie avant `awayAt`, `:204`, inféré).
- Basculer d'un module à un autre quand une popover est ouverte : même emplacement `bar` → contenu remplacé d'un coup, taille et centre glissent. Re-clic sur le même module : `closeSurface` (`:90`).
- Interne : `[data-n]`, `[data-ndel]` appellent `rerenderKind('notifs'); openSurface('notifs')` (`:189-190`) qui relance `openedAt/awayAt` et re-rend deux fois ; `notify()` re-rend aussi `notifs` (`03-surfaces.js:323`).
- Les lignes de `session` (5 lignes `.row`) et `tray` ont `data-fk` ; `wso` (espaces) est un mini-affichage statique recréé à chaque clic (`:191`).

### 2.5 Zone de poubelle (discard)
- Ouvre : `onGrab` (`07-gesture.js:91`) quand la carte passe à `grabbed` ; ressort 1,6× plus raide (`09-frame.js:59`), placée à côté du Deck (`discardCentre` `:16-20`).
- Change de taille quand `hot` (84 → 96, `03-surfaces.js:134`) et son SVG/étiquette sont recréés à chaque palier (`07-gesture.js:253-254`).
- Ferme : `finishGesture` → `closeSurface('discard')` (`:109`) dès le relâchement, avant même la fin d'un vol ; contenu entier pendant la rétraction.
- Politique `manual` (`:194`) : ne se ferme jamais d'elle-même ; si le geste est perdu (ex. `pointerup` hors fenêtre) elle reste (inféré : `onPointerUp` sur `window` couvre le cas courant).

### 2.6 Toasts
- Surface **hors matière** : conteneur `#toasts` (T:300), fond `rgba(19,19,23,.92)` propre, ombre, pas de flou ni de découpe ; entrée fondu + glissé 8 px (`tin`), sortie sèche à l'expiration (`renderToasts`). Reconstruction complète à chaque événement : tous rejouent `tin` (inféré, certain d'après `innerHTML`).
- Ils sortent du modèle « une seule forme découpée » : ni extrusion ni dérivation du flou.

### 2.7 Carte tenue, anneau de maintien, aperçu, vols
- **Anneau de maintien** (`#holdRing`) : `display:block` à `hold > .12` (`07-gesture.js:217`), sans échelle ni fondu ; disparaît en `display:none` (`:221`).
- **Prise** : la carte du Deck est remplacée par un jeton `token` (nouveau nœud, rayon de matériau substitué sans ressort, `02-deck.js:36,106-110`) et `#held` apparaît (`display:block`) à sa place, échelle 1 → 1,14 par ressort. Le contour de la coque, lui, saute (le jeton est plus petit que la carte) (inféré).
- **Dépôt** : `#held` est masqué net (`:222-223`) :
  - avec vol (`launch` / `move-window` sur rect de bureau, `:139`) : un `.flight` prend le relais depuis la position/échelle de `held` (`from`, `:119`), le retournement carte → fenêtre se fait en `rotateY` ; à la fin la fenêtre existe déjà à pleine opacité (`A.flyFrom` : pas de popin, `01-windows.js:119,202`). **Continuité correcte.**
  - sans vol (`pin`, `reorder`, `unpin`, `close-app`, `remove-joker`, `click`, `run-macro` sans rect) : la carte tenue **disparaît d'un coup** et l'état cible apparaît d'un coup (carte réinsérée dans `#deck` par `syncDeckDOM`, notifications). Les voisines glissent, la carte posée non. C'est le cas le plus fréquent (épingler, réordonner).
  - `flyBack` (`:178-188`) : vol retour correct, mais **absent en `reduced`** (`:180`) et si la source est détruite (`document.body.contains`).
  - Vol vers espace (`tgt.kind==='workspace'`, `:140`) : carte qui rétrécit (`shrink`) jusqu'au point d'espace, qui est un nœud de `#bar` recréé à chaque rendu (la position est relue une fois au départ, `wsDotRect`).
- **Aperçu de dépôt** (`#preview`, T:57) : rectangle qui suit la cible par ressorts (`prev.*`) ; démarre par `snapTo` à la première image (apparition sèche à la bonne place, puis opacité par ressort). Bordure en pointillé 2 px en dur (primaire/tertiaire) : hors coque, c'est un marquage de bureau, acceptable.

### 2.8 Fenêtres, espaces, verrou
- Ouverture d'une fenêtre : popin `P.popin`/100 → 1 + opacité (`01-windows.js:47,125`). Hors vol, la fenêtre naît **à sa place finale** (`A.fresh` : `snapTo` de x/y/w/h) : elle n'est donc pas extrudée depuis la carte du Deck ou le clic.
- Fermeture : échelle .86 + opacité 0, puis `remove()` (`:105-109`).
- Changement d'espace : `snapTo` des décalages au départ (`:63-69`) ; si on enchaîne deux changements avant la fin, la position visible saute (inféré).
- Verrou `#lock` : `display:none → grid` instantané avec `backdrop-filter:blur(30px)` (T:304), pas de motion, ni dérivé de la matière.
- Bordure active : bascule sèche du gradient (`01-windows.js:140`).

## 3. Contenus coupés par des bords mobiles

1. Toutes les surfaces (rideau, §1) : texte/boutons tranchés pendant l'ouverture comme la fermeture ; à la fermeture le contenu cesse d'être lisible avant la fin du mouvement.
2. Étiquette : texte entier dès l'image 1, dévoilé par la découpe qui monte (`span.snapTo`).
3. Popover fusionnée au coin : contenu centré dans une surface plus large que la fenêtre visible (`mat.a/mat.b` étendus `09-frame.js:81-82`) : le rect `vis` reste celui du bloc, correct.
4. Lignes d'une fiche (`.row`) tranchées à mi-hauteur pendant la rétraction.
5. `.panel.dropping` : `border-radius:18px` mais le `.surf` n'est pas arrondi : le contour intérieur est coupé aux coins du rect (inféré).

## 4. Éléments qui « popent »

| Élément | Mécanisme | Réf |
|---|---|---|
| Carte ajoutée au Deck (app lancée) | nouveau nœud + ressort créé à la position finale | `02-deck.js:89,171-179` |
| Carte retirée du Deck | nœud détruit, `dk.us.delete` | `:100` |
| Carte → jeton à la prise | nœud remplacé | `:36` |
| Pile `.stack`, points `.dot` | recréés avec `innerHTML` | `:165,178` |
| Contenu d'une surface qui change de type | `innerHTML` instantané pendant que la découpe glisse | `03-surfaces.js:241` |
| Lignes d'AppStack à la frappe | grille recréée | `04-panels.js:39` |
| `#held`, `#holdRing`, `#preview` | `display` | `07-gesture.js:217-223,274` |
| `.surf` | `display:none` sous 0,5 px | `03-surfaces.js:300` |
| Toasts (sortie) | retrait de nœud | `:326-333` |
| Verrou | `display` | `05-bar.js:196` |
| `.win` hors espace | `display:none` | `01-windows.js:110` |
| Barre d'espaces : nombre de points | `max` change, points recréés sans entrée | `05-bar.js:35-36,52` |
| Bouton « spécial S » | apparaît avec `used.has(SPECIAL)` | `:53` |
| Badge `.nb`, `.micdot` | apparaissent/disparaissent avec la signature | `:64,66` |

## 5. Classement par visibilité

**Haute** (vu à chaque usage)
1. Pop des cartes du Deck à l'ajout/retrait et à la prise (jeton) + saut du contour de la coque à la prise (§2.7, §4).
2. Dépôt sans vol : la carte tenue disparaît d'un coup (épingler, réordonner : gestes centraux de la pioche).
3. Contenu qui change pendant que la découpe glisse : panneau → panneau, fiche → autre fiche, étiquette → étiquette, popover → popover (§2.2 B4, §2.3, §2.4).
4. Switches et sélecteur d'espaces sans mouvement à cause des re-rendus (audit 02 §5) ; curseurs de Réglages qui se recréent sous le doigt (audit 02 §5.2, inféré).
5. Toasts : seule surface hors matière, fondu + glissé, sortie sèche, rejeu à chaque nouveau (§2.6).

**Moyenne**
6. Fiche : Échap inopérant avec focus sur une carte (B1), pas de fermeture au clic extérieur par défaut (B2), re-clic droit à `outside` rouvre (B3), index de ligne périmé (§2.2-1), remplacement de l'AppStack (B5).
7. Rideau : contenu non entraîné par l'arête (§1, §3). Pas une rupture au sens « pop », mais lisible comme « coupé ».
8. Vols non interruptibles et non réduits pour l'espace (audit 02 §7).
9. Fenêtres nées à leur place finale (hors vol), saut possible lors d'un double changement d'espace.

**Basse**
10. Anneau de maintien, aperçu, verrou : bascules d'affichage sèches.
11. Coins carrés du contenu vs contour arrondi (inféré).
12. Bordure active / `.kfocus` / `.open` instantanés.

## 6. Pistes (hors périmètre de cet audit, à arbitrer)

Pas de modification faite. Pistes cohérentes avec les règles du produit : (a) laisser le contenu d'une surface **suivre** l'arête (translation liée à `ext`) ou le geler pendant la fermeture ; (b) tenir deux couches (ancienne/nouvelle) pour permuter le contenu à `ext` mini ; (c) entrée des cartes par `reveal` depuis le bord du Deck et sortie par `ext`→0 de la carte avant retrait du nœud ; (d) remplacer le toast par une surface `bar`/`deck` extrudée ou au moins lui donner la même matière ; (e) vol de repli pour tous les dépôts avec `held` → cible ; (f) politique de fiche : ajouter `outside` en option par défaut ou Échap ferme toujours la fiche quel que soit le focus tant qu'elle est ouverte.
