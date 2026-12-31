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

## Extension 2026-12-30 — cibles, défausse, vol et isolation imbriquée

- **Cibles de dépôt** (`DropTargetGeometry` / `WindowCardDropTarget`) :
  priorité défausse > espace de la Bar > Deck/cache > AppStack ouvert >
  bureau. Géométrie pure testée
  (`drop_targets_follow_discard_workspace_deck_appstack_desktop_priority`) ;
  la scène construit la géométrie depuis le Deck, la poignée de cache, les
  cellules d’espaces de la Bar (`bar_popout.workspace_rect_at`) et
  l’enveloppe AppStack (`stack.frame()`).
- **Espace Bar** : dépôt = déplacement de la fenêtre rangée vers l’espace ciblé
  par l’autorité d’activation (`ProductController::move_application`), reçu
  `GNOS_UX_WINDOW_CARD state=drop target=workspace ws=<index> …`.
- **AppStack** : dépôt = retour de la fenêtre sur le bureau actif (elle
  réintègre la liste des applications), reçu `target=appstack`.
- **Défausse** : face peinte au bout du Deck opposé à la poignée
  (`product_stash::discard_rect`), anneau de maintien 700 ms
  (`DISCARD_DWELL_MS`, surcharge `GNOSIX_WINDOW_CARD_DISCARD_MS`) ;
  relâchée armée = fermeture de l’instance rangée par Lua
  (`hl.dsp.window.close`), relâchée avant = retour au bureau. Reçus
  `state=discard rect=[…] dwell_ms=…` et
  `state=drop target=discard armed=true|false`. Tests :
  `holding_over_the_discard_fills_then_arms_and_leaving_resets`,
  `the_discard_stands_at_the_end_opposite_the_cache_handle`.
- **Vol `desktop.window -> held.card`** : le helper transmet le rectangle de la
  fenêtre (`rect=[x,y,w,h]`) avec `press` ; à la prise, la scène joue le
  contrat déclaré `desktop.window->held.card` (durée/trajet/bascule lus dans
  Mouvements, mouvement réduit = saut direct) et loge
  `state=flight contract=desktop.window->held.card …` puis
  `state=flight_settled`. La carte peinte suit la pose interpolée (largeur
  pliée par `cos(turn)`).
- **Isolation imbriquée** : la socket du geste et le PID du veilleur
  presse-papiers sont privés quand `GNOSIX_WINDOW_CARD_SOCKET` est posé ;
  `nested-interact.sh` exporte cette variable vers le run imbriqué, passe son
  helper absolu avec `--socket` et le helper accepte `--socket <chemin>`.
- **Rejeu imbriqué avec bind hôte actif** : `GNOS_INTERACT_STOP=
  window-card-scripted` et `window-card-scripted-discard` parlent au socket
  privé du run (événements helper JSON directs) pour rejouer le geste sans
  dépendre du `mouse:272` consommé par le bind hôte. Preuves :
  - `nested-window-card-scripted.log` : `armed` → `grab outcome=Ok("stashed")`
    → `flight contract=desktop.window->held.card dur_ms=260 path=Straight
    turn=Fold from=[60,10,533,1040]` → `flight_settled` →
    `drop target=deck outcome=cached`, sans `state=cancel` après `mod_up`.
  - `nested-window-card-scripted-discard.log` : même chaîne puis maintien sur
    `state=discard rect=[28,973,32,67] dwell_ms=700` et
    `drop target=discard armed=true outcome=Ok("closed:…")`, cache revenue à
    `count=0`.
  Limite : ce rejeu scene-level ne traverse pas les événements evdev du helper
  (déjà couverts par la sonde helper et `hyprctl binds -j`).

## Rejeu via le helper evdev réel sur composieur imbriqué isolé (2026-12-30)

- Le helper accepte `--evdev <répertoire>` (ou `GNOSIX_WINDOW_CARD_EVDEV_DIR`)
  pour remplacer `/dev/input` dans les qualifications isolées.
- `GNOS_INTERACT_STOP=window-card-evdev[-discard]` :
  - démarre `weston-terminal` dans le Hyprland imbriqué ;
  - déplace le curseur du composieur imbriqué sur la fenêtre par
    `hl.dsp.cursor.move` ;
  - lance le **vrai binaire helper** via le chemin `hl.exec_cmd` du composieur
    imbriqué, avec une FIFO `event0` comme source evdev synthétique ;
  - le helper résout la fenêtre par `hyprctl`, envoie `press`, lit les
    événements evdev (`mod_up` 29/125 puis `left_up`), suit le curseur déplacé
    par le composieur et transmet `move`/`left_up` sur la socket privée du run.
- Preuves (`nested-window-card-evdev.log`, `nested-window-card-evdev-discard.log`) :
  `WINDOW_CARD_EVDEV_OK target=deck` et `target=discard` ; reçus complets
  `armed` → `grab Ok("stashed")` → `flight desktop.window->held.card` →
  `flight_settled` → `drop target=deck outcome=cached` ou
  `drop target=discard armed=true outcome=Ok("closed:…")`, cache revenue à 0 ;
  journal helper : `press x=494 y=530 class=…`, `mod_up code=29`,
  `mod_up code=125`, `left_up`.
- Le bind hôte `SUPER+CTRL mouse:272` reste actif (`hyprctl binds -j` :
  `modmask=68 key=mouse:272 mouse=true`) ; le composieur imbriqué est isolé
  par `GNOSIX_WINDOW_CARD_SOCKET` et la FIFO evdev. Limite : les événements
  evdev sont synthétiques (pas de périphérique physique), mais le helper et
  son parseur evdev sont les vrais.
