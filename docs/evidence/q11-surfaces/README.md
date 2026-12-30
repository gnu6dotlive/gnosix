# Surfaces Q11 + finitions shell (2026-12-30)

## Surfaces Q11 (modèles purs + couches natives cliquables/clavier)
- **Vue d’ensemble / sélecteur de fenêtres** (`overview_surface.rs`, `scene_runtime/q11.rs`) :
  espaces et fenêtres, sélection active, cycle/historique, activation espace/fenêtre
  par le `ProductController` (autorité R13 existante) ; Super+A / Super+W,
  flèches, Entrée, Échap, clic sur lignes.
- **Presse-papiers** (`clipboard_history.rs`) : historique 3 max/app, activation,
  tout effacer ; autorité réelle `wl-copy`/`wl-paste` (`system_clipboard_set/get/clear`),
  panneau cliquable (Super+V) et reçu `GNOS_UX_Q11 surface=clipboard`.
- **Invite polkit** (`polkit_prompt.rs`) : 3 essais, refroidissement 15 s,
  annuler/Échap ; authentification réelle par `libpam` (service `gnosix-lock`,
  utilisateur courant) via ABI C directe, mode labo `ardoise` conservé pour
  le déclencheur labo ; reçus `GNOS_UX_Q11 surface=polkit`.
- **Capture/partage** (`capture_share.rs`) : source zone/fenêtre/sortie, partage,
  option vidéo, consentement portail, indicateur + horloge d’enregistrement ;
  capture réelle par le portail xdg (`ashpd::desktop::screenshot`, cible
  Area/Window/Screen) sur un thread hors UI, reçu `authority=xdg-portal` ;
  le flux vidéo partagé (ScreenCast/PipeWire) reste modélisé (pas de pipe
  vidéo), le consentement et l’indicateur sont réels.
- Toutes les surfaces ont un **input region plein viewport** quand une modale
  Q11 est ouverte et des lignes/actions cliquables (`Q11Click`), en plus du
  clavier.
- Tests : overview 3, polkit 2, capture 3, clipboard 2 (10 nouveaux).

## Négociation d’espace / upgrade visuel (lot précédent validé ici)
- `shell_space::negotiate` (6 tests) : menu contextuel Bar glissé le long du
  rail hors Deck/cache/AppStack/etc., fiches Deck ajustées à la place
  disponible (`fit_sheet_height`).
- Réglages : pont nav ↔ carte de page (`nav_join_for`, `.nv.joins`) ;
  `reglages-deck` **0.016047/0.071868/0.015434 pass**.
- Deck : dispersion progressive des jetons selon la distance du pointeur
  (`pointer_spread_amount`, smoothstep 96 px).

## Q9 non-régression (même binaire release)

| état | mae | changed | luma | verdict |
|---|---|---|---|---|
| `bureau-nu` | 0.016389 | 0.044558 | 0.016306 | pass |
| `applications` | 0.014889 | 0.044752 | 0.013938 | pass |
| `bar-menu` | 0.015941 | 0.045262 | 0.015857 | pass |
| `deck-menu` | 0.015144 | 0.040114 | 0.015026 | pass |
| `reglages-deck` | 0.016047 | 0.071868 | 0.015434 | pass |

Gates : `gnos-ux-gpui --lib` **1190 passés, 1 ignoré**, fmt, i18n
**720/720**, clippy `-D warnings` lib + helper, `cargo xtask ci` **44/44**.

## Limites restantes
- Polkit : l’agent D-Bus `org.freedesktop.PolicyKit1.Agent` (réception des
  demandes d’applications tierces) n’est pas encore enregistré ; la
  vérification PAM réelle et le prompt natif sont branchés.
- Presse-papiers : lecture/écriture réelles `wl-clipboard`, mais pas encore de
  veilleur automatique des copies des autres applications (historique seedé +
  synchro à l’ouverture).
- Partage : capture écran réelle via portail ; ScreenCast/PipeWire vidéo non
  branché (modèle/indicateur seulement).
- Interaction zone de capture : le portail xdg interactif fait la sélection
  réelle (Area) ; le rectangle dessiné dans la surface native reste modélisé.

## Autorités et pointeur (complément 2026-12-30)

- **Pointeur Q11** : toutes les lignes/actions des modales Q11 sont cliquables
  (`Q11Click` : lignes vue d’ensemble/switcher, Annuler/S’authentifier polkit,
  source/partage/vidéo/capturer/partager/refuser/autoriser/arrêter capture,
  entrées/Tout effacer presse-papiers) en plus du clavier.
- **Polkit** : `verify_system_password` appelle `libpam` directement (ABI C,
  service `gnosix-lock`, utilisateur courant, sans bindgen) ; le mode labo
  `ardoise` reste limité à `org.gnosix.lab.install`.
- **Presse-papiers** : écriture/lecture réelles `wl-copy`/`wl-paste`
  (`system_clipboard_set/get/clear`) ; à l’ouverture du panneau, le contenu
  courant du presse-papiers système est synchronisé dans l’historique.
- **Capture** : capture réelle par portail xdg (`ashpd::desktop::screenshot`)
  hors thread UI pour zone (Area interactive), fenêtre, sortie.
- **Validation** : `gnos-ux-gpui --lib` **1190 passés, 1 ignoré**, clippy
  `-D warnings`, fmt, i18n **720/720**.
- Limites encore ouvertes : agent D-Bus `PolicyKit1.Agent`, veilleur continu
  presse-papiers, ScreenCast/PipeWire vidéo, rectangle de zone natif dessiné.

## Généralisation de la négociation d’espace — menu tray

`TrayMenuExtrusion::negotiate_space` applique la même loi `shell_space::negotiate`
au menu de la zone de notification : il glisse le long du rail vers le premier
emplacement libre (sinon moindre recouvrement) par rapport aux composants du
shell (Deck, cache, AppStack, Réglages, etc.), avec reçu
`GNOS_UX_SHELL_SPACE surface=tray_menu`. Test
`a_tray_menu_slides_along_the_rail_to_clear_a_shell_component`.

## Veilleur presse-papiers continu + rectangle de zone natif

- **Veilleur presse-papiers** : au démarrage, la scène lance une fois
  `wl-paste --no-newline --type text --watch <gnosix-window-card-helper> clipboard`
  (PID suivi dans `$XDG_RUNTIME_DIR/gnosix/clipboard-watch.pid`, ancien PID
  tué au redémarrage). Le helper lit stdin et envoie
  `{"event":"clipboard","text":…}` sur le socket shell ; la scène enregistre
  chaque changement dans l’historique (app `system`) sans polling.
  `parse_clipboard_wire` testé (événements clipboard uniquement).
- **Rectangle de zone natif** : en capture de zone, la surface Q11 passe en
  sélection plein écran ; pointer down/move/up dessinent le rectangle
  (`q11_zone_start/end`), `finish_zone` applique le seuil 8×8 px puis capture
  réellement la zone avec `grim -g "x,y WxH"` vers `$XDG_PICTURES_DIR/capture.png`
  (repli `~/Pictures`) ; reçus `state=zone_taken` / `zone_saved` / `zone_failed`.

## Agent polkit D-Bus (system bus)

`polkit_agent::ensure_agent_server` enregistre l’objet
`/org/gnosix/PolicyKit1/AuthenticationAgent`
(`org.freedesktop.PolicyKit1.AuthenticationAgent`) auprès de l’Authority
(`RegisterAuthenticationAgent`, sujet `unix-process` pid + start-time).
`BeginAuthentication` reste en attente pendant la saisie dans la modale Q11
native ; le mot de passe est vérifié par PAM local (`libpam`), puis
`AuthenticationAgentResponse2(uid, cookie, identity)` est appelé et la méthode
revient. Une fermeture (bouton, Échap) ou `CancelAuthentication` renvoie
l’erreur `org.freedesktop.PolicyKit1.Error.Cancelled`. Reçus
`GNOS_UX_POLKIT_AGENT state=registered|register_failed|unavailable` et
`GNOS_UX_Q11 surface=polkit authority=dbus`.

## ScreenCast portail + PipeWire (`screencast.rs`)

`crate::screencast::start` ouvre une vraie session
`org.freedesktop.portal.ScreenCast` (source Monitor pour sortie/zone, Window
pour fenêtre, curseur Embedded, persistance DoNot), attend le consentement du
portail (`Start`), récupère le nœud PipeWire (`pipe_wire_node_id`) et le fd
`OpenPipeWireRemote`, puis lance `gst-launch-1.0 -q` avec
`pipewiresrc fd=… path=<node>` :
- partage vidéo : `videoconvert ! videorate ! vp8enc ! webmmux ! filesink`
  vers `$XDG_VIDEOS_DIR/gnosix-capture-<epoch>.webm` (repli `~/Videos`) ;
- partage simple : consommation des images vers `fakesink` pour garder le flux
  vivant tant que l’indicateur est affiché.
Arrêter le partage (bouton, `x`/`stop`, Échap, fermeture) tue le consommateur
GStreamer et ferme la session portail. Reçus `GNOS_UX_Q11 surface=screencast
state=stream|pipewire_live|ended|stopped|failed`. Tests :
`video_pipeline_records_to_webm_and_plain_pipeline_consumes_to_fakesink`,
`portal_sources_map_output_and_window`.

## ScreenCast — runtime tokio du portail (2026-12-30)

`Screencast::new` + `CreateSession` exigent un runtime tokio actif sur le
thread : `pollster::block_on` seul bloquait `CreateSession` (signaux
Request/Response non pompés). `screencast.rs` et la capture `q11` construisent
désormais un `tokio::runtime::Builder::new_current_thread().enable_all()` et
bloquent dessus ; la session portail est fermée avant de lâcher le runtime.

Sonde réelle : `CreateSession` répond, `SelectSources` atteint le portail
Hyprland qui ouvre le sélecteur « Select what to share »
(`hyprland-share-picker`) ; la sélection demande une interaction utilisateur,
donc le flux PipeWire complet n’est pas automatisable sans consentement.
Le sélecteur ouvert par la sonde a été refermé.

## ScreenCast/PipeWire — validation complète enregistrée (2026-12-30)

Sonde réelle (test temporaire hors dépôt, `XDG_VIDEOS_DIR=/tmp/opencode/screencast-e2e`) :
- `GNOS_UX_Q11 surface=screencast state=portal_request source=Output video=true` ;
- `state=stream source=Output node=88 size=Some((1920, 1080)) video=true` ;
- `state=pipewire_live node=88 pid=… video=true output=…/gnosix-capture-1798674622.webm` ;
- `state=stopped pid=…` puis `state=ended … status=ExitStatus(unix_wait_status(15))`.

Correctif trouvé par cette sonde : `gst-launch-1.0` refuse une pipeline passée
comme un seul argument (`erroneous pipeline: syntax error`) ; `gst_pipeline_args`
construit désormais les tokens séparés (y compris `location=…` avec espaces) et
`gst-launch-1.0 -q` les reçoit un par un. La stderr de GStreamer est capturée
et journalisée dans le reçu `state=ended` en cas d’échec.

Fichier produit : **841 340 octets**, `ffprobe` :
`codec_name=vp8`, `width=1920`, `height=1080`, `avg_frame_rate=248/3`,
`format_name=matroska,webm`. Log : `screencast-e2e.log`.
