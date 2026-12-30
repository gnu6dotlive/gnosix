# Q9 v2 — preuve de parité visuelle web / natif

**Décision :** opérateur, 2026-12-20 (Q9, `gnu6/desk`). **Registre :**
`AUDIT-PARITE-AGNOSIX.md`, finding **C-001**.

Le format Q9 v1 fige le bureau, la Bar, le Deck et les fenêtres ; les surfaces
ouvertes, la disposition des modules et les états transitoires sont hors v1.
Q9 v2 ajoute ces états et une comparaison chiffrée, pour qu’un finding ne se
ferme pas sur une appréciation visuelle.

## Métrique et seuils nommés

`tools/parity_diff.py` compare deux PNG de même dimensions (aucun
redimensionnement : une différence de taille est un échec) et calcule :

| mesure | définition | seuil par défaut |
|---|---|---|
| `mae` | erreur absolue moyenne RGB sur 3 canaux, normalisée 0..1 | ≤ **0.035** |
| `changed` | fraction de pixels dont le pire canal diffère de plus de `8/255` | ≤ **0.20** |
| `luma` | erreur absolue moyenne de luminance, normalisée 0..1 | ≤ **0.02** |

Les trois seuils sont des contrats Q9 v2 : ils ne se relâchent que par
décision datée. Le rapport JSON (`gnosix.parity-report.v1`) contient le sha256
et les dimensions des deux entrées, les mesures, les seuils et le verdict.
Code de sortie : `0` si conforme, `1` si un seuil est dépassé, `2` si une
image ne se lit pas.

```bash
tools/parity_diff.py reference-web.png capture-native.png \
  --report .ci-cache/parity-q9-v2/bureau/report.json
# PARITY PASS mae=0.0120 changed=0.0410 luma=0.0080

# Une surface seule (même rectangle dans les deux captures) :
tools/parity_diff.py web.png natif.png --crop 64,120,216,248 \
  --report .ci-cache/parity-q9-v2/bar-menu/report.json
```

`--crop X,Y,W,H` restreint la comparaison à un rectangle identique dans les
deux images (le rapport porte `crop`) ; un rectangle hors bornes est refusé.

Tests : `python3 -m unittest tools.test_parity_diff` (identique, dérive
tonale faible, changement local, dérive globale de luminance, dimensions
différentes, rapport CLI). Ils sont gatés par `cargo xtask ci` via le check
`tools-self-tests` (`python3 -m unittest discover -s tools -p 'test_*.py'`).

## États Q9 v2 à capturer

Même état, même taille de viewport, même horloge figée, mouvement réduit.

| état | web (`gnu6/desk`) | natif (`gnosix`) | statut |
|---|---|---|---|
| `bureau` | fixture `fixtures/scene-states/bureau.json` | `tools/nested-smoke.sh` avec Deck épinglé (`GNOS_NESTED_PINS`) | à apparier |
| `bar-menu` | menu contextuel ouvert sur l’horloge | `tools/nested-interact.sh` (`02-clock-menu.png`) | **pass** (2026-12-30) |
| `bar-edition` | mode édition : anneaux, `+` par zone, « Terminer » | `tools/nested-interact.sh` (`04-edit-mode.png`, `06b-after-done.png`) | **pass** (2026-12-30) |
| `utilities` | enveloppe quick-settings ouverte | `tools/nested-interact.sh` (`07-utilities.png`) | **pass** (2026-12-30) |
| `reglages` | Réglages › Apparence | `tools/nested-interact.sh` (`09-settings.png`) | **pass** (2026-12-30) |

Les captures de travail restent dans `.ci-cache/` (ignoré) ; un rapport
passant est cité par chemin et sha256 dans le registre d’audit, ou copié sous
`docs/evidence/` pour les états promus. Tant que la paire n’a pas été capturée
et passée sous les seuils, **C-001 reste ouvert**.

## Première paire réelle (2026-12-29)

`python3 tools/q9_v2_capture.py` capture le bureau vide en 916×1042 :
`tools/nested-smoke.sh` pour le natif, état dérivé `bureau-nu` chargé par
`tools/q9_web_capture.cjs` (Playwright) pour la maquette, puis
`tools/parity_diff.py` sur l'image entière et le crop rail. Résultats et
écarts dans [`../evidence/q9-v2/first-pair/README.md`](../evidence/q9-v2/first-pair/README.md).
Verdict de cette première paire : **fail** (`mae=0.0865`, `changed=0.7807`,
`luma=0.0916` ; rail `mae=0.0460`) — la mesure est réelle et reproductible,
les états Q9 v2 restent à figer pour atteindre les seuils. **C-001 ouvert.**

## Recapture après alignement de l’horloge (2026-12-29)

`tools/q9_v2_capture.py` résout désormais `--out` en chemin absolu (un
`XDG_STATE_HOME` relatif faisait relire le `deck.json` de l’hôte). Recapture à
taille égale 676×1005 (la taille du Hyprland imbriqué dépend de la fenêtre
hôte) : `mae` 0.0901 → 0.0900, `changed` 0.7671 → 0.7663 entre `parite30` et
le candidat avec l’horloge du bureau alignée sur `.dtclock` ; verdict
toujours **fail**. Détail et images : `docs/evidence/q9-v2/clock-parity/`.

## Paire `bureau-nu` passante (2026-12-29, MR !93)

La capture native est fixée à **916×1042** (redimensionnement de la fenêtre
hôte `aquamarine` du Hyprland imbriqué via `hl.dsp.window.resize`), avec
`LC_TIME=en_GB.UTF-8` pour la langue `en` de l’état figé et 1,2 s de
stabilisation avant `grim`. La matière du shell, la géométrie de la Bar
Agnosix et l’horloge du bureau sont alignées sur la maquette.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.020046** | **0.052008** | **0.019857** | **pass** |
| rail gauche 60×1042 | **0.010233** | **0.043426** | **0.008677** | **pass** |

Preuve : [`../evidence/q9-v2/q9-pass/`](../evidence/q9-v2/q9-pass/README.md).
Les états ouverts (`utilities`, `reglages`) restent à apparier ; voir leurs sections ci-dessous.

## Paire `bar-menu` passante (2026-12-30, MR !94)

Le même outil capture l’état `--state bar-menu` : le natif ouvre le menu du
module Clock par clic droit dans `tools/nested-interact.sh` (arrêt
`GNOS_INTERACT_STOP=bar-menu`, pointeur écarté après ouverture), la maquette
ouvre le menu `.envelope` par clic droit sur `.bar
.module[data-module=clock]`, et `tools/parity_diff.py` mesure l’image entière,
le rail et le crop menu 300 px.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019460** | **0.044026** | **0.019216** | **pass** |
| rail gauche 60×1042 | **0.010846** | **0.042434** | **0.009279** | **pass** |
| crop menu 300×1042 | **0.014830** | **0.037498** | **0.014296** | **pass** |

Alignements de la tranche : géométrie de la Bar Agnosix (padding 10, gap 6)
dans les placements, le routage pointeur et les reçus ; menu de module
Agnosix 166×158 ancré au centre du module, enveloppe +12 px, en-tête 18 px,
4 lignes de 32 px (`Modules settings`, `Bar menu`, `Move to the Deck`,
`Remove`) avec les icônes Tabler de la maquette et les actions associées ;
anneau primaire 2 px sur le module dont le menu est ouvert ; trait de contour
du champ shell 1 px à 7,92 % d’encre (remplace les bandes d’ombre peintes dans
le vide) ; horloge bureau 36,4 px avec interlettrage 0,01 em et date sur 16 px.
Le harnais imbriqué converge désormais sur le curseur du compositeur imbriqué
et gare sa fenêtre hôte hors des zones d’entrée du gnosix live de l’hôte
(`WINDOW_PARKED`), ce qui élimine les clics perdus sur les cibles étroites.

**Non-régression `bureau-nu`** (même binaire) : pleine image `mae=0.019255`,
`changed=0.042145`, `luma=0.019023` (**pass**) ; rail `mae=0.010330`,
`changed=0.043522`, `luma=0.008775` (**pass**). Preuve :
[`../evidence/q9-v2/bar-menu/`](../evidence/q9-v2/bar-menu/README.md).

## Paire `bar-edition` passante (2026-12-30, MR !95)

`python3 tools/q9_v2_capture.py --state bar-edition` ouvre le menu du module
Clock au clic droit, passe au menu de la Bar puis à l’édition côté natif
(`GNOS_INTERACT_STOP=bar-edition`, pointeur écarté, 1,6 s de pose) et côté
maquette (`barmenu.bar` puis `barmenu.edit`). L’outil fige l’horloge avant la
capture native et attend le début d’une minute si nécessaire, pour que les
deux captures tombent dans la même minute.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019381** | **0.043250** | **0.019147** | **pass** |
| rail gauche 60×1042 | **0.011854** | **0.062572** | **0.010296** | **pass** |
| crop édition 300×1042 | **0.014332** | **0.035067** | **0.013834** | **pass** |

Alignements de la tranche : les `+` sont des enfants du flux de la Bar
(40 px, un après chaque zone) et les placements suivent le même flux (fenêtre
active à 343,9–430,2, fin à 708–986, `+` de fin à 992–1032) ; anneaux
d’édition 1 px `well-edge` dans les modules ; `+` 1 px `well-edge` avec glyphe
`plus` 22 px primaire ; suppression de la pastille flottante « Done editing »,
la sortie passant par Échap ou par la ligne « Done »/« Terminer » du menu
d’ajout. Le test `the_edit_mode_reflows_the_bar_like_the_maquette` fige ces
centres.

**Non-régression** (même binaire) : `bureau-nu` `mae=0.019285`,
`changed=0.042131`, `luma=0.019053`, rail `mae=0.011022`, `luma=0.009475` ;
`bar-menu` `mae=0.019490`, `changed=0.044025`, `luma=0.019245`, rail
`mae=0.010676`, `luma=0.009107`. Preuve :
[`../evidence/q9-v2/bar-edition/`](../evidence/q9-v2/bar-edition/README.md).
`tools/nested-interact.sh` complet rend `INTERACT_OK`.

## État `utilities` passant (2026-12-30, MR !96–!97)

`python3 tools/q9_v2_capture.py --state utilities` ouvre l’enveloppe
quick-settings native par clic sur les statuts (`GNOS_INTERACT_STOP=utilities`,
capture `07-utilities.png`) et la maquette par clic sur
`.bar .module[data-module=quick-settings]`. Le panneau natif est réécrit en
enveloppe Agnosix (hull 327×260, contenu 303×236, 7 lignes de 32 px gap 2,
moitiés 150,5 px, interrupteurs 34×20, boutons ±5 de 32 px à 179/271 px,
sections dépliables en place) ; les effets typés et la télémétrie
`GNOS_UX_UTILITIES` restent la source des actions. Le harnais transmet au web
l’état observé volume/luminosité/sourdine (`Q9_QUICK_STATE`,
`quick-state.json`) pour comparer le rendu à entrée égale. Le module des
statuts porte l’anneau primaire 2 px pendant que l’enveloppe est ouverte.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019993** | **0.044514** | **0.019787** | **pass** |
| rail gauche 60×1042 | **0.010834** | **0.041651** | **0.009259** | **pass** |
| enveloppe (crop 0,740,440×212) | **0.011996** | **0.054953** | **0.011650** | **pass** |

Défauts de maquette non répliqués : `Son` (au lieu de `Sound`) et débordement
d’un SSID long (le natif ellipse ; la fixture web garde `gnu6-lab`). Le badge
de notification simulé et le style/composition du Deck (V-006/V-007) restent
comptés dans les seuils pleine image, qui passent. **C-001 reste ouvert pour
`reglages`.** Preuve :
[`../evidence/q9-v2/utilities/`](../evidence/q9-v2/utilities/README.md).

**Non-régression** (même binaire) : `bureau-nu` `mae=0.019376`,
`changed=0.042307`, `luma=0.019143`, rail `mae=0.010828`, `luma=0.009276` ;
`bar-menu` `mae=0.019481`, `changed=0.044049`, `luma=0.019237`, rail
`mae=0.010868`, `luma=0.009302` ; `bar-edition` `mae=0.019301`,
`changed=0.043246`, `luma=0.019069`, rail `mae=0.011618`, `luma=0.010060`.
`tools/nested-interact.sh` complet rend `INTERACT_OK`.

## État `reglages` passant (2026-12-30, MR !98)

`python3 tools/q9_v2_capture.py --state reglages` ouvre Réglages depuis le
jeton Settings du Deck (`GNOS_INTERACT_STOP=reglages`, `09-settings.png`) et
Apparence côté maquette ; l’état web reçoit `reducedMotion: system`. Le
panneau devient la carte flottante Agnosix (nav deux colonnes, carte page
`surface-2` à coins 10, fond de matière `settings_slab` derrière le Deck) et
la page Apparence reprend ses groupes, segments et curseurs ; le Deck prend
le style 48×67 ivoire, les jetons ronds et la poignée 32×67.

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.018327** | **0.065850** | **0.017719** | **pass** |
| rail gauche 60×1042 | **0.012828** | **0.046657** | **0.011288** | **pass** |
| page Apparence 388×736 | **0.011949** | **0.073814** | **0.012016** | **pass** |
| nav + panneau 846×765 | **0.010861** | **0.058854** | **0.010257** | **pass** |

Écarts résiduels : pages labo Mouvements/Contrôles/Lab absentes de la nav
native (S-006) ; indice français non traduit côté maquette ; composition de
la main native contre fixture simulée + macro. Le rendu matériel des nouveaux
champs lumière/grain/verre et le thème clair complet d’Ivory restent à faire.
Preuve : [`../evidence/q9-v2/reglages/`](../evidence/q9-v2/reglages/README.md).

**Non-régression après le restyle du Deck** : `bureau-nu` `mae=0.016965`,
`changed=0.039965`, `luma=0.016768`, rail `0.010153`/`0.008597` ;
`bar-menu` `mae=0.017169`, `changed=0.041813`, `luma=0.016961`, rail
`0.010669`/`0.009101` ; `bar-edition` `mae=0.016989`, `changed=0.041009`,
`luma=0.016793`, rail `0.011418`/`0.009858` ; `utilities` `mae=0.017523`,
`changed=0.042582`, `luma=0.017331`, rail `0.010504`/`0.008928`.
`tools/nested-interact.sh` complet rend `INTERACT_OK` (y compris la nav
Réglages compacte sur l’output 698×573 du harnais).
