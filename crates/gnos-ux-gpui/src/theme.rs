//! The Agnosix theme: the dark tokens of the shell, and the light « Ivory »
//! theme of `gnu6/desk` `tokens.js` (`Q-34`). Every painted surface and
//! control resolves its colour through this module, so switching the
//! material's tint to Ivory switches the whole shell at once.
//!
//! `rgba(hex)` keeps the dark palette by default and maps the Agnosix dark
//! token values to their Ivory counterparts when the theme is light. Card
//! faces and their ink stay ivory and dark in both themes, as on the mockup
//! (`TOKENS.ivory`, `TOKENS.card-ink`).

use std::sync::atomic::{AtomicBool, Ordering};

static IVORY: AtomicBool = AtomicBool::new(false);

/// Set the theme (true: Ivory).
pub fn set_ivory(on: bool) {
    IVORY.store(on, Ordering::Relaxed);
}

/// Whether the Ivory theme is active.
pub fn is_ivory() -> bool {
    IVORY.load(Ordering::Relaxed)
}

/// The sentinel for `COLOR_IVORY`: the card face stays `#f7f3ed` in both themes.
const CARD_FACE: u32 = 0xf7f3_edfc;
/// The sentinel for `COLOR_CARD_INK`: the card ink stays `#111418`.
const CARD_INK: u32 = 0x1114_18fc;
/// The sentinel for `COLOR_ON_PRIMARY`: dark on the dark accent, white on the
/// Ivory accent (`--on-primary`).
const ON_PRIMARY: u32 = 0x1114_18fd;

/// Resolve a dark-token colour to the active theme's colour, preserving its
/// alpha. Non-token colours (app colours, custom colours, computed materials)
/// pass through unchanged.
pub fn resolve(hex: u32) -> u32 {
    resolve_for(hex, is_ivory())
}

/// Resolve a colour for an explicit theme (pure: used by tests and previews).
pub fn resolve_for(hex: u32, ivory: bool) -> u32 {
    if !ivory {
        return match hex {
            CARD_FACE => 0xf7f3_edff,
            CARD_INK | ON_PRIMARY => 0x1114_18ff,
            _ => hex,
        };
    }
    match hex {
        CARD_FACE => 0xf7f3_edff,
        CARD_INK => 0x1114_18ff,
        ON_PRIMARY => 0xffff_ffff,
        _ => {
            let rgb = hex & 0xffff_ff00;
            let alpha = hex & 0xff;
            // V-009: the mockup's Ivory shadows are warm umber with their own
            // alphas (shadow-card .22, shadow-held .30, shadow-key .14), not
            // the dark theme's 0.35/0.45/0.30 carried over.
            let shadow_alpha = if rgb == 0x0000_0000 {
                match alpha {
                    0x59 => 0x38,
                    0x73 => 0x4d,
                    0x4d => 0x24,
                    _ => alpha,
                }
            } else {
                alpha
            };
            let mapped = match rgb {
                // tokens.js IVORY (the Agnosix dark token -> its Ivory value).
                0x1114_1800 => 0xe9e4_da00, // bg
                0x191d_2200 => 0xf4ef_e600, // surface
                0x252b_3100 => 0xe4dd_d000, // surface-2
                0x0d12_1800 => 0xe4e7_e900, // surface-slate
                0x0d10_1300 => 0xebe5_da00, // well
                0x3037_3e00 => 0xc9c1_b300, // well-edge / edge-soft
                0x454c_5400 => 0xb3ab_9d00, // edge
                0x717a_8300 => 0x958d_8000, // edge-light
                0xa1a6_ad00 => 0x5753_4d00, // ink-2 / secondary text
                0xf7f3_ed00 => 0x1b1a_2000, // ink
                0xff6a_0000 => 0xa843_0000, // primary
                0xff8e_4000 => 0xc252_0000, // primary-hi
                0xc954_0000 => 0x8a37_0000, // primary-deep
                0x8da9_8200 => 0x3c66_3300, // tertiary
                0xf263_6700 => 0xb326_1e00, // alert
                0x87a0_f400 => 0x2f4f_ae00, // info
                0x4169_e100 => 0x1620_5e00, // info-deep
                0xf5a5_2400 => 0x8556_0000, // warn
                0x0000_0000 => 0x3c30_1e00, // shadows and lines: warm umber
                _ => rgb,
            };
            mapped | shadow_alpha
        }
    }
}

/// A token colour for the active theme.
pub fn rgba(hex: u32) -> gpui::Rgba {
    gpui::rgba(resolve(hex))
}

/// A fixed colour that does not follow the theme (the card faces, the
/// tiles, the app colours: `TOKENS.ivory` and `card-ink` stay in Ivory).
pub fn fixed(hex: u32) -> gpui::Rgba {
    gpui::rgba(hex)
}

/// The `lueur` wallpaper palette of the active theme: six pool/ramp colours
/// and the dot rgba, from `tokens.js` (`TOKENS` and `IVORY`).
pub fn wallpaper_colours() -> ([[u8; 3]; 6], [u8; 4]) {
    wallpaper_colours_for(is_ivory())
}

/// The `lueur` palette for an explicit theme.
pub fn wallpaper_colours_for(ivory: bool) -> ([[u8; 3]; 6], [u8; 4]) {
    if ivory {
        (
            [
                [0xe6, 0xc5, 0x96],
                [0xcf, 0xae, 0x7c],
                [0xf1, 0xdb, 0xb3],
                [0xc2, 0xa6, 0x7e],
                [0xda, 0xcb, 0xb1],
                [0xeb, 0xe3, 0xd5],
            ],
            [60, 48, 30, 20],
        )
    } else {
        (
            [
                [0x8a, 0x6a, 0x3e],
                [0x5b, 0x44, 0x26],
                [0xb0, 0x8a, 0x55],
                [0x3d, 0x2e, 0x1c],
                [0x2a, 0x20, 0x16],
                [0x1b, 0x15, 0x0e],
            ],
            [0, 0, 0, 46],
        )
    }
}

/// The card's warm edge: `#a1a6ad` dark, `#8f887c` Ivory (`--edge-warm`).
pub fn edge_warm() -> u32 {
    if is_ivory() { 0x8f88_7cff } else { 0xa1a6_adff }
}

/// The current theme's ink (`#f7f3ed` dark, `#1b1a20` Ivory).
pub fn ink() -> [u8; 3] {
    if is_ivory() {
        [0x1b, 0x1a, 0x20]
    } else {
        [0xf7, 0xf3, 0xed]
    }
}

/// The current theme's surface (`#191d22` dark, `#f4efe6` Ivory).
pub fn surface() -> [u8; 3] {
    if is_ivory() {
        [0xf4, 0xef, 0xe6]
    } else {
        [0x19, 0x1d, 0x22]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_is_the_identity_on_the_palette() {
        for hex in [
            0x1114_18ff,
            0x191d_22ff,
            0x252b_31ff,
            0xf7f3_edff,
            0xa1a6_adff,
            0xff6a_00ff,
            0xf263_67ff,
            0x3037_3eff,
        ] {
            assert_eq!(resolve_for(hex, false), hex, "{hex:08x}");
        }
        assert_eq!(resolve_for(CARD_FACE, false), 0xf7f3_edff);
        assert_eq!(resolve_for(CARD_INK, false), 0x1114_18ff);
        assert_eq!(resolve_for(ON_PRIMARY, false), 0x1114_18ff);
    }

    #[test]
    fn ivory_maps_the_tokens_and_keeps_the_card_face_and_ink() {
        assert_eq!(resolve_for(0x1114_18ff, true), 0xe9e4_daff);
        assert_eq!(resolve_for(0x191d_22ff, true), 0xf4ef_e6ff);
        assert_eq!(resolve_for(0x252b_31ff, true), 0xe4dd_d0ff);
        assert_eq!(resolve_for(0x0d10_13ff, true), 0xebe5_daff);
        assert_eq!(resolve_for(0xf7f3_edff, true), 0x1b1a_20ff);
        assert_eq!(resolve_for(0xa1a6_adff, true), 0x5753_4dff);
        assert_eq!(resolve_for(0xff6a_00ff, true), 0xa843_00ff);
        assert_eq!(resolve_for(0xf263_67ff, true), 0xb326_1eff);
        assert_eq!(resolve_for(CARD_FACE, true), 0xf7f3_edff);
        assert_eq!(resolve_for(CARD_INK, true), 0x1114_18ff);
        assert_eq!(resolve_for(ON_PRIMARY, true), 0xffff_ffff);
        // Alpha is preserved.
        assert_eq!(resolve_for(0x191d_22f7, true), 0xf4ef_e6f7);
        assert_eq!(resolve_for(0x0000_0059, true), 0x3c30_1e38);
        // The Ivory wallpaper is the light `lueur` of tokens.js.
        let (wp, dot) = wallpaper_colours_for(true);
        assert_eq!(wp[3], [0xc2, 0xa6, 0x7e]);
        assert_eq!(wp[5], [0xeb, 0xe3, 0xd5]);
        assert_eq!(dot, [60, 48, 30, 20]);
        let (dark, dot) = wallpaper_colours_for(false);
        assert_eq!(dark[0], [0x8a, 0x6a, 0x3e]);
        assert_eq!(dot, [0, 0, 0, 46]);
    }

    #[test]
    fn ivory_shadow_tokens_use_the_mockups_warm_umber_and_alphas() {
        // Dark tokens keep their black alpha; Ivory swaps the three shadow
        // tokens for the mockup's rgba(60,48,30, alpha) values.
        assert_eq!(resolve_for(0x0000_0059, false), 0x0000_0059);
        assert_eq!(resolve_for(0x0000_0073, false), 0x0000_0073);
        assert_eq!(resolve_for(0x0000_004d, false), 0x0000_004d);
        assert_eq!(resolve_for(0x0000_0059, true), 0x3c30_1e38);
        assert_eq!(resolve_for(0x0000_0073, true), 0x3c30_1e4d);
        assert_eq!(resolve_for(0x0000_004d, true), 0x3c30_1e24);
        // A non-shadow black keeps its alpha and becomes the warm umber.
        assert_eq!(resolve_for(0x0000_00ff, true), 0x3c30_1eff);
    }
}
