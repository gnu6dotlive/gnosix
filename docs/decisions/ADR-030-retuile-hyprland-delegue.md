# ADR-030 — Retuile des fenêtres Hyprland délégué au compositeur, `held.window` non inventé

- **Status:** accepted (2026-12-30, décision opérateur : « Déléguer à Hyprland »).
- **Changes:** le retuile au lancement des fenêtres déjà présentes est
  délégué à l’animation `windowsMove` du compositeur Hyprland, avec une durée
  dérivée de `motion_retile_ms` ; le shell conserve son vol de carte
  (`held.card -> desktop.window`). `held.window` reste non branché tant
  qu’aucun chemin n’est émis par la maquette.

## Décision

1. **Pas de composition de fenêtres par le shell** : le shell ne peint ni ne
   déplace les fenêtres clientes. Le retuile est délégué à Hyprland.
2. **Snippet géré** : `hypr_retile.rs` écrit
   `$XDG_CONFIG_HOME/hypr/gnosix-retile.lua` (repli `~/.config`) définissant la
   courbe `gnosixRetile` et l’animation `windowsMove` :
   - `speed = motion_retile_ms / 100` (Hyprland exprime la durée en
     décisecondes, clamp 0..10) ; `0` ou mouvement réduit désactive
     l’animation (saut) ;
   - style `slide`, courbe bezier `(0.2, 0) (0, 1)`.
3. **Rechargement** : le shell n’appelle `hyprctl reload config-only` que
   lorsque le snippet a changé (comparaison contenu), puis vérifie l’effet
   réel via `hyprctl animations` (`windowsMove.speed`/`enabled`) et journalise
   `GNOS_UX_HYPRLAND_RETILE … outcome=reloaded|unchanged verified=true|false`.
4. **Point d’application** : avant chaque lancement (vol de dépôt et
   lancements depuis AppStack/Deck via `note_launch`), avec la préférence
   `motion_retile_ms` courante.
5. **`held.window`** : aucun chemin de la maquette ne l’émet ; aucun alias
   artificiel n’est créé. Les contrats réellement émis restent
   `desktop.window -> held.card`, `held.card -> desktop.window`,
   `held.card -> deck.*`, `held.card -> bar.ws`, etc.

## Conséquences

- La configuration Hyprland hôte doit sourcer le snippet
  (`pcall(dofile, paths.home .. "/.config/hypr/gnosix-retile.lua")`), avec
  sauvegarde/rollback (`hyprland.lua.bak-20261230-gnosix-retile`,
  `binds/rollback-gnosix-retile.sh`).
- Aucun contrôle SUR-012 ajouté : le réglage existant
  « Retuilage au lancement » de Réglages › Mouvements pilote la durée.
- Vérification imbriquée : `GNOS_UX_HYPRLAND_RETILE … retile_ms=140
  speed_ds=1.40 outcome=reloaded verified=true` observe `windowsMove` à
  1.40 ds dans le Hyprland imbriqué.
