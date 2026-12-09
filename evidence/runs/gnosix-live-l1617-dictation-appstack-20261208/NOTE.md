# Live run L16-17 (2026-12-08): the dictation v2 and the AppStack v2 in one scene

L16-17 ran `campaign/appstack-v2-20261205` at `36a236c2` live: PR #44, which contains PR #43's dictation v2 synced with
main `6ac22892`. Only the scene was lent (`bin.sha256`); the profile authority stayed the deployed main one
(`50fb139e…`). Afterwards the deployed scene `d86e3a6d…` was restored, along with `surfaces.json` and `deck.json`
(byte for byte). The Deck edge was set in the real profile for question 4, then set back to Auto by the author
(`deck_edge` and `deck_hides`: None). The author did all the input; nothing was injected.

**Before any question.**
- `reserved` stayed at 44/10/10/10 on both outputs, six readings over 30 s (`reserved-stable.txt`).
- There was no reservation burst, no panic, and no failed dictation control.

**Dictation (PR #43).**
- The microphone card was at rest, neither dimmed nor red.
- The bubble's three forms were seen in place: the companion following the pointer, on the microphone card, and in a
  screen corner. With the Deck turned on the right edge, the card's bubble stood toward the screen
  (`dictation-side.log`: `form=card screen=DP-2 grows=down`). The bubble never took a click.
- The text reached the bubble only once the dictation backend ran. In the first three attempts the bubble came out
  empty and left late; the scene received `state=transcribing text_len=0`, then `idle`. The cause was outside the
  scene:
  - Handy's Voxtral model ran out of GPU memory (`ErrorOutOfDeviceMemory` on an 805 MiB Vulkan buffer, beside
    llama-server and a second dictation service, hex);
  - its streaming worker then crashed (SIGSEGV), and it fell back to the CPU.
  - Once it had, the text appeared in the bubble.
- When streaming dies, Handy does not publish its batch result to `gnos.ux.Indicator1`. That is the backend's side;
  the scene shows only what is published.
- The run read `GNOS_UX_DICTATION_POINTER phase=1` lines after a dictation as the pointer still being polled
  (`dictation-1.log`). These came from the scene's root move handler, a receipt that has existed since DICTATION-01,
  not from the Hyprland poll. That handler now writes `GNOS_UX_DICTATION_DRAG`, on press and release only.

**AppStack (PR #44).** No application was launched.
- The categories stood in a rail on the left, All first.
- Shift+Tab reached the rail from the grid.
- The counts appeared while typing, and an empty category was dimmed.
- Typing `@` proposed the search modes, and choosing one wrote its prefix.
- Three quick openings stayed stable, with no swing.
- `conflicts.log`: while it opens, the grid overlaps the Deck's row by 8.7 → 5.5 → 2.7 px, then by nothing once it
  has settled.
