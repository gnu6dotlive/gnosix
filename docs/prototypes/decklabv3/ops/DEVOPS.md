# DevOps du labo — la chaîne locale

**Date :** 2026-12-10. **Lieu :** `docs/prototypes/decklabv3/`. **Principe :** tout se prouve en
local ; aucun pipeline distant (forge ou GitHub) n'est un banc d'essai. Aucun `sudo` ; toute élévation passe par
`pkexec`/polkit et n'est pas nécessaire ici.

## 1. La chaîne, pas à pas

Depuis `docs/prototypes/decklabv3/` :

```bash
python3 build.py                         # écrit ../decklabv3.html (hors ligne)
node --test tests/                       # le moteur pur, en node
QA_FUZZ_SEED=2026 node qa/run.cjs /tmp/opencode/qa-2026
QA_FUZZ_SEED=7    node qa/run.cjs /tmp/opencode/qa-7
QA_FUZZ_SEED=99   node qa/run.cjs /tmp/opencode/qa-99
python3 ops/tools/check_ops.py           # la cohérence de cette suite
```

**Ordre.** `build.py` d'abord : la page est le produit que la QA ouvre. Les tests node ne dépendent
pas de la page ; la QA dépend du build. `check_ops.py` ne dépend de rien et peut tourner à tout
moment.

**Sorties.** Les captures de la QA vont **hors du dépôt** (un dossier temporaire à vous). Le dépôt
ignore `docs/prototypes/*/qa-out/` ; ne réintroduisez pas ces images.

**Prérequis observés.** `node --version` (le worktree tourne avec Node 26 côté machine), Python 3, et
le Chromium sans tête épinglé par `v3:qa/run.cjs:6` :

```
~/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell
```

`qa/run.cjs` accepte le chemin du navigateur en `argv[4]` ; c'est le point d'entrée pour un autre
Chromium. `playwright-core` est chargé depuis
`/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core` (`v3:qa/run.cjs:2`) : ce n'est
pas une dépendance déclarée du dépôt, c'est un chemin de la machine. **C'est un blocage
d'automatisation** (`DL-017`).

## 2. Ce que chaque commande prouve

| Commande | Prouve | Ne prouve pas |
|---|---|---|
| `build.py` | les imports résolvent, les icônes sont littérales, la page s'assemble | que la page fonctionne |
| `node --test tests/` | les modules purs (scène, tx, wm, profil, mouvement, a11y, réglages, fuzz node) | le rendu, le DOM, le vrai clic |
| `qa/run.cjs` | le DOM, les gestes, les surfaces, le focus, les contrôles vivants, le fuzz navigateur | la perception, le lecteur d'écran, un autre navigateur |
| `check_ops.py` | la cohérence documentaire et les références | la vérité des affirmations |

## 3. Graines et stabilité

- La graine du fuzz navigateur est `QA_FUZZ_SEED` (`v3:qa/run.cjs:1093`). Trois graines sont la
  convention : **2026**, **7**, **99**.
- **OBSERVÉ après 8n et Q-14, 2026-12-10 :** 1013/1013 (2026), 1013/1013 (7), 1014/1014 (99). Le total varie d'une unité,
  sans échec ; la cause probable est une ligne de profil de rail absente quand une Bar est cachée
  (`DL-016`, HYPOTHÈSE). **Ne pas « corriger » en ajoutant un contrôle** : comprendre la ligne
  manquante d'abord.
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
| Chemin du navigateur codé en dur | `v3:qa/run.cjs:6` | variable d'environnement + argv, déjà partiellement là |
| `playwright-core` hors dépôt | `v3:qa/run.cjs:2` | déclarer la dépendance ou figer un conteneur |
| Total de QA dépendant de la graine | `DL-016` | stabiliser la ligne, ou annoncer le total par section |
| Pas de script unique | `DL-017` | un `ops/tools/ci.sh` décrit ci-dessous |
| Pas de conteneur figé | le contrat renvoie à `tools/ci-container.sh` ; **il n'existe pas dans ce worktree** (OBSERVÉ) | le créer ailleurs, ou documenter l'absence |
| Horloge réelle | 8h a corrigé un contrôle qui échouait quand la minute tournait | garder le journal du store et ignorer la taille de l'horloge dans ce contrôle |
| Captures non comparées | `v3:qa/run.cjs:28` | baseline ou limite écrite |

### Le script unique, décrit (pas écrit ici)

`ops/tools/ci.sh` (à créer quand l'opérateur l'autorise, **hors de `src/`**) :

```
set -euo pipefail
cd docs/prototypes/decklabv3
python3 build.py
node --test tests/
for seed in 2026 7 99; do QA_FUZZ_SEED=$seed node qa/run.cjs "${TMPDIR:-/tmp}/qa-$seed"; done
python3 ops/tools/check_ops.py
```

Il doit : échouer au premier échec, écrire hors du dépôt, imprimer les trois totaux, et ne jamais
pousser. Le conteneur (si un jour) fige Node, Python et Chromium ; il ne remplace pas la preuve
locale, il la rend reproductible.

## 7. Sécurité et limites de la machine

- Pas de `sudo` ; pas de `pkill -f` ni `pgrep -f` ; pas de parcours de `/` entier.
- Ne pas toucher à la session vivante de l'opérateur : le navigateur sans tête du labo est le seul
  navigateur autorisé.
- Les fichiers de travail restent dans un dossier temporaire à vous ; seuls les livrables entrent
  dans le dépôt.
- Le labo ne parle pas à Hyprland, à logind ni au bus de notifications ; il n'a pas de privilège et
  n'en demande pas.
