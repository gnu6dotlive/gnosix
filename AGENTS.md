# Agent contract

This repository is developed with human and agent assistance. Current source, current runtime evidence, and the latest explicit operator ratification are the working truth.

## Required behavior

- Inspect the current worktree and concurrent work before substantial edits.
- Preserve unrelated changes; do not reset, restore, or stash them merely to make a check green.
- Patch forward from current truth instead of reviving superseded local trees.
- Keep source facts, runtime observations, operator decisions, and hypotheses distinct.
- Do not infer authority from names, dependencies, services, processes, file locations, or old documents.
- Keep product claims within the boundary documented in [docs/status/STATUS.md](docs/status/STATUS.md).
- Preserve byte-exact upstream/vendor/provenance artifacts when their bytes are evidence.
- Never attribute written work to an agent, a model or a harness. No agent or model product name in
  commits, docs, comments, copy, metadata, test names or log messages. Work and decisions belong to
  the operator (dated when decided) and to the repository. A marker inserted by a tool by default is
  removed, its content kept.

## Host boundary

Repository, build, test, and in-scope runtime work does not automatically authorize mutation of the operator workstation. Installing/removing/upgrading host packages, changing persistent desktop configuration, or widening runtime privileges requires explicit operator authorization.

Privilege escalation inside an authorized operation follows the repository policy for that operation; never invent a broader authority path because it is convenient.

## Qualification

Run repository checks locally before relying on any remote pipeline. `cargo xtask ci` is the repository-hermetic publication contract.

Since 2026-12-10 (operator decision), the canonical repository is the private forge `gnu6/gnosix` on `git.lab.local` (remote `origin`). Work happens on branches there; `main` is protected (no direct push) and a merge request reaches it only with the forge pipeline green (`.gitlab-ci.yml`: `cargo xtask ci` in the `forge/gnosix-ci` image, built from `.gitlab/ci.Dockerfile`). GitHub `gnu6dotlive/gnosix` is the publication mirror: the forge pushes `main` and the protected `v*` tags to it; work branches never go there. The local `github` remote is fetch-only. Public issues stay on GitHub. The GitHub workflow is a check of the mirror, not a gate and not a test bench.

`cargo xtask verify` includes host/live checks. Use it only when its environmental assumptions and required host interactions are satisfied and authorized.

A passing check proves only the bounded contract exercised by that check. It does not imply stable release readiness, product-default ratification, perceptual acceptance, or authority outside the tested scope.

## Current product boundary

The integrated tree contains qualified native product surfaces, current-session multi-output routing, durable logical identity/profile contracts, installed typed workspace activation, application lifetime separation, and qualified user-session lifecycle work.

Whole-product release acceptance remains open. End-user screen-reader usability is not claimed. Default personal-profile provisioning is source-qualified: it is proven by hermetic gates, not by a live-session observation, and the `gnos-ux-scene` handshake that consumes it remains separate work. Other individually named open capabilities remain separate work; consult the current status/register before changing those boundaries.

## Checkpoints

Commit coherent, reviewable progress when it establishes implementation, a regression fix, qualification evidence, an operator decision, or a durable research conclusion. Review staged paths first and do not absorb unrelated concurrent work.

When evidence contradicts a prior claim, retain the counterevidence and narrow or correct the claim. Never make the evidence disappear to preserve a narrative.

## Product surfaces

A surface is a budgeted resource, like memory and frame time. A new
surface is a decided change that names the user decision it replaces; a
capability projects into an existing surface (a command as data, a scene
as model) rather than opening a screen by default. A value
that is not the user's to choose is a default, a design token or a
resource guard in the code, not a setting. Settings are pages by subject
with few controls that matter first, and no catch-all page of
implementation values. `crates/gnos-ux-gpui/src/settings_pages.rs` holds
the inventory's ratchet (21 pages / 123 controls today; ADR-025 authorises
23 pages / 253 controls on the default facts measured by
`settings_controls_hold_their_ratchet` for the S-006 pages Mouvements then
Contrôles); a new control takes another's place, or an ADR raises the
ratchet and says why (gnosix.ds SUR-012; skwir ADR-072). Twenty-five ADRs
did: ADR-001 (`docs/decisions/ADR-001-page-avancee.md`, the Advanced
page, 20 pages — all 11 native controls have landed: the material spring,
Congé, Arrondi, Marge autour des cartes, Retrait des cartes du bord, frame
thickness and rounding, Coins du trou), ADR-002
(`docs/decisions/ADR-002-region.md`, the Region choice, 90 controls),
ADR-003 (`docs/decisions/ADR-003-reduced-motion.md`, the Reduced motion
choice of Appearance, 91 controls with the profile client), ADR-004
(`docs/decisions/ADR-004-appstack-deck.md`, the AppStack behaviour on the
Deck page, 94 controls with the shell's surfaces), ADR-005
(`docs/decisions/ADR-005-avance-plafond-coins.md`, the Advanced ceiling
re-baselined to 105; the three web-only extrusion-render controls stay
web-only), ADR-006 (`docs/decisions/ADR-006-fenetres-options-wm.md`,
Fenêtres and its eleven typed Hyprland window options, 21 pages and 116
controls with the shell's surfaces) and ADR-007
(`docs/decisions/ADR-007-fenetres-cadre-bord.md`, the Fenêtres focus frame
and edge switch, 121 controls with the shell's surfaces) and ADR-008
(`docs/decisions/ADR-008-fenetres-regles-application.md`, per-application
window rules in `wm.json` and named `hl.window_rule` projections; their rows
follow the installed catalogue and the operator's rules, like the
notification and AppStack per-app lists, so the ratchet stays at 121) and
ADR-009 (`docs/decisions/ADR-009-fenetres-couleurs-libres.md`, the frame
colours as tokens or typed `#rrggbb`; the three existing colour rows become a
text prompt, 121 unchanged) and ADR-010
(`docs/decisions/ADR-010-fenetres-etat-projection-regles.md`, the projected
rule names in `$XDG_STATE_HOME/gnosix/wm-projected.json` so removals across
restarts are neutralised; no surface or control change) and ADR-011
(`docs/decisions/ADR-011-deck-cache.md`, the Deck's cache in Hyprland's
`special:stash`, its card-sheet action, handle and restore; no Settings
inventory change) and ADR-012
(`docs/decisions/ADR-012-cache-tiroir.md`, the ordered cache drawer and
per-entry restore; no Settings inventory change) and ADR-013
(`docs/decisions/ADR-013-cache-reordonnancement.md`, dragging a drawer row
to reorder the cache; no Settings inventory change) and ADR-014
(`docs/decisions/ADR-014-cache-glisser.md`, dragging a running Deck card
onto the handle and a drawer row out to restore; no Settings inventory
change) and ADR-015 (`docs/decisions/ADR-015-deck-cartes-defaut.md`, the
default application hand of a fresh Deck filled from installed catalogue
roles; no Settings inventory change) and ADR-016
(`docs/decisions/ADR-016-champ-shell-surfaces.md`, the stash drawer as a
shell-field member with topology tests for sheet, popouts and Settings; no
Settings inventory change) and ADR-017
(`docs/decisions/ADR-017-deck-look-controls.md`, the Deck look controls and
the Agnosix Deck page layout: 12 surface controls, 113 to 121 on the default
facts, dependent fan rows, `reserve_deck` edge zone) and ADR-018
(`docs/decisions/ADR-018-modules-menu-context-groupes.md`, the modules'
menu, context form, stacked tokens and group gaps; 21 pages / 123 controls
on the default facts, the two added controls being tokens stacked at rest
and between the groups), ADR-019
(`docs/decisions/ADR-019-appstack-suites-jokers.md`, the AppStack's four
suits and ★ Jokers rubric with the documented no-macro fallback; no
Settings inventory change), ADR-020
(`docs/decisions/ADR-020-cache-cartes-tiroir.md`, the stash drawer's titled
cards with the Deck's form and face in a wrapping grid; no Settings inventory
change) and ADR-021
(`docs/decisions/ADR-021-autorite-macros-jokers.md`, the macro authority and
Jokers in the AppStack and default hand; no Settings inventory change) and
ADR-022 (`docs/decisions/ADR-022-matiere-photo.md`, the material law over a
picture wallpaper; no Settings inventory change) and ADR-023
(`docs/decisions/ADR-023-matiere-transition-bar.md`, the travelling Bar's arms
in the shell field and material law; no Settings inventory change) and
ADR-024 (`docs/decisions/ADR-024-macros-delai-glisser-joker.md`, 160 ms
between macro steps and dragging a Joker out of the AppStack; no Settings
inventory change) and ADR-025
(`docs/decisions/ADR-025-plafond-s006-mouvements-controles.md`, SUR-012
ceiling raised to 23 pages / 253 controls for S-006's Mouvements then
Contrôles pages, Labo kept out of the product).
