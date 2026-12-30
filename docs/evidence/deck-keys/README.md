# Dispersion clavier des jetons (V-006) — capture imbriquée `01e-deck-keys.png` (2026-12-30)

**Commande :**

```bash
GNOS_INTERACT_STOP=deck-keys \
  tools/nested-interact.sh <gnos-ux-scene>
```

Le harnais envoie `SIGUSR1` au processus de scène (le clavier du shell prend
la Bar : `GNOS_UX_BAR_KEYS state=start module=Workspaces`), appuie sur
**Tab** pour passer de la Bar à la région Deck (`state=focus region=deck
module=gnosix.dictation`), pointe le pointeur ailleurs sur le bureau pour
que seule la présence clavier arme l’écartement, puis capture la rangée :
les trois jetons (micro, réglages, applications) sont **écartés**
(`DECK_KEYS_REST_PITCH=18.6` → `DECK_KEYS_SPREAD_PITCH=39.5`), le jeton
courant porte l’anneau primaire. L’écartement suit le ressort d’approche
de la maquette (`GNOS_UX_DECK_SPREAD state=settled value=1.000 frames=55`,
`approach(..., 70 / tempo)` : 70 ms de constante, 55 images avant
stabilisation) ; la flèche droite déplace l’anneau sur le module suivant
(`module=gnosix.settings`), **Tab** revient à la Bar
(`state=focus region=bar module=Workspaces`) et les jetons se resserrent
avec le même ressort (`value=0.000 frames=54`, `DECK_KEYS_BACK_PITCH=18.6`) ;
**Échap** rend le clavier (`state=stop reason=escape`). Sortie :
`DECK_KEYS_OK`.

**Implémentation (ADR-018 / V-006) :**

- `bar_keys.rs` porte `DeckKeyTarget { Module(DeckModuleId), Menu }` et le
  champ `BarKeys::deck` : depuis la Bar, **Tab** (ou Maj+Tab) entre dans la
  région Deck (premier module peint, ou jeton unique « Modules » quand la
  forme est un menu) ; les flèches parcourent la rangée (bornée aux extrémités),
  Entrée/Espace active le module (ou ouvre la fiche Modules), Tab revient à la
  Bar, Échap rend le clavier ; toute sortie du mode clavier (pointeur, inactivité,
  signal, module utilisé) efface le focus Deck.
- `SceneHost::module_spread_target()` réunit surface ouverte, proximité du
  pointeur et clavier sur un module ; `tick_deck_spread` fait approcher
  `DeckLook::module_spread` (0–1) exponentiellement
  (`deck::spread_approach`, constante 70 ms / tempo, réduction immédiate),
  l’écart des jetons étant interpolé `−0,42 × jeton` → `0,75 × écart` ; le
  ressort est conduit par le driver de mouvement (`tick_deck`) et le reçu
  `GNOS_UX_DECK_SPREAD state=settled value=… frames=…` horodate la
  stabilisation. `deck_key_focus_module()`/`deck_key_focus_menu()` peignent
  l’anneau primaire du jeton focalisé dans `deck_dock.rs`.
- Télémétrie : `GNOS_UX_BAR_KEYS state=focus region=deck|bar module=…`,
  `state=use region=deck module=…` ; géométrie dans `GNOS_UX_DECK`
  (`modules=[…]`), écart mesuré par le harnais (`DECK_KEYS_*_PITCH`).
- Tests : `deck_focus_steps_along_the_row_and_holds_at_its_ends`,
  `the_keyboard_on_a_deck_module_arms_the_spread_and_tab_returns_to_the_bar`,
  `the_spread_approaches_exponentially_and_blends_the_token_gap` ;
  suite `gnos-ux-gpui --lib --features component-lab` : **1110 passés,
  1 ignoré**.

**Limites :** pas de changement de module au clavier avec Maj
(réordonnancement) ; la fiche « Modules » ouverte au clavier garde la
navigation pointeur pour ses rangées.
