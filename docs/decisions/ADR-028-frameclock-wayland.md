# ADR-028 — Cadence : un FrameClock/Presenter Wayland par sortie

- **Status:** accepted (2026-12-30, décision opérateur : « FrameClock Wayland
  + feedback présentation »).
- **Changes:** performance/fluidité — remplace les boucles 16 ms et le
  `MOTION_STEP = 4 ms` (250 Hz) par un FrameClock par sortie ; réglage de
  cadence Auto (mode du moniteur, ex. 75/165 Hz) ou plafond manuel par sortie.

## Ce qui est un patchwork vs du capital technique

- **Patchwork** : timers ad hoc par surface (4 ms, 16 ms, 120 ms), 250
  notifications/s même au repos, contournements du frame callback (42 ms
  observés sur 165 Hz), seuils/env par écran, animations dépendant du nombre
  de frames plutôt que du temps de présentation. Chaque nouvelle surface
  ajoute une boucle et le coût CPU croît sans lien avec le moniteur.
- **Capital** : une seule abstraction `FrameClock`/`Presenter` par sortie,
  partagée par toutes les surfaces (Deck, Bar, Settings, matière, vols,
  retuilage, Dictée) : elle lit le mode de la sortie (`wl_output.mode`) et les
  timestamps de présentation (`wp_presentation_feedback`), possède le temps
  d’animation, ne commit que sur dirty, ne fait aucun tick au repos, et
  expose une politique typée `Auto | CapHz(u16)` par sortie. Un `TimerClock`
  est le repli quand le compositeur ne livre pas de feedback, derrière la
  même interface.

## Décision

1. **FrameClock Wayland + feedback présentation** par sortie, avec
   `wp_presentation_feedback` (et `wl_surface.frame` en secours) ; la
   cadence Auto suit le taux du moniteur (75 Hz sur l’écran 1, 165 Hz sur
   l’écran 2) ; un plafond configurable par sortie (`Auto`, 30/60/75/120/165/
   240 Hz) est stocké comme paramètre de configuration (pas de nouveau
   contrôle SUR-012 sans ADR dédié).
2. **Temps d’animation = temps de présentation** : springs, vols, retuilage,
   matière et macros avancent au timestamp de présentation ; aucune animation
   ne dépend du nombre de ticks.
3. **Dirty-only + repos** : un commit Wayland par frame présentée seulement
   si une surface a changé ; au repos, zéro tick et zéro frame ; les
   notifications entre deux frames fusionnent.
4. **Repli** : `TimerClock` calé sur le refresh détecté derrière la même
   interface si le feedback manque ; jamais deux boucles concurrentes.
5. **Instrumentation** : conserver `GNOS_UX_FRAME_STATS`/`PERF_SAMPLE` et
   ajouter la cadence cible/réelle par sortie pour vérifier 75/165 Hz et le
   coût CPU au repos.

## Conséquences

- À implémenter : abstraction `FrameClock` dans `gnos-ux-surface`/`gpui-pre`,
  suppression de `MOTION_STEP` et des boucles 16 ms, politique de cadence
  par sortie, tests (Auto/plafond, 0 tick au repos, coalescence, fallback) et
  mesures imbriquées/Q9.
