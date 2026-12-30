# ADR-027 — geste fenêtre ouverte → appcard (2026-12-30)

## Ce qui est livré

- **Bind souris Hyprland `SUPER+CTRL + mouse:272`** :
  - ajouté au bloc signé de `gnosix.conf` comme ligne d’infrastructure
    (`shortcuts::WINDOW_CARD_BIND` = `bind = SUPER CTRL, mouse:272, exec,
    gnosix-window-card-helper hold`), sans entrée dans la table SUR-012
    (toujours 79 binds / 81 actions, aucun contrôle ajouté sur Contrôles) ;
  - `classify` ignore cette ligne d’infrastructure (aucun drift « external ») ;
  - le harnais imbriqué enregistre le bind Lua équivalent.
- **Helper `gnosix-window-card-helper`** (`src/bin/gnosix-window-card-helper.rs`) :
  - résout le curseur et la fenêtre ouverte sous le pointeur via le socket
    de commande Hyprland (`cursorpos`, `j/clients`) ;
  - ouvre les périphériques `/dev/input/event*` (groupe `input`) et lit les
    événements evdev : relâchement bouton gauche, clic droit, Échap,
    relâchement CTRL/META ;
  - suit le curseur (~60 Hz via Hyprland) et envoie des lignes JSON au shell
    sur `$XDG_RUNTIME_DIR/gnosix/window-card.sock` ; journal
    `$XDG_RUNTIME_DIR/gnosix/window-card-helper.log`.
- **Shell (`window_card_host.rs`, `scene_runtime/window_card.rs`)** :
  - `GlobalWindowCard` unique par processus (partagé multi-sorties/scènes)
    qui pilote la machine pure `WindowCardGesture` : armement seulement sur
    press transmis par le bind SUPER+CTRL, anneau sur `hold_ms` (650 ms
    par défaut, `GNOSIX_WINDOW_CARD_HOLD_MS` pour la qualification),
    `Grabbed` à la fin de l’anneau, **relâchement SUPER/CTRL toléré après la
    prise** (le helper envoie `mod_up`, la carte reste tenue), dépôt au
    relâchement, clic droit → cache, Échap → annulation/restauration ;
  - serveur Unix (`ensure_window_card_server`) + tâche GPUI ; notifications
    aux autres scènes via `notify_stash_scenes` ;
  - **anneau d’armement** peint au curseur (canvas, piste + arc de
    progression #87a0f4) et **carte tenue** peinte au curseur (forme/face
    des préférences Deck, initiale de l’application) sur la sortie qui porte
    le pointeur (coordonnées globales → locales via `output_origin`) ;
  - au grab : `product_stash::stash_window(class, title)` → la fenêtre part
    dans `special:stash` (cache globale ADR-029) et devient la carte tenue ;
  - dépôt : sur le Deck/la poignée (cible publiée par la couche de rendu)
    la carte reste dans la cache ; ailleurs la fenêtre est restaurée
    (`restore_window`) ; clic droit la garde en cache ; Échap restaure ;
  - reçus : `GNOS_UX_WINDOW_CARD state=armed|grab|drop|stash|cancel …`.
- **Tests** : `window_card_gesture` (5), `window_card_host` (4 : état
  partagé armement/grab/mod relâchés/dépôt, annulation modificateur, clic
  droit/Échap, parsing des lignes helper), `shortcuts::
  the_window_card_bind_lives_in_the_signed_block_and_never_drifts`.

## Preuve imbriquée (`GNOS_INTERACT_STOP=window-card`)

Log : `nested-window-card.log`.

1. Terminal Weston ouvert sur l’espace 1 ; pointeur centré dessus.
2. `ydotool` presse SUPER, CTRL puis le bouton gauche ; maintien > 650 ms :
   `GNOS_UX_WINDOW_CARD state=armed … x=375 y=562 hold_ms=650` puis
   `state=grab … outcome=Ok("stashed")`,
   `GNOS_UX_STASH state=observed count=1`.
3. **SUPER et CTRL relâchés bouton gauche toujours enfoncé** : le helper
   journalise `mod_up code=29` puis `mod_up code=125`, aucun `state=cancel`.
4. Pointeur déplacé sur la poignée/Deck, bouton relâché :
   `GNOS_UX_WINDOW_CARD state=drop target=deck … outcome=cached` ;
   le terminal reste dans la cache (`special:stash`, poignée count=1) ;
   `WINDOW_CARD_OK`.

## Q9 non-régression

- `bureau-nu` **pass** (`mae=0.014601`, `changed=0.040031`,
  `luma=0.014502`) ; `applications` **pass** (`0.014968 / 0.044955 /
  0.014016`). Rapports dans ce dossier.

## Limites

- Dépôt : seules deux cibles sont distinguées (Deck/cache vs bureau) ; les
  cibles AppStack/Bar workspace/défausse du prototype ne sont pas encore
  routées par ce geste.
- Le retour « desktop » restaure la fenêtre sur l’espace actif (Hyprland ne
  garde pas la tuile d’origine) ; pas de vol `desktop.window → held.card`
  joué (la carte apparaît directement sous le curseur).
- Configuration hôte : le bind d’infrastructure est écrit dans le bloc signé
  `gnosix.conf` (mécanisme ADR-025) et le harnais imbriqué l’enregistre en
  Lua ; la config Lua hôte n’a pas été éditée silencieusement.
