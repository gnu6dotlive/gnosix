# Q9 v2 — paire `deck-tuiles` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state deck-tuiles \
  --scene <gnos-ux-scene> --out <abs-out>
```

L’état active la forme tuile (`cardForm: tile`, taille 48 px) avec les
modules en cartes (`moduleForm: cards`) sur une rangée.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.004489** | **0.025417** | **0.004254** | **pass** |
| rail gauche 60×1042 | **0.007452** | **0.028551** | **0.007413** | **pass** |

Ce qui a été implémenté pour cette paire :

- la tuile est un carré sombre `#252b31`, bord `#454c54`, coins 12 px,
  sans nom ni coins de carte, pastille transparente à 64 % de la largeur
  avec l’icône à 70 % (couleur d’application de la maquette pour les
  modules) ; la face ivoire/sombre n’est pas appliquée à la tuile (règle
  `cardFace` de la maquette) ;
- les modules en cartes suivent la forme et la taille de la carte (48×48 en
  tuile) et perdent leur nom en tuile comme dans la maquette ;
- l’état complète la matrice Q9 des formes avec `deck-formes` (tarot, face
  sombre) et `deck-eventail` (rangée/éventail, carte à jouer).

**Limites documentées :** mêmes écarts de fixture que les autres états Deck
(7 cartes web contre 5 natives, noms différents) ; les icônes de module
utilisent les glyphes Tabler/Gnosix et non les glyphes d’application de la
fixture.

**Non-régression :** voir `../deck-eventail/README.md` (les huit états Q9
v2 antérieurs passent avec le même binaire).
