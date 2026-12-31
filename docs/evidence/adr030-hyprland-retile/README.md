# ADR-030 — retuile Hyprland délégué (2026-12-30)

- `hypr_retile.rs` : snippet géré `gnosix-retile.lua` (`windowsMove`, courbe
  `gnosixRetile`, `speed = motion_retile_ms / 100` décisecondes, `slide`) ;
  écriture atomique logique (comparaison de contenu), rechargement
  `hyprctl reload config-only` uniquement si le snippet change, vérification
  post-rechargement via `hyprctl animations` (`verified=true|false`).
- Branchement : `start_launch_flight` (vol de dépôt) et `note_launch`
  (lancements Deck/AppStack/Focus/Macros).
- Preuves :
  - hôte : `hyprctl animations` → `name: windowsMove`, `bezier: gnosixRetile`,
    `enabled: 1`, `speed: 1.40`, `style: slide`, `hyprctl configerrors` vide ;
  - imbriqué (`nested-launch-retile.log`) :
    `GNOS_UX_HYPRLAND_RETILE source=hyprland leaf=windowsMove retile_ms=140
    speed_ds=1.40 outcome=reloaded verified=true` ;
    snippet écrit dans `$XDG_CONFIG_HOME/hypr/gnosix-retile.lua` du run.
- Tests : `hypr_retile` (2) — conversion ms→ds/clamp et contenu du snippet ;
  `gnos-ux-gpui --lib` 1202 passés, 1 ignoré ; fmt, i18n 719/719, clippy
  `-D warnings`, `cargo xtask ci` 44/44.
- Limite : le lancement d’application du harnais imbriqué échoue sur
  `org.freedesktop.systemd1` (bac à sable), mais le vol de carte et la
  délégation/rechargement Hyprland sont bien exécutés et vérifiés ; le vol
  `held.card->desktop.window` se termine `p=1.000`.
