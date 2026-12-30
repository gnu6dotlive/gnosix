# ADR-009 — Fenêtres: focus-frame colours as tokens or `#rrggbb`

- **Status:** accepted (S-006 follow-up, 2026-12-29: closes the
  arbitrary-colour limitation ADR-007 recorded).
- **Keeps:** SUR-012 — the ratchet stays 21 pages / 121 controls.

## Context

ADR-007 brought the focus frame to `Réglages › Fenêtres` but limited its
three colours (`active_a`, `active_b`, `inactive`) to six cycles of product
tokens, because the Settings line inventory had no colour input. The mockup
(`gnu6/desk`, `render/settings.js` `windowsPage`) uses a colour input, so the
operator could choose any colour; S-006 still listed the free colours as
missing.

## Decision

1. **`FrameColor` carries a custom colour**: the six token variants
   (`Primary`, `Ink`, `Tertiary`, `Error`, `SecondaryInk`, `Outline`) plus
   `Custom(u32)` (0xRRGGBB). On disk a token keeps its name (`"ink"`,
   `"secondary_ink"`, …) and a custom colour is written `"#rrggbb"`;
   deserialisation accepts a token name or any `#rrggbb` (the `#` may be
   omitted). An invalid colour loses only that field, like every other
   `frame` field; existing `wm.json` files load unchanged.
2. **Clicking a colour row opens a text prompt** instead of cycling tokens:
   `LiveControl::WmFrameColour(field)` opens an inline prompt on the page
   (`Colour (<field>)` + the typed text, and a caption naming the accepted
   tokens and `#rrggbb`). Typing accepts token letters and hex, Backspace
   edits, Enter applies, Escape cancels, and a refused value keeps the prompt
   open with a `refused` receipt. The three colour rows keep their places, so
   the inventory stays at **121 controls**.
3. **Applying** parses the text, sets the field (`FramePrefs::set_color`),
   saves `wm.json` and projects the full `hl.config` table again (the custom
   colour becomes `rgba(<rrggbb>ee)` in `col.active_border` or
   `col.inactive_border`). Receipts: `GNOS_UX_WM_FRAME_COLOUR op=prompt`,
   `op=cancelled`, `op=refused`, and the applied line
   `GNOS_UX_WM_FRAME_COLOUR field=… colour=#… changed=… outcome=…`.
4. `FrameColor::parse` is the one parser: `#a1b2c3` and `A1b2C3` both yield
   `Custom(0xa1b2c3)`; token aliases (`secondary ink`, `secondary_ink`,
   `secondaryink`) are accepted; anything else is refused.

## Consequences

- The French catalogue gains the prompt texts (`fr.json`, 586 entries, 0
  unused).
- Tests: `wm_options`
  (`frame_colours_accept_tokens_and_custom_hex`: parsing, serialisation,
  round-trip, invalid field isolation, Lua `rgba(123456ee)`), `settings_pages`
  (`windows_page_edits_frame_colours_as_text_and_shows_the_prompt`), and the
  nested interaction harness step 5 (`tools/nested-interact.sh`): it clicks
  `Active, first colour`, waits for the prompt receipt, types `123456` + Enter,
  checks `wm.json` `"active_a": "#123456"` and reads Hyprland's active border
  back as `ee123456|45.000…`; capture
  `.ci-cache/nested/interact-20261229-204624-3672156/11-settings-windows-frame.png`
  shows `Custom · #1234…`.
- Remaining under S-006: the Mouvements (flight contracts) and Contrôles
  (signed shortcut table) pages, and the named-rule limitation noted in
  ADR-008 when `wm.json` is edited while Gnosix is not running.
