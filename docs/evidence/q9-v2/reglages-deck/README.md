# Q9 v2 — paire `reglages-deck` 916×1042 passante (2026-12-30)

**Commande :**

```bash
python3 tools/q9_v2_capture.py --state reglages-deck \
  --scene <gnos-ux-scene> --out <abs-out>
```

Le natif ouvre Réglages depuis le module Settings du Deck, navigue vers la
page **Deck** (`GNOS_INTERACT_STOP=reglages-deck`, capture
`09b-settings-deck.png`), puis clique le segment **Card form › Tarot** :
le harnais vérifie le reçu
`GNOS_UX_SETTINGS_LIVE surface=DeckCardForm choice=2 outcome=Ok(())` et
l’écriture `"card_form": "tarot"` dans `surfaces.json` avant de sortir
(`REGLAGES_DECK_CAPTURE_OK`). La maquette ouvre Réglages et la page
`deck` (`[data-page="deck"]`), pointeur écarté, mouvement réduit.

**Résultats — seuils `mae ≤ 0.035`, `changed ≤ 0.20`, `luma ≤ 0.02` :**

| comparaison | mae | changed | luma | verdict |
|---|---|---|---|---|
| pleine image 916×1042 | **0.019338** | **0.068371** | **0.018694** | **pass** |
| rail gauche 60×1042 | **0.007204** | **0.028519** | **0.007165** | **pass** |
| page Réglages 388×736 | **0.015093** | **0.088739** | **0.015071** | **pass** |
| nav + panneau 846×765 | **0.012266** | **0.066005** | **0.011618** | **pass** |

Ce qui a été implémenté pour cette paire (ADR-017) :

- **Contrôles `DeckLookPrefs`** sur la page Deck : forme des cartes (Tuile /
  Carte / Tarot, segment), face (Ivoire / Sombre), taille 36–72 px
  (curseur), nom au survol (`Toggle`), hauteur du nom 18–40 px, forme des
  modules (Jetons / Cartes), taille des jetons 40–100 %, composition de la
  main (Rangée / Éventail), arc 0–100, rotation 0–20° et élévation 0–30 px ;
  les lignes dépendantes disparaissent quand leur mode est inactif
  (face en tuile, hauteur si nom coupé, taille des jetons en cartes, curseurs
  d’éventail en rangée).
- **`DeckReserve`** (`reserve_deck`) alimente
  `edge_reservation::edge_zones_with_deck` : la bande du Deck est réservée
  aux fenêtres sur son bord quand l’interrupteur est activé.
- **Page Deck Agnosix** : groupes Place / Cartes / Modules / Composition /
  La vague, lignes flex de la maquette (contrôle à droite du libellé s’il
  tient, dessous sinon ; aide repliée dans la colonne du libellé), bascules
  34×20 (`SettingsLine::Toggle`), segments et curseurs 160 px + valeur 64 px,
  barre de défilement Agnosix (`layout_deck`, `deck_row`). Les contrôles de
  profil (bord, masqué, grossissement, portée, tempo) sont des
  segments/curseurs quand le client de profil est compilé, des valeurs
  sinon ; `Deck form` et `Tab shoulders` quittent la page (valeurs
  conservées).
- **Budget SUR-012** : la page ne crée ni page ni dépassement ; sur les faits
  par défaut l’inventaire passe de 113 à **121** contrôles (les huit
  contrôles visibles par défaut ; les lignes d’éventail sont dépendantes et
  les contrôles de profil sont des valeurs sans client de profil). Tests :
  `the_deck_page_exposes_the_deck_look_controls`,
  `the_deck_page_steps_the_wave_when_writable`,
  `set_deck_edge_writes_the_exact_edge_or_auto`,
  `deck_rows_wrap_like_the_mockups_flex_rows`,
  `settings_controls_hold_their_ratchet`.

**Limites documentées :** la forme des modules n’offre encore que Jetons et
Cartes (les modes « Bouton + menu » et « Selon la place » de la maquette,
les jetons serrés au repos, le seuil du menu et le réglage « Entre les
groupes » restent à porter) ; les lignes de module et l’AppStack sous la
ligne de flottaison gardent leur modèle natif ; la capture compare la page
visible et son défilement commun.

**Non-régression (même binaire) :**

| état | mae | changed | luma | rail mae | rail luma |
|---|---|---|---|---|---|
| `reglages` | 0.018733 | 0.064056 | 0.018123 | 0.010229 | 0.010206 |
| `bureau-nu` | 0.017920 | 0.038027 | 0.017812 | 0.007248 | 0.007209 |
| `bar-menu` | 0.018093 | 0.040450 | 0.017987 | 0.007889 | 0.007832 |
| `bar-edition` | 0.017951 | 0.039100 | 0.017839 | 0.008614 | 0.008505 |
| `utilities` | 0.018372 | 0.041206 | 0.018307 | 0.007965 | 0.007912 |
| `applications` | 0.018013 | 0.052893 | 0.017360 | 0.010289 | 0.010266 |
| `matiere` | 0.018417 | 0.041826 | 0.018288 | 0.007306 | 0.007255 |
| `ivoire` | 0.008524 | 0.042949 | 0.008248 | 0.008223 | 0.008209 |
| `deck-formes` | 0.008560 | 0.039963 | 0.008093 | 0.007251 | 0.007212 |
| `deck-eventail` | 0.018194 | 0.038499 | 0.018113 | 0.007251 | 0.007212 |
| `deck-tuiles` | 0.004429 | 0.025440 | 0.004195 | 0.007251 | 0.007212 |
