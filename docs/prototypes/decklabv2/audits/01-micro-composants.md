# Audit 01 — Micro-composants de decklabv2

Périmètre : `template.html` (CSS), `src/ui/*.js` (constructeurs HTML). Lecture seule, rien n'a été exécuté : tout ce qui est déduit sans exécution est marqué « (inféré) ». Références `T:n` = `template.html` ligne n ; `fichier:n` = `src/ui/fichier`.

## 0. Constat transversal

- **Aucun état `:active` (pressé), aucun `:focus-visible`, aucun `:disabled` générique** dans tout le CSS. Seuls états : `:hover` (instantané, aucune transition), `.on`, `[disabled]` (opacité) sur `.btn`/`.ib`, et `.kfocus` posé en JS (T:70) uniquement sur les éléments portant `data-fk` (via `markKeyboard`, `06-actions.js:139`). Les contrôles sans `data-fk` (selects, inputs, `.ib`, `.btn` de Contrôles, switches) n'ont que l'anneau natif du navigateur (inféré).
- Un seul `:focus` stylé : `.panel input[type=search]:focus` (T:149, bordure primaire).
- Seules transitions CSS du labo : `.dimmer` opacity .2s (T:44), `.wsd i` all .2s (T:84), `.sw::after` left .15s (T:247), animation `tin` .25s (T:303). Tout le reste (hover, on, open) bascule sans mouvement.
- Infobulles : uniquement l'attribut natif `title=` (ex. `05-bar.js:52,56,62`, `04-panels.js:109,111`). Pas de composant tooltip ; l'« étiquette de nom » est la surface `tab` (voir §10).
- Icônes : toutes via `ico()` (`00-core.js:8`) : conforme Tabler. Exceptions de glyphes texte : `↑ ↓ ×` en texte dans `.ib` de `cardsMgrHTML` (`04-panels.js:151`) et `.chip button` (`04-panels.js:132`), `★` (`04-panels.js:29,150`), `+`/`−` en `::after` (T:314), `→` (`.arrow`). Le cube `LOGO` (`05-bar.js:10`) est un SVG maison (voulu).
- Polices : `--sans` Space Grotesk, `--mono` IBM Plex Mono (T:15). Écarts : `font-family:'IBM Plex Mono',monospace` en dur (T:228) ; `textW` mesure en `"Space Grotesk","Noto Sans",sans-serif` (`03-surfaces.js:124`) à 13px mais le `.tab` est en 13px hérité : cohérent, mais la mesure dépend du chargement de la police (inféré : pas de `document.fonts.ready`).

## 1. Inventaire par famille

### 1.1 Boutons

| Composant | CSS | Builder | Taille / rayon / padding | Couleurs | États |
|---|---|---|---|---|---|
| `.btn` | T:178-181 | `04-panels.js` (hyprHTML, macrosHTML…) | h≈28 (pad 5/10, 12.5px), r9, bord 1px `--line` | fond `#1f1f26` en dur | hover (bord .22), disabled .4, `.warnb` (erreur). Pas de focus/pressed |
| `.ib` (icône) | T:182-184 | `04-panels.js:111,131,143,151` | 26×26, r7 | `--muted`, hover `rgba(255,255,255,.08)` | hover, disabled .3 |
| `.media button` | T:266-267 | `05-bar.js:132` | 28×28, r8 | transparent | hover seulement ; `disabled` natif sans style (le `.media.off` met .55 sur tout) |
| `.nn button` | T:281 | `05-bar.js:155` | sans taille (hérite de l'icône 14) | muted | aucun état |
| `.chip button` | T:203 | `04-panels.js:132` | pad 0/4 | muted | aucun état |
| `.nh button` | T:276-277 | `05-bar.js:154` | pad 3/8, r8, 12px, bord 1px | transparent ; `.on` `rgba(194,193,255,.2)` | `.on`; pas de hover |
| `#superBtn` | T:25-26 | statique | pad 5/10, r9, mono 12 | `#1c1c22` ; `.on` primaire | `.on` |
| `.acts button` | T:322-323 | statique (inspecteur) | pad 7/10, r9, 13px | `#1c1c22` | aucun |
| `.presets button` | T:310-311 | `10-inspector.js` | pad 8/10, r10 | `#18181d` | aucun |
| `#lock button` | T:307 | `05-bar.js:199` | pad 8/16, r12 | `rgba(255,255,255,.08)` | aucun |
| `.bm` (module de Bar) | T:68-70 | `05-bar.js:51` | min 32×32, r9 | hover/open `rgba(255,255,255,.08)` | hover, `.open`, `.kfocus` |
| `.cube` | T:71 | `05-bar.js:56` | 30×30, r9 | — | aucun (hover porté par `.bm`) |
| `.wsd` (point d'espace) | T:83-90 | `05-bar.js:52` | 22×22, r7 ; point 6×6 r3 ; `.on` 16 de long | `#47464f` / `#8f8b99` / primaire | `.on`, `.used`, `.drop`, `.kfocus` ; pas de hover |

Incohérences : 11 variantes de bouton, hauteurs 22/26/28/30/32, rayons 7/8/9/10/12 pour le même rôle « bouton secondaire ». Fond `.btn` `#1f1f26`, `.acts button` `#1c1c22`, `.presets button` `#18181d` : trois gris pour le même rôle. Hover `.btn` (bordure) ≠ hover `.ib` (fond) ≠ `.nh button` (aucun).

### 1.2 Contrôles segmentés, tabs, sous-tabs, rail

| Composant | CSS | Builder | Dimensions | État actif |
|---|---|---|---|---|
| `.seg` | T:237-239 | `seg()` `04-panels.js:3` | conteneur r10 bord `.12` ; bouton pad 6/11, 12px | `.on` fond `rgba(194,193,255,.2)` |
| `.tabs button` | T:168-169 | `controlsHTML` `04-panels.js:81`, `settingsHTML` | r9, pad 6/10, 13px, sans bord | `.on` `.18` |
| `.subtabs button` | T:230-232 | `windowsSettingsHTML` | r8, pad 3/9, 11.5px, bord `.1` | `.on` `.18`, bord transparent |
| `.rail button` | T:153-156 | `appstackHTML:29` | r9, pad 8/10, 13px | `.on` `.16` ; `.empty` opacité .4 |
| `.tiles button` | T:269-271 | `statusHTML` | r12, pad 8/10, fond `.06` | `.on` `.2` |
| `.gtab` | T:75-77 | `groupBarFrame` `01-windows.js:164` | r 6 6 2 2, pad 0/8, 11px, fond `rgba(30,29,36,.92)` | `.on` `rgba(194,193,255,.22)` |

Incohérences : l'état « actif » primaire va de `.16` à `.22` selon le composant, le littéral `rgba(194,193,255,x)` est répété (jamais `color-mix(var(--primary))`, alors que T:57-58,214 l'utilisent). Trois variantes de « tab » (`.tabs`, `.subtabs`, `.seg`) à rayon/padding/bord différents. Aucun hover sur `.tabs`, `.subtabs`, `.seg`, `.rail`, `.tiles`.

### 1.3 Switch, case, curseur

- **Switch `.sw`** (T:246-248, `sw()` `04-panels.js:4`) : 40×22, r11, pastille 16, `role="switch"` + `aria-checked` ; `transition:left .15s` (T:247). Pas de hover/focus. **La transition ne joue jamais** : chaque clic relance `renderSurface('deck')` (`wireParams` `04-panels.js` fin, + `setP` `10-inspector.js:47`) qui recrée le bouton (voir audit 02).
- **Case native** : `.ctl input[type=checkbox]` 18×18 accent primaire (T:319), `.hidden-apps` (T:209, `04-panels.js:162`), `.rule label` (T:233-235). Trois styles de bascule pour le même rôle (switch maison dans Réglages/Contrôles, case native dans Règles, Cartes › apps masquées et inspecteur).
- **Curseurs** : `<input type=range>` natif, `accent-color:var(--primary)` ; largeurs `.rng input` 150px (T:240), `.sl input` flex (T:272), `.ctl` 100% (T:318). Sorties : `.rng output` min 56 (mono 11), `.sl output` 28, `.osd output` 26, `.ctl` colonne 48. Le curseur OSD est un faux (`.osd .lv` 6px r3, `05-bar.js:158`), non interactif. Pas de `data-fk` sur les curseurs de Réglages ; ceux de la Bar en ont (`bar:st:vol`, `bar:st:bri`).
- **Couleur** : `<input type=color>` (T:243, 320).

### 1.4 Kbd, badges, jetons, puces

| Composant | CSS | Détail |
|---|---|---|
| `kbd` | T:144 | mono 11, r5, pad 1/5, bord `.18` + bas 2px ; `kbdHTML` `04-panels.js:120` ; pas d'état |
| `.badge` | T:170 | r8, min 16, ligne 16, 10px, fond `--warn` ; onglet Hyprland |
| `.nb` (compteur notifs) | T:96 | r8, min 15, h 15, 10px, fond `--tertiary` ; autre badge pour le même rôle (hauteur 15 vs 16, couleur tertiary vs warn) |
| `.st` (statut de bind) | T:192-196 | r6, pad 1/6, 11px ; 5 variantes `st-owned/adopted/external/conflict/missing` en `rgba` littéraux |
| `.chip` | T:202 | r8, pad 3/4/3/8, 12px, fond `.06` |
| `.micdot` | T:97 | 10×10 r5, `#e47d7d` en dur (≠ `--error`) |
| `.dot` / `.dot.on` | T:131-132 | pastille de fenêtre sous la carte, 5×5 |
| `.token` / `.coin-t` | T:127-128, `cardHTML` `02-deck.js:151` | jeton de glissement : cercle pointillé 70 %, couleur dérivée de `--sink` |
| `.warn` | T:195 | icône alerte |

### 1.5 Lignes (rows)

| Composant | CSS | Dimensions | Hover |
|---|---|---|---|
| `.row` (fiche / session / tray) | T:138-141 | h30, r8, pad 0/8, 13px, gap10 | `.08` ; `.danger` erreur ; `.kfocus` via `data-fk` |
| `.brow` (binds) | T:185-188 | grille 5 col, r8, pad 3/6 | `.04` ; `.rec` rose |
| `.chord` | T:189-191 | bord pointillé transparent, r7, pad 3 | bord `.2` |
| `.cmd`, `.drow`, `.srow` | T:205,208,~237 | grilles sans hover | aucun |
| `.nn` (notif) | T:279 | r12, pad 8/10, fond `.05` | aucun |
| `.rule` | T:233-236 | flex wrap, pad 6/0, 12px, bord bas `.06` | aucun |
| `.hstat` | T:211-213 | r12, pad 10/12 ; `.good` vert `.08` / `.bad` rouge `.1` | — |
| `.hr` | T:142 | 1px `.08` (≠ `--line` `.08` identique mais littéral) | — |

Hauteurs de ligne : `.row` 30, `.brow` ≈34, `.drow` ≈26, `.nn` ≈54. Le calcul `surfaceSize('sheet')` suppose 32 px par ligne (`03-surfaces.js:130` : `rows*32+56`) alors que `.row` fait 30 + gap 2 = 32 : cohérent. `session` : `6*34+64` (`:135`) mais ses lignes sont aussi `.row` (32) : incohérence de 2px par ligne (inféré, 5 rangées + `.who` + `.hr`).

### 1.6 Champs

| Composant | CSS | Dimensions | Focus |
|---|---|---|---|
| `input[type=search]` AppStack | T:148-149 | h40, r12, 15px, bord `.12`, fond `.05` | bord primaire (seul stylé) |
| `.bar2 input` (filtre binds) | T:175 | h34 `!important`, 13px, r12 hérité | idem |
| `select`, `.mname`, `.mono` | T:176-177 | r8, pad 5/8, 13px, fond `#1c1c22`, bord `--line` | natif |
| `.rule select/number` | T:234 | r7, pad 3/6, fond `#15151a`, bord `.12` | natif |
| `.ctl select` | T:317 | r8, pad 5/6, fond `#1c1c22` | natif |

Incohérences : trois fonds de champ (`.05` translucide, `#1c1c22`, `#15151a`), trois rayons (12/8/7), trois hauteurs (40/34/≈30), bordures `.12` vs `--line`.

### 1.7 Cartes (variantes)

- `.card` base (T:98) : positionnée par translate/rotate/scale (`placeDeck`, `02-deck.js:195`).
- `.tile` (T:100-101) : r12, fonds `#2a2a31` / module `#232329` / joker `#2b2131`. Rayon du matériau : `r:(tile?12:5)*s` (`02-deck.js:98`), cohérent avec CSS.
- `.play` (T:102) : r5 ; `.face` ivoire `#f4efe4` / `.dark` `#26262d` ; `.back` `#232a4d` ; `.jback` dégradé violet ; `.stack` empilement (jusqu'à 4) ; `.tarot` + `.name` 7px (T:122).
- États : `.active` (halo primaire 2px), `.kfocus` (anneau 2px, offset 3, r7, T:123), `.open`, `.rec`, `.lifting` (brightness 1.08). `.acard.held` (T:161).
- `.acard` (AppStack, T:157-163) : r12, hover `.06`, `.marks`, `.run`.
- `.token` : voir 1.4. `#held` (T:288-291) ombre portée ; `.armed` opacité .6 ; `.over-discard` halo rouge.
- `.flight` (T:295-299) : r6, recto/verso `backface-visibility`, `.fw` r8.
- `.jicon` (T:200) 30×30 r8 ; `.cover` r10.

Incohérences : l'anneau `.kfocus` des cartes (r7, offset 3) ≠ `.kfocus` générique (pas de rayon propre, offset 2). Rayons de carte 5 (play) vs 3 (cadre) vs 12 (tile) ; flight r6 vs play r5.

### 1.8 Toasts, name-tab, onglet de groupe, OSD

- **Toast** (T:301-303, `renderToasts` `03-surfaces.js:326`) : r14, min 280 / max 380, pad 10/14, fond `rgba(19,19,23,.92)` (littéral, proche de `#131317` mais sans flou), ombre ; icône `ico(…,20)`, `<b>` + `<span>`. États : aucun (non cliquable, `pointer-events:none`).
- **Étiquette de nom** = surface `tab` (`03-surfaces.js:129`, `.tab` T:135) : hauteur `P.tab` (26), largeur texte + 2×`LABEL_PAD`(12) ; rayon matériau rc=9, rf=min(shoulder,14) (`surfaceBlock:296`).
- **Barre d'onglets de groupe** `.gtab` : voir 1.2 ; hauteur `P.groupBar`.
- **OSD** (T:282-285) : h100 % de la surface 52, r3 pour la barre.
- **Discard** (T:249-255) : anneau SVG 44, stroke 3 ; état `.hot`, `.armed`.

### 1.9 Conteneurs

`.macro` r12 pad 10 ; `details.sec` r12 `#141419` ; `.conf` r10 `#0e0e12` ; `.panel` pad 16 ; `.sheet` pad 10/8 ; `.stat-p` pad 14 ; `.dash` pad 16 ; `.notifs` pad 12 ; `.wso` pad 10. Paddings de surface : 8/10/12/14/16 selon la surface.

## 2. Couleurs en dur hors variables

Palette déclarée (T:15) : `--bg --panel --line --ink --muted --primary --tertiary --error --ok --warn`. Hors palette :

- Fonds de contrôles : `#1c1c22` (T:25,176,317,322), `#1f1f26` (T:178), `#18181d` (T:310), `#141419` (T:312), `#15151a` (T:234), `#0e0e12` (T:228,324), `#2a2a31 #232329 #2b2131` (cartes).
- Primaire recopié : `rgba(194,193,255,.16/.18/.2/.22/.07/.15)` (T:154,169,231,239,270,277,77,194,230) au lieu de `color-mix`.
- Statuts : `.checks` utilise `#5ad19a #ff6b6b #ffd166` (T:228) ≠ `--ok #8fe3b0 / --error #ffb4ab / --warn #ffd28a` ; `guidesFrame` aussi (`09-frame.js:126`). `#e47d7d` (rec) T:97,124 ≠ `--error`. `rgba(255,180,171,…)` / `rgba(143,227,176,…)` littéraux T:193-196,212.
- Texte : `#cfcbd6 #bdb9c7 #8f8b99 #9c98a6 #8d8a97 #7f8aa3` (6 gris de texte, dont `#9c98a6` = `--muted` recopié).
- Surfaces : `.toast` `rgba(19,19,23,.92)`, `#22242a #1b1d22` (fenêtres).
- JS : `ico(…, '#c2c1ff' / '#f5b2e0' / '#a5c8ff' / '#3fbf6f')` en dur (`05-bar.js:130-131`, `03-surfaces.js:332`) ; couleurs d'apps dans `catalog.js`.

## 3. Rayons utilisés (inventaire)

2 (`.prog i`), 3 (`.picker b`, `.osd`), 4 (—), 5 (`kbd`, `.play`), 6 (`.gtab`, `.st`, `.cal span`, `.flight`), 7 (`.ib`, `.chord`, `.wsd`, `.rule select`), 8 (`.btn`-like : `.row`, `.chip`, `.badge`, `.nb`, `.subtabs`, `select`, `.media button`, `.jicon`, `.nh`, `.wso`), 9 (`.btn`, `.bm`, `.cube`, `.tabs`, `.rail`, `#superBtn`, `.acts`), 10 (`.seg`, `.conf`, `.presets`), 11 (`.sw`), 12 (`.tile`, `.acard`, `.macro`, `.hstat`, `.tiles`, `.nn`, `.search`, `details.sec`), 14 (`.toast`), 18 (`rc` matériau, `.panel.dropping`). 14 valeurs distinctes ; 7/8/9/10 couvrent le même rôle « contrôle de taille moyenne ».

## 4. Table normalisée proposée (dérivée de l'existant)

**Rayons** (tout rayon actuel se range à la valeur la plus proche)

| Jeton | px | Remplace |
|---|---|---|
| `--r-xs` | 4 | 2,3,4,5 (kbd, puces, barres) |
| `--r-sm` | 6 | 6,7 (st, gtab, chord, wsd, ib) |
| `--r-md` | 9 | 8,9,10 (boutons, rows, tabs, seg, selects) — 9 est déjà le plus fréquent sur la Bar et les boutons |
| `--r-lg` | 12 | 11,12,14 (tiles, cartes AppStack, macro, nn, champs, toast) |
| `--r-surface` | 18 | `rc` du matériau, `.panel.dropping` |
| `--r-pill` | 999 | switch, badges, points |

**Hauteurs de contrôle** : `--h-s` 24 (subtab, st, badge 16 à part), `--h-m` 30 (btn, row, seg, tabs, select ; aujourd'hui 26-30), `--h-l` 40 (champ de recherche), `--hit` 32 (cible Bar : `.bm`, `.wsd` passe de 22 à 26 min.).

**Espacement** : 4 / 8 / 12 / 16 (gaps et paddings ; aujourd'hui 2,3,4,6,8,10,12,14,16 mélangés). Padding de surface : 16 (panneaux), 10-12 (fiches/popovers) → `--pad-surface-l/m`.

**Rôles de couleur**
- `--ctl-bg` : `#1c1c22` (absorbe `#1f1f26`, `#18181d`, `#15151a`) ; `--ctl-bg-inset` : `#0e0e12` (conf, pre) ; `--card-bg` : `#141419`.
- `--hover` : `rgba(255,255,255,.08)` (`.04` pour rangées denses) ; `--on` : `color-mix(in srgb,var(--primary) 18%,transparent)` (absorbe `.16/.2/.22`) ; `--on-ink` `#fff`.
- `--ok/--warn/--error` uniquement ; supprimer `#5ad19a #ff6b6b #ffd166 #e47d7d`.
- Gris de texte : `--ink`, `--ink-2` `#cfcbd6`, `--muted` ; supprimer `#bdb9c7 #8f8b99 #8d8a97`.
- Anneau de focus : `--focus` = `2px solid var(--primary)`, offset 2, appliqué à `.kfocus` **et** `:focus-visible` de tout bouton/champ/switch ; état pressé `--press` = fond `rgba(255,255,255,.14)` + `transform: scale(.97)` (à valider avec la règle « le mouvement passe par les ressorts »).

## 5. États manquants (liste actionnable)

1. Pressé : aucun composant.
2. Focus visible : switches, selects, champs de Contrôles/Règles, `.ib`, `.btn`, curseurs sans `data-fk`.
3. Hover : `.seg`, `.tabs`, `.subtabs`, `.rail`, `.tiles`, `.nh`, `.nn`, `.gtab`, `.wsd`.
4. Disabled : `.media button` (natif sans style propre), curseurs, `.sw`.
5. Cohérence `aria` : `role="switch"` seulement sur `.sw` ; `.seg`, tabs, rail sans `role=tablist/tab`/`aria-pressed` ; `.row` sans `role=menuitem`, la fiche sans `role=menu` (`sheetHTML` `03-surfaces.js:270`).
