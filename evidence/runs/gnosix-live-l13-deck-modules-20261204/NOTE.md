# Live run L13 (2026-12-04): the Deck's modules (DECK-MOD-01A, DECK-MOD-01B)

L13 ran `campaign/deck-v2-modules-20261204` at `f3626503` live. Scene and profile authority ran together on an empty
test profile store. Afterwards the deployed main binaries (`0b557242…`, `19949f43…`) were restored, and the real profile
store did not change (`real-store-diff.txt`: empty). The pins store `~/.local/state/gnosix/deck.json` is real, and S3
rewrote it. It was backed up first and put back byte for byte (`pins-check.txt`, `pins-check2.txt`: OK). The evidence
holds only its hash, not a copy.

- **At start, the real pins store already had modules.** `deck.json` already held a `modules` list, written by the
  archive scene before 2026-12-03. Its order was Settings, AppStack, microphone. The ported store read that list as it
  was (`deck-at-start.log`), which shows it is compatible with what the archive wrote.
- **S0.** After the appcards there were three cards: the microphone, the gear and the magnifier. They were the
  appcards' size and rode the wave.
- **S1.** A click on the magnifier opened the AppStack. Its card became the search field, and the neighbouring cards
  stayed outside it. The search answered, and Escape closed it.
- **S2.** A click on the gear opened Settings.
- **S3, Settings › Deck › Modules.**
  - The microphone was unpinned and pinned back twice. Each time it came back first (`SAVED` ×4).
  - "Earlier" and "later" moved the AppStack and the microphone one place each time, as the model says.
  - A click on the place of the AppStack or Settings was refused (`REFUSED detail=NotRemovable`, 3 and 11 times).
  - The author left the magnifier first (`appstack`, `settings`, `dictation`). That is where they left it, not a
    defect. Phase 4 put the store back.
- The keyboard did not change.

**Receipts.** `receipts-s1-s3.log`:
- `GNOS_UX_DECK_MODULE … op=activate`: appstack ×4, settings ×4.
- Every `deck_module_*` edit, with the order after it.

**Notes:**
- The author clicked the place of Settings 11 times in a row. A refused click shows nothing on screen, apart from the
  receipt. This is open: should a fixed module's place show that it cannot be removed?
- `pins-modules-s3.txt` is empty: the contract's grep expected the JSON on one line. Iceman read the final order with
  `jq`.
- `receipts-s1-s3.log` cuts `GNOS_UX_DECK` lines at 260 characters, so some module lists in it are incomplete. The
  `GNOS_UX_DECK_MODULE` lines carry the full order.
