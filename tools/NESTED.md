# Harnais Hyprland imbriqué

Deux scripts versionnés pour tester `gnos-ux-scene` dans un Hyprland isolé
(socket séparé, `start-hyprland`, session D-Bus privée, `XDG_CONFIG_HOME`,
`XDG_STATE_HOME`, `XDG_CACHE_HOME` et `XDG_DATA_HOME` propres), sans toucher à
la session de l'opérateur ni à sa configuration.

Prérequis : `start-hyprland`, `Hyprland`, `dbus-run-session`, `hyprctl`,
`grim` ; `ydotool`/`ydotoold` pour les interactions ; `python3`.

```bash
# Smoke : démarre, attend READY/HEALTHY, vérifie les calques et capture
tools/nested-smoke.sh target/release/gnos-ux-scene

# Smoke avec cartes Deck épinglées (facultatif)
GNOS_NESTED_PINS="ai.storyteller.artcraft-launcher.desktop,com.mitchellh.ghostty.desktop" \
  tools/nested-smoke.sh target/release/gnos-ux-scene

# Interactions réelles : menu contextuel, verrou, Utilities, mode édition,
# '+', ajout d'un module, Réglages ; capture et télémétrie
tools/nested-interact.sh target/release/gnos-ux-scene
```

Sorties dans `.ci-cache/nested/{smoke,interact}-<date>-<pid>/` : `scene.out`
(télémétrie `GNOS_UX_*`), `logs/` et `scene.png` / captures `01-...png`.
Le curseur hôte est restauré en sortie. Les scripts s'exécutent sous
`dbus-run-session` automatiquement.
