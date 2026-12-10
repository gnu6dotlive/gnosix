# decklab — suite documentaire d'industrialisation

**Date :** 2026-12-10. **Périmètre :** le labo du bureau Gnosix, `docs/prototypes/decklabv3/`.
**Langue :** français. **Opérateur :** décideur unique ; cette suite ne décide rien.

## Ce que cette suite est, et n'est pas

C'est une **carte de travail** : ce qui marche, ce qui manque, ce qu'il faut décider, comment
vérifier, et où chaque fait a été lu. Elle ne remplace ni le code, ni `revue/04-architecture.md`
(le journal des tranches 7a–8h), ni `parite-v2.md` (la matrice de parité). Elle les **absorbe**
sans les supprimer et dit lequel fait foi en cas de désaccord :

1. le code et les contrôles exécutés (OBSERVÉ) ;
2. `docs/status/STATUS.md` du shell pour ce que le shell revendique ;
3. cette suite pour l'état du **labo** ;
4. `parite-v2.md` pour le détail comportement par comportement de la v2 ;
5. `revue/04-architecture.md` pour l'histoire des décisions.

## Conventions de preuve

| Classe | Sens | Marque |
|---|---|---|
| OBSERVÉ | exécuté ou vu ici, daté, avec la page et le geste | `OBSERVÉ` |
| QUALIFIÉ | lu dans le code, avec `fichier:ligne` | `QUALIFIÉ` |
| SOURCE-QUALIFIÉ | source externe datée (voir `SOURCES.md`) | `SOURCE-QUALIFIÉ` |
| HYPOTHÈSE | inférence non vérifiée | `HYPOTHÈSE` |

Une référence de code s'écrit `préfixe:chemin:ligne`. Les préfixes :

| Préfixe | Racine |
|---|---|
| `v3:` | `docs/prototypes/decklabv3/` |
| `v2:` | `docs/prototypes/decklabv2/` |
| `shell:` | la racine du worktree `decklabv1` (le dépôt `gnosix`) |
| `ds:` | `~/Projects/gnosix.ds/` |
| `cael:` | `~/Projects/caelestia/` |
| `ops:` | `docs/prototypes/decklabv3/ops/` |

`tools/check_ops.py` vérifie que chaque référence résout et que la ligne existe.

## Les documents

| Fichier | À quoi il sert | Qui le met à jour | Quand |
|---|---|---|---|
| `00-INDEX.md` | ce point d'entrée, les conventions, l'ordre de lecture | celui qui ajoute un document | à chaque nouveau document |
| `STATUS.md` | l'état réel daté, les chiffres, les limites, les écarts avec le shell | celui qui termine une tranche | à chaque tranche |
| `ROADMAP.md` | les tranches 8i et suivantes : but, dépendances, critères, risques, taille | celui qui planifie | après chaque décision d'opérateur |
| `CAPABILITY_MATRIX.md` | capacité × (v2, v3, shell) × état × preuve | celui qui ferme ou ouvre une capacité | à chaque tranche |
| `data/capabilities.json` | la même matrice, lisible par une machine | idem | idem |
| `ISSUES.md` | le registre local `DL-NNN` : reproduction, cause, critère, tranche | celui qui instruit un signalement | à chaque signalement ou correction |
| `data/issues.json` | le registre, lisible par une machine | idem | idem |
| `FOCUS-AUDIT.md` | matrice surface × déclencheur, conflits, modèle cible du focus | celui qui touche au focus ou à la fermeture | avant et après la tranche 8i |
| `REDESIGN-BRIEF.md` | inventaire des composants, diagnostic Material 3 / caelestia, directions | celui qui prépare la refonte | avant la tranche 8r |
| `DEVOPS.md` | la chaîne locale, les commandes, les règles de commit, « fini » | celui qui outille | quand la chaîne change |
| `QA-STRATEGY.md` | les couches de test, la couverture, les zones sans test, les contrôles instables | celui qui ajoute ou répare un contrôle | à chaque tranche |
| `DECISIONS.md` | décisions prises (renvois) puis questions ouvertes `Q-NN` | l'opérateur répond ; l'agent consigne | à chaque décision |
| `RISKS.md` | risques techniques, de temps, de divergence, de dette | celui qui planifie | à chaque tranche |
| `SOURCES.md` | chaque source externe : titre, URL, date, ce qu'elle établit | celui qui cite | à chaque nouvelle source |
| `tools/check_ops.py` | vérifie la cohérence de la suite (ids, renvois, JSON, attribution) | celui qui modifie la suite | à chaque modification |

## Ordre de lecture

1. **Vous arrivez :** `00-INDEX.md` (ici) → `STATUS.md` → `DECISIONS.md` (la première question).
2. **Vous prenez une tranche :** `ROADMAP.md` → `ISSUES.md` (les `DL-NNN` de la tranche) →
   `CAPABILITY_MATRIX.md` → le code et `revue/04-architecture.md`.
3. **Vous touchez au focus :** `FOCUS-AUDIT.md` d'abord ; c'est là que les règles se contredisent.
4. **Vous touchez aux composants :** `REDESIGN-BRIEF.md` puis `ds:` et `cael:`.
5. **Vous vérifiez :** `DEVOPS.md` et `QA-STRATEGY.md`, puis `python3 ops/tools/check_ops.py`.

## Ce qui fait foi, et ce qui ne fait pas foi

- `parite-v2.md` reste la **référence comportement par comportement** de la v2. La
  `CAPABILITY_MATRIX.md` en est la vue d'ensemble ; en cas de désaccord sur un détail, `parite-v2.md`
  gagne, et la ligne de la matrice est corrigée.
- `revue/04-architecture.md` reste le **journal** des tranches. Les documents `ops/` racontent l'état
  et les décisions, pas l'histoire.
- Le `STATUS.md` du shell (`shell:docs/status/STATUS.md:26`) est la **frontière des affirmations du
  produit**. Le labo ne peut pas revendiquer plus que lui ; il peut revendiquer moins.

## Vérifier la suite

```bash
cd <racine du worktree decklabv1>
python3 docs/prototypes/decklabv3/ops/tools/check_ops.py
```

Le contrôle vérifie : les livrables présents, les identifiants uniques, `I1`–`I8` couverts, les
renvois `DL-` / `CAP-` / `Q-` définis, les JSON conformes, chaque `préfixe:chemin:ligne` résolu,
et l'absence de marqueur d'attribution. Il ne vérifie pas la vérité des affirmations : c'est le rôle
des classes de preuve.
