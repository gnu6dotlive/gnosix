# ADR-028 — FrameClock Wayland par sortie (2026-12-30)

## Ce qui est livré

- **`crates/gnos-ux-surface/src/frame_clock.rs`** : socle pur `FrameClock` /
  `CadencePolicy` / `TimerClock` / `CadenceConfig`.
  - politique `Auto | CapHz(u16)` par sortie, lue dans
    `$XDG_CONFIG_HOME/gnosix/cadence.conf` (`DP-1 = auto`,
    `DP-2 = 60`, `default = 165` ; format `clé = valeur`) ;
  - Auto suit le mode du moniteur (`wl_output.mode`, mHz) — 75 Hz ou 165 Hz ;
    un plafond abaisse la cadence et ne la dépasse jamais au-delà du moniteur ;
  - dirty-only : les notifications entre deux frames fusionnent
    (`coalesced_requests`), les callbacks plus rapides que le plafond sont
    différés (`deferred_frames`) ;
  - temps d’animation = timestamp de la frame présentée ; aucune dépendance au
    nombre de ticks ;
  - au repos, `FrameClock` est parqué : **aucune échéance, aucun tick**
    (`stop()` remet `next_deadline` à `None`) ;
  - `TimerClock` / `on_timer` derrière la même interface quand le compositeur
    ne livre plus de feedback (`stale(now, 3)`).
- **gpui-pre (seam vendoré)** : `PlatformDisplay::refresh_rate_mhz()` et
  `PlatformDisplay::name()` ; le backend Wayland capture `wl_output::Mode {
  refresh }` et le nom du connecteur et les expose aux surfaces.
- **`gnos-ux-gpui`** :
  - suppression de `MOTION_STEP = 4 ms` (250 Hz) et de la boucle timer
    associée ; suppression des boucles 16 ms Dictée / `--scene-cycle` ;
  - `render()` lit la sortie (`window.display`) et configure le `FrameClock`
    de la scène (`sync_frame_clock`), puis chaîne la prochaine frame via
    `window.on_next_frame` (`schedule_motion_frame`) : la boucle de rendu
    Wayland/GPUI rythme les animations, rien n’est planifié au repos ;
  - watchdog par épisode de mouvement : si les callbacks de présentation
    cessent pendant trois intervalles cibles, `TimerClock` prend le relais à
    la même cadence et sort dès que l’animation se pose ;
  - Dictée et cycle de scène passent par le même driver (plus de boucle 16 ms) ;
  - reçus : `GNOS_UX_FRAMECLOCK output= native_hz= target_hz= policy= mode=`
    et `GNOS_UX_FRAME_STATS … target_hz= native_hz= policy= presented_frames=
    coalesced= timer_frames= deferred= idle=true`.

## Tests

- `gnos-ux-surface --lib frame_clock` : **10 passés** — Auto 75/165 Hz, plafond
  borné par le moniteur, parsing/config par sortie, repos sans échéance,
  coalescence dirty, callbacks trop tôt + TimerClock, arrêt/parcage, détection
  de feedback manquant, reconfiguration à chaud, ancrage sur timestamp de
  présentation explicite.
- `gnos-ux-gpui --lib` (features `component-lab,r12-production-client,
  r13-production-client,indicator-production-client`) : **1163 passés,
  1 ignoré**.
- Gates : `cargo fmt --all --check`, i18n `691/691`, clippy `-D warnings`,
  `cargo xtask ci` **44/44**.

## Preuve imbriquée et Q9

- Nested Hyprland (`GNOS_INTERACT_STOP=deck-flight`, 2026-12-30) :
  `GNOS_UX_FRAMECLOCK output=WAYLAND-1 native_hz=60 target_hz=60 policy=auto
  mode=presentation source=wayland` ; vol
  `GNOS_UX_FLIGHT state=start key=gparted.desktop contract=held.card->deck.*`
  puis `state=settled … p=1.000` : l’animation avance par frames présentées.
  Log : `nested-cadence.log`.
- Q9 non-régression : `matiere` **pass** (`mae=0.009955`,
  `changed=0.03115`, `luma=0.009686`), `bureau-nu` **pass**
  (`0.009303 / 0.026962 / 0.009041`), rapports dans ce dossier.

## Limites

- `wp_presentation_feedback` explicite : le backend Wayland de gpui-pre lie
  `wp_presentation` (v1..2), demande un feedback avant chaque commit de
  `draw()`, reçoit `wp_presentation_feedback.presented` (secondes 64 bits
  éclatées hi/lo + nanosecondes, `refresh`, `seq`) et le convertit en
  `gpui::PresentationFeedback` (âge de présentation conservé par rapport à
  `CLOCK_MONOTONIC`). `PlatformWindow::take_presentation_feedback` /
  `Window::take_presentation_feedback` l’exposent à la scène ; le callback
  `on_next_frame` le consomme et `FrameClock::on_frame` est ancré sur le
  timestamp de présentation (repli sur l’heure d’arrivée si absent ou trop
  ancien). Reçu `GNOS_UX_PRESENTATION_FEEDBACK source=wp_presentation|frame_callback_fallback`.
  Preuve imbriquée : `source=wp_presentation seq=0 age_us=20079` (le
  compositeur imbriqué laisse `refresh=0`, donc `refresh_mhz=unknown`).
- Les réglages de cadence restent un paramètre de configuration
  (`cadence.conf`) ; aucun contrôle SUR-012 n’a été ajouté (ADR-028 §1).
- Les réglages de cadence sont un paramètre de configuration
  (`cadence.conf`) ; aucun contrôle SUR-012 n’a été ajouté (ADR-028 §1).
