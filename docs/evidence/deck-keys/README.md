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
courant porte l’anneau primaire. La flèche droite déplace l’anneau sur le
module suivant (`module=gnosix.settings`), **Tab** revient à la Bar
(`state=focus region=bar module=Workspaces`) et les jetons se resserrent
(`DECK_KEYS_BACK_PITCH=18.6`) ; **Échap** rend le clavier
(`state=stop reason=escape`). Sortie : `DECK_KEYS_OK`.

**Implémentation (ADR-018 / V-006) :**

- `bar_keys.rs` porte `DeckKeyTarget { Module(DeckModuleId), Menu }` et le
  champ `BarKeys::deck` : depuis la Bar, **Tab** (ou Maj+Tab) entre dans la
  région Deck (premier module peint, ou jeton unique « Modules » quand la
  forme est un menu) ; les flèches parcourent la rangée (bornée aux extrémités),
  Entrée/Espace active le module (ou ouvre la fiche Modules), Tab revient à la
  Bar, Échap rend le clavier ; toute sortie du mode clavier (pointeur, inactivité,
  signal, module utilisé) efface le focus Deck.
- `SceneHost::deck_keys_active()` arme `deck_look.module_spread` dans
  `scene_runtime.rs`, à parité avec surface ouverte et proximité du pointeur ;
  `deck_key_focus_module()`/`deck_key_focus_menu()` peignent l’anneau primaire
  du jeton focalisé dans `deck_dock.rs`.
- Télémétrie : `GNOS_UX_BAR_KEYS state=focus region=deck|bar module=…`,
  `state=use region=deck module=…` ; géométrie dans `GNOS_UX_DECK`
  (`modules=[…]`), écart mesuré par le harnais (`DECK_KEYS_*_PITCH`).
- Tests : `deck_focus_steps_along_the_row_and_holds_at_its_ends`,
  `the_keyboard_on_a_deck_module_arms_the_spread_and_tab_returns_to_the_bar` ;
  suite `gnos-ux-gpui --lib --features component-lab` : **1109 passés,
  1 ignoré**.

**Limites :** la dispersion reste un booléen sans ressort d’approche (la
maquette lisse `modSpread` vers 1) ; pas de changement de module au clavier
avec Maj (réordonnancement) ; la fiche « Modules » ouverte au clavier garde
la navigation pointeur pour ses rangées.
