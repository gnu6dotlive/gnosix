# DevOps du labo — la chaîne locale

**Date :** 2026-12-10. **Lieu :** `docs/prototypes/decklabv3/`. **Principe :** tout se prouve en
local ; aucun pipeline distant (forge ou GitHub) n'est un banc d'essai. Aucun `sudo` ; toute élévation passe par
`pkexec`/polkit et n'est pas nécessaire ici.

## 1. La chaîne, pas à pas

Depuis `docs/prototypes/decklabv3/` :

```bash
tools/ci.sh                              # tout, dans l'ordre, un seul code de sortie (8t)
```

Le script enchaîne les commandes que voici, et peut se remplacer par elles :

```bash
python3 build.py                         # écrit ../decklabv3.html (hors ligne)
node --test tests/                       # le moteur pur, en node
QA_FUZZ_SEED=2026 node qa/run.cjs <hors-dépôt>/2026
QA_FUZZ_SEED=7    node qa/run.cjs <hors-dépôt>/7
QA_FUZZ_SEED=99   node qa/run.cjs <hors-dépôt>/99
python3 ops/tools/check_ops.py           # la cohérence de cette suite
```

Variables : `DECKLAB_CHROME` (le Chromium sans tête), `DECKLAB_PLAYWRIGHT` (le dossier de
`playwright-core`), `DECKLAB_QA_OUT` (les sorties, hors du dépôt ; par défaut
`${TMPDIR:-/tmp}/decklabv3-qa`), `DECKLAB_SEEDS` (par défaut `2026 7 99`), `QA_ARIA_UPDATE=1`
(réécrit la baseline ARIA, à relire avant de la committer). Le script affiche les versions de node,
python, Playwright et Chromium, un résumé par étape, et sort en 0 seulement si tout passe. Il ne
pousse jamais.

**Ordre.** `build.py` d'abord : la page est le produit que la QA ouvre. Les tests node ne dépendent
pas de la page ; la QA dépend du build. `check_ops.py` ne dépend de rien et peut tourner à tout
moment.

**Sorties.** Les captures de la QA vont **hors du dépôt** (un dossier temporaire à vous). Le dépôt
ignore `docs/prototypes/*/qa-out/` ; ne réintroduisez pas ces images.

**Prérequis observés.** `node --version` (le worktree tourne avec Node 26 côté machine), Python 3, et
le Chromium sans tête épinglé par `v3:qa/run.cjs:9` :

```
~/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell
```

`qa/run.cjs` accepte le chemin du navigateur en `argv[4]` ou `DECKLAB_CHROME`, et `playwright-core`
en `argv[3]` ou `DECKLAB_PLAYWRIGHT` ; par défaut, `playwright-core` est celui de
`/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core`, un chemin de la machine et
non une dépendance déclarée du dépôt. **Pas de conteneur** (limite écrite, `DL-017`) : les versions
sont affichées par `tools/ci.sh` et notées ici (OBSERVÉ 2026-12-10 : Playwright 1.62.0-alpha,
chromium headless shell 1228).

## 2. Ce que chaque commande prouve

| Commande | Prouve | Ne prouve pas |
|---|---|---|
| `build.py` | les imports résolvent, les icônes sont littérales, la page s'assemble | que la page fonctionne |
| `node --test tests/` | les modules purs (scène, tx, wm, profil, mouvement, a11y, réglages, fuzz node) | le rendu, le DOM, le vrai clic |
| `qa/run.cjs` | le DOM, les gestes, les surfaces, le focus, les contrôles vivants, le fuzz navigateur | la perception, le lecteur d'écran, un autre navigateur |
| `check_ops.py` | la cohérence documentaire et les références | la vérité des affirmations |

## 3. Graines et stabilité

- La graine du fuzz navigateur est `QA_FUZZ_SEED` (`v3:qa/run.cjs:2897`). Trois graines sont la
  convention : **2026**, **7**, **99**.
- **OBSERVÉ après 9e (en local), 2026-12-11 :** 1741/1741 sur la graine 7 ; les trois graines par `tools/ci.sh` à l'intégration.
- **OBSERVÉ après 9d, 2026-12-11 :** 1668/1668 sur les trois graines (2026, 7, 99), par `tools/ci.sh` (1448 après 8t, 1494 après 8u, 1538 après 8v, 1551 après 8w, 1584 après 8x, 1601 après 8y, 1617 après 8z, 1642 après 9a, 1649 après 9b, 1659 après 9c). Avant 8t, le total
  variait d'une unité sans échec ; la cause était une ligne de profil de rail absente quand une Bar est cachée
  (`DL-016`, QUALIFIÉ) : corrigée en 8t, les lignes de `decklab.checks()` sont fixes.
- Les contrôles vivants (`decklab.checks()`) mesurent la forme, la marge, le confinement et les
  cibles. Ils sont plus chers que `modelChecks()` ; le fuzz les lance tous les 40 pas.

## 4. Règles de commit et de branche

- **Branche de travail :** `campaign/decklab-v2-20261209`. Depuis le 2026-12-10, `origin` est la forge
  privée (`gnu6/gnosix` sur `git.lab.local`) : la branche y vit, et elle rejoint `main` par une MR
  dont le pipeline (`cargo xtask ci`) est vert. GitHub (`gnu6dotlive/gnosix`, remote `github`, en
  lecture seule) n'est que le miroir de publication de `main` et des tags ; les issues publiques y
  restent. Le labo v3 est le labo actif ; la v2 est gelée (D6).
- **Un commit = une tranche cohérente.** Le message existant est de la forme
  `decklabv3 tranche 8h: notifications` ; garder ce style, en anglais ou en français, mais court et
  factuel.
- **Aucune attribution.** Pas de nom d'agent, de modèle ou de harnais, pas de mention de co-auteur, pas de
  mention de génération automatique. Le travail appartient à l'opérateur et au dépôt.
- **Pousser est explicite.** Un push n'est pas automatique ; il se demande. Le contrat de cette suite
  interdit tout push.
- **Ne pas absorber le travail des autres.** `git status` avant de committer ; ne pas `reset`,
  `restore` ou `stash` des changements que vous n'avez pas faits.
- **La v2 ne se modifie pas** sans décision (D6). Si un correctif de la v2 est décidé, il est daté et
  documenté.

## 5. Définition de « fait »

Une tranche est finie quand, **dans cet ordre** :

1. `python3 build.py` passe, et la page est régénérée ;
2. `node --test tests/` est vert, avec le nombre de tests attendu ;
3. `node qa/run.cjs` est vert sur les trois graines, ou l'écart est expliqué et consigné ;
4. `check_ops.py` passe ;
5. `STATUS.md` porte la date, la tête et les chiffres ;
6. `CAPABILITY_MATRIX.md` et `data/capabilities.json` sont à jour ;
7. `ISSUES.md` et `data/issues.json` sont à jour (une question fermée n'est pas un `DL` fermé sans
   preuve) ;
8. le journal `revue/04-architecture.md` raconte la tranche en quelques lignes ;
9. `git status` ne montre que les fichiers voulus ; aucun fichier hors du périmètre n'a changé ;
10. `le contrôle d'attribution de `check_ops.py`` ne rend rien.

## 6. Ce qui bloque une CI locale reproductible

| Blocage | Preuve | Parade proposée |
|---|---|---|
| Chemin du navigateur codé en dur | `v3:qa/run.cjs:9` | ~~fait en 8t~~ : `DECKLAB_CHROME` ou argv |
| `playwright-core` hors dépôt | `v3:qa/run.cjs:8` | `DECKLAB_PLAYWRIGHT` ou argv ; **reste** un chemin de la machine (limite) |
| Total de QA dépendant de la graine | `DL-016` | ~~fait en 8t~~ : lignes fixes |
| Pas de script unique | `DL-017` | ~~fait en 8t~~ : `tools/ci.sh` |
| Pas de conteneur figé | le contrat renvoie à `tools/ci-container.sh` ; **il n'existe pas dans ce worktree** (OBSERVÉ) | **limite écrite** : versions affichées et notées, pas figées |
| Horloge réelle | 8h a corrigé un contrôle qui échouait quand la minute tournait ; deux autres échouaient encore en 8t | ~~fait en 8t~~ : chiffres à chasse fixe, la taille de l'horloge ne change plus |
| Captures non comparées | `v3:qa/run.cjs:31` | `Q-18` : baseline ARIA (`qa/aria/`) ; **les pixels restent une limite** |

### Le script unique (écrit en 8t)

`tools/ci.sh`, hors de `src/`. Il ne s'arrête pas au premier échec : il joue toutes les étapes, pour
que le résumé dise tout ce qui casse, et sort en 1 si une seule a échoué. Il écrit hors du dépôt,
imprime les totaux de chaque graine, et ne pousse jamais. Un conteneur, si un jour, figerait Node,
Python et Chromium ; il ne remplacerait pas la preuve locale, il la rendrait reproductible.

## 7. Sécurité et limites de la machine

- Pas de `sudo` ; pas de `pkill -f` ni `pgrep -f` ; pas de parcours de `/` entier.
- Ne pas toucher à la session vivante de l'opérateur : le navigateur sans tête du labo est le seul
  navigateur autorisé.
- Les fichiers de travail restent dans un dossier temporaire à vous ; seuls les livrables entrent
  dans le dépôt.
- Le labo ne parle pas à Hyprland, à logind ni au bus de notifications ; il n'a pas de privilège et
  n'en demande pas.
