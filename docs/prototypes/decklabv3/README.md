# decklabv3

The modular rewrite of decklabv2 decided in `revue/04-architecture.md` (ADR-DL3-01):
a pure scene engine, with a renderer that only projects it.

| Folder | Role | State |
|---|---|---|
| `src/scene/` | ids derived from the state, schema checks for stored state | tranche 1 |
| `src/wm/` | the Hyprland model, taken from v2 and hardened: no module counters; a whole, checked snapshot (v2 of the layout format) | tranche 1 |
| `src/scene/kinds.js` | entity kinds in in.gnu6's vocabulary: role, keyboard region, minimal target, containment (`within`), attachment (`attachedTo`); paint-only fields | tranche 2 |
| `src/topology/rail.js` | TOPO-01, a port of `rail_topology.rs` (`RailSide`, insets, rail space, `Relocation`); the Rust tests are translated in `tests/rail.test.js` | tranche 2 |
| `src/topology/outputs.js` | an output is a value; reservations declared by entities, resolved per output into insets, work area and drawer edge | tranche 2 |
| `src/tx/tx.js` | intents → (scene′, class); `topologyRevision` moves only when a topological input changes; misdeclared intents are recorded as violations; a scene that breaks containment is refused whole | tranche 2 |
| `src/topology/profile.js` | the one shape: contributors (cards, extrusions) combined into one sampled profile, regularised by morphology (closing by the fillet, opening by the round radius); checks for regularity, margin and containment | tranche 3 |
| `src/topology/negotiate.js` | a surface's size from its measured content: fit, then columns, then scroll; never clipped | tranche 3 |
| `src/topology/material.js` | v2's material (inflated cards, hole, clip path), kept for the hole and the v2 comparison | tranche 3 |
| `lab/profile-compare.mjs` | draws the v2 contour beside the v3 one shape (`revue/img/profile-compare.png`) | tranche 3 |
| `src/render/` | one view per output, projecting the store: frame and Bar from the topology, roles and names from the entity kinds, the Deck's hover wave as a motion (the shape follows it each frame, no topology revision), windows from the wm | tranche 4 |
| `src/icons.js` | Tabler icons only, inlined at build time from `crates/gnos-icons` | tranche 4 |
| `build.py` | one offline page (`../decklabv3.html`); every module keeps its own scope; imports resolved at build time; unknown names, cycles and unknown icons stop the build | tranche 4 |
| `qa/run.cjs` | browser QA: roles, live shape checks while hovering, the 1000-title bench, the rail move, the cost of the shape | tranche 4 |
| `src/motion/motion.js` | motion contracts, hardened: duplicates refused, `held.window` and `held.card` distinct, the face as a continuous phase (a takeover keeps rect, rotation, face and turn, and lands flat), flights holding their entity and output ids, carried by translation, starting from the drawn rect. The views play them from tranche 7 (cards opening windows, the stash); a layout motion `desktop.layout` (a launch's retile: the windows already there slide to their new tiles and are in place before the card lands; `retileMs`, capped 40 ms before the landing; tranche 8m) | tranche 5 |
| `src/a11y/a11y.js` | the keyboard model from the topology (Tab between regions — open surface, Bar, Deck, windows — arrows along each region's axis, Home/End, memory per region), Escape on a surface stack per output with the focus given back, names composed from the state, WCAG contrast; the light dismiss (a press closes every open surface it is not in, a surface's own opener left to the click; tranche 8i) | tranche 6 |
| `src/render/flights.js` | the flight runtime of an output: plays the contracts (one object, one flight; takeover by key), faces scaled from their natural size | tranche 7a |
| `src/render/bar.js` | the Bar on hover (a motion: a band on the rail side of the one shape, never a reservation) and its envelope (decision B, then Q-04 B in 8l: one envelope, no tabs; its content follows the module hovered or clicked, each module a disclosure button; panels for session, workspaces, calendar, quick settings, notifications), flush with the frame's corner | tranches 7b, 8l |
| `src/render/deck-layout.js` (groups) | between the Deck's groups (hand, module cards, cache): a named space the matter bridges, or a groove (Réglages › Deck, « Entre les groupes »); both come out of the one shape's closing, never a drawn line (Q-10 C) | tranche 8l |
| `src/render/seed.js` (outputs) | one output at start (Q-05 A); the portrait output is switched on and off in Réglages › Affichage, as a monitor plugged or not: it comes with its Bar, its Deck and main's common hand in its order (`addOutput`), and goes in one `output.remove`; its view is made or dropped, the choice remembered | tranche 8k |
| `src/tx/tx.js` (modules) | the modules between the Deck and the Bar (Q-07 B): two kinds, `module` in the Bar and `deckmodule` in the Deck; `module.place` reorders one in its container, `module.convert` passes it to the other with its state, what pointed at it (an opener, an anchor, the focus) following; a press past the slop carries it at once, without the hold ring (the cards' and the windows'); a module stays on its output; `moduleErrors` holds once-per-output and the orders; the place is kept per output (`decklabv3.modules`: `moduleLayout` saves it, `restoreModules` puts it back on the seed at start and when an output returns) and Réglages › Deck restores the seed's original place | tranche 8j |
| `src/render/settings.js` | the Réglages: the shell's 5 categories and 23 pages (3 lab-only), semantic controls (radio groups, switches, ranges named by their row); a panel out of the Deck, measured once over every page, its page a paint | tranche 7c |
| `src/gesture/drag.js` | the card's gesture, pure: a press is a click, a hold lifts, an early move reorders, a breakout grabs; the release says what the gesture is (a slot, a launch, a cancel) | tranche 7d |
| `src/gesture/resize.js` | resizing by the border: the border under a point (inside band and gap), the cursor, a floating window's edge | tranche 8d |
| `src/wm/hyprconf.js` | the wm's options as one table (engine key, hyprland.conf path, control, group), rules checked as data, and the lines for hyprland.conf | tranche 8f |
| `src/notify/notify.js` | the notifications: one list, newest first, capped and checked; « Ne pas déranger » and « Afficher les toasts » decide whether a new one shows. The centre is the Bar's Notifications tab (a fifth module, its bell and count); a toast is a `toast` entity out of the rail, a block of the one shape toward the far end of the side, measured once, held under the pointer, said by one live region. Since 8p, the shell's: a rule per application (show, silent, off), the critical that passes « Ne pas déranger », actions (on the toast and in the centre; a resident one stays), the centre grouped by application (three in preview, unfolded with the actions, closed at once) | tranches 8h, 8p |
| `src/scene/stash.js` | the cache's piles, pure and ported from the v2's `stashItems`: « Un paquet » (one pile) or « Une pile par app » (apps in the order of their first fold, capped, the rest in « + »); a pile is a `stash` card of the Deck with its own sheet, and a change of piles is the topology transaction `stash.piles` (Q-15) | tranche 8q |
| `src/render/main.js` (card modes) | the v2's J1: a card's click joins (the app's window here, else its latest, else one from the cache, else a new one; its next window when already focused) or launches; Shift launches; the mode belongs to the app, chosen by two radio items in the sheet | tranche 8q |
| `src/controls/controls.js` | the shortcut table (one registry, ported from the v2): it drives the lab's keys (Alt for Super), Réglages › Contrôles and the signed block in hyprland.conf (`# gnosix:begin rev=N sha256=H`, wm options and rules first, from `hyprconf.js`); the read-back classifies every bind (owned, adopted, external, conflict, missing), a drift row is adopted or released, a hand edit is shown and imported or rewritten, never written over; `sha256.js` signs it from file:// | tranche 8g |
| `src/scene/kinds.js` (deckmodule) | the Deck's module cards (AppStack, Settings) are a kind of their own: buttons in the Deck's row, never armed cards; a click opens their surface | tranche 7j |
| `src/render/i18n.js` | French and English: the French text is the key, the dictionary is the only translation, `tr()` at the render boundary; the Réglages Language page switches, and the choice is remembered | tranche 8b |
| `src/render/main.js` (session) | the session panel: lock is real (a dated lock screen, Enter or the button unlocks, the desk is inert); sleep, log out, reboot and power off say they are simulated | tranche 8a |
| `src/render/main.js` (focus) | the pointer gives the keyboard: a hovered window takes the wm focus, a hovered card, module or surface item takes the keyboard; a key pins it under the cursor and the pointer retakes after `retakePx` when `mouseRefocus` is on (scope: all, windows, none) | tranche 7k |
| `src/render/main.js` (memory) | the layout is saved to localStorage when it changes and restored at load through `importLayout`; a snapshot that fails its checks is dropped whole and the seed stays (tranche 7h) | tranche 7h |
| `src/appstack/search.js` | the AppStack's search, pure and ported from the shell: the `@x ` modes (hidden, proposed on `@`), the fuzzy score, the field's intent (browse, proposing, search, unknown), the rail with its counts, the frequent row then A–Z under grouped letter headings | tranche 8n |
| `src/render/view.js` (AppStack) | the AppStack of a Deck (8n): the whole catalogue as cards, the field, the rail of v2's four suits, the `@` proposals, the « armée » mark (« ouverte » behind a setting, Q-13), a card's actions inline; its state is a paint, measured again only when the grid changes shape; arming is one transaction and a card's sheet disarms it in its scope (J10) | tranches 7g, 8n |
| `src/render/tokens.js` | the design tokens (Anthracite + Signal Orange, semantic/app colors, radii, type and material edges) set as CSS variables at start; measured contrast pairs; « Matière et congé » controls and the Instrument page voice | tranches 6, 8r |

```
node --test tests/          # the engine, in node
python3 build.py            # ../decklabv3.html
node qa/run.cjs <out-dir>   # the page, in a headless browser
```

decklabv2 stays frozen as the reference until the parity suite (tranche 7) is green.
The parity with the v2 is tracked in `parite-v2.md` (what is covered, what is missing, the decisions to take).
