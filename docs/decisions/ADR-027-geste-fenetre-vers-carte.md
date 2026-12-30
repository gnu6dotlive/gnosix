# ADR-027 — Geste fenêtre ouverte → appcard : SUPER+CTRL+holdclick

- **Status:** accepted (2026-12-30, décision opérateur : mécanisme « bind
  souris Hyprland + helper »).
- **Changes:** geste natif fenêtre Hyprland → carte du Deck/main ; aucun
  contrôle SUR-012 tant que le geste n'a pas de réglage.
- **Contexte :** la maquette Agnosix transforme une fenêtre ouverte en carte
  par clic maintenu (anneau de grab). Le shell natif ne reçoit pas les clics
  dans les fenêtres Hyprland (STATUS : « a press in an application window is
  not the shell's to see »).

## Décision

1. **Armement conditionné aux modificateurs** : le geste commence sur un
   **holdclick avec SUPER+CTRL enfoncés ensemble** (bind souris Hyprland sur
   `mouse:272` / bouton gauche + helper transmettant au shell la fenêtre sous
   le pointeur). Sans SUPER+CTRL, aucun armement, aucun anneau.
2. **Anneau d'armement** : tant que le clic reste enfoncé avec SUPER+CTRL,
   l'anneau se remplit (durée de maintien des préférences) ; relâcher un
   modificateur ou le bouton avant la fin annule le geste sans toucher à la
   fenêtre.
3. **Fenêtre → carte** : à la fin de l'anneau, la fenêtre est retirée de sa
   tuile (store `special:stash`/cache selon le chemin existant) et devient une
   **carte tenue par le curseur** (contrat `desktop.window -> held.card`).
4. **Indépendance des modificateurs après la prise** : une fois la carte
   tenue, l'utilisateur peut **relâcher SUPER et CTRL** ; tant que le clic
   reste enfoncé, la carte reste **grabée par le curseur** et suit le
   pointeur. Relâcher le clic la dépose (cible existante : Deck, bureau,
   espace de la Bar, cache, défausse) ; clic droit la range dans la cache.
5. **Helper** : le bind Hyprland appelle un helper qui résout la fenêtre sous
   le pointeur et l'état du bouton ; le shell garde la machine d'état de
   l'armement et du grab (aucune dépendance au maintien des modificateurs
   après la prise).

## Conséquences

- À implémenter : bind souris dans le bloc/config Hyprland (documenté dans
  l'autorité des raccourcis), helper de transmission, machine d'état
  d'armement/grab dans le shell, tests d'invariants (SUPER+CTRL requis pour
  armer, relâchement des modificateurs toléré après la prise, annulation avant
  la fin, dépôt/cache) et preuve imbriquée.
- Aucune page/contrôle SUR-012 ajouté.

## Livraison 2026-12-30

- **Bind** : `shortcuts::WINDOW_CARD_BIND` dans le bloc signé `gnosix.conf`
  (`bind = SUPER CTRL, mouse:272, exec, gnosix-window-card-helper hold`),
  hors table SUR-012 (79 binds / 81 actions inchangés, `classify` l’ignore).
- **Helper** `gnosix-window-card-helper` : résout fenêtre sous curseur
  (`j/clients`) et transmet press/move/left_up/right_click/escape + mod_up
  (evdev) sur `$XDG_RUNTIME_DIR/gnosix/window-card.sock`.
- **Shell** : `GlobalWindowCard` + `WindowCardGesture` partagés, anneau
  d’armement et carte tenue peints au curseur, grab = `stash_window` vers
  `special:stash`, dépôt Deck/cache ou bureau (`restore_window`), clic droit
  cache, Échap annule/restaure ; reçus `GNOS_UX_WINDOW_CARD`.
- Preuves : `docs/evidence/adr027-window-card/` (nested `WINDOW_CARD_OK` avec
  relâchement SUPER/CTRL après grab, Q9 bureau-nu/applications pass).
- Reste : cibles AppStack/Bar/défausse, vol de saisie, et bind actif dans la
  config Lua hôte (hors bloc gnosix.conf).
