//! Agnosix product typography fonts.
//!
//! The design's sans is Space Grotesk (SIL OFL 1.1), derived into static
//! Gnosix Product Sans instances (Regular, Medium, SemiBold, Bold) like the
//! reference Bar font: the bytes and their license are embedded, registered
//! in the process text system only; the host's fontconfig is never touched.

use std::borrow::Cow;

use gpui::{Font, FontStyle, FontWeight, TextSystem};

pub const PRODUCT_FONT_REGULAR: &str = "Gnosix Product Sans Regular";
pub const PRODUCT_FONT_MEDIUM: &str = "Gnosix Product Sans Medium";
pub const PRODUCT_FONT_SEMIBOLD: &str = "Gnosix Product Sans SemiBold";
pub const PRODUCT_FONT_BOLD: &str = "Gnosix Product Sans Bold";
pub const PRODUCT_MONO_REGULAR: &str = "Gnosix Product Mono Regular";
pub const PRODUCT_MONO_MEDIUM: &str = "Gnosix Product Mono Medium";
pub const PRODUCT_MONO_SEMIBOLD: &str = "Gnosix Product Mono SemiBold";

const REGULAR_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-Regular.ttf");
pub(crate) const MEDIUM_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-Medium.ttf");
const SEMIBOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-SemiBold.ttf");
const BOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-Bold.ttf");
const MONO_REGULAR_BYTES: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex-mono/GnosixProductMono-Regular.ttf");
const MONO_MEDIUM_BYTES: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex-mono/GnosixProductMono-Medium.ttf");
const MONO_SEMIBOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex-mono/GnosixProductMono-SemiBold.ttf");

/// Register the four static product faces with this process's text system.
/// Idempotent: already registered families are left as is. Returns whether
/// every face is available afterwards.
pub fn register_product_fonts(text_system: &TextSystem) -> bool {
    if !product_font_registered(text_system) {
        let _ = text_system.add_fonts(vec![
            Cow::Borrowed(REGULAR_BYTES),
            Cow::Borrowed(MEDIUM_BYTES),
            Cow::Borrowed(SEMIBOLD_BYTES),
            Cow::Borrowed(BOLD_BYTES),
            Cow::Borrowed(MONO_REGULAR_BYTES),
            Cow::Borrowed(MONO_MEDIUM_BYTES),
            Cow::Borrowed(MONO_SEMIBOLD_BYTES),
        ]);
    }
    product_font_registered(text_system)
}

pub fn product_font_registered(text_system: &TextSystem) -> bool {
    let names = text_system.all_font_names();
    [
        PRODUCT_FONT_REGULAR,
        PRODUCT_FONT_MEDIUM,
        PRODUCT_FONT_SEMIBOLD,
        PRODUCT_FONT_BOLD,
        PRODUCT_MONO_REGULAR,
        PRODUCT_MONO_MEDIUM,
        PRODUCT_MONO_SEMIBOLD,
    ]
    .iter()
    .all(|family| names.iter().any(|name| name == family))
}

/// The product sans face for a weight.
pub fn product_font_family(weight: FontWeight) -> &'static str {
    match weight {
        FontWeight::BOLD => PRODUCT_FONT_BOLD,
        FontWeight::SEMIBOLD => PRODUCT_FONT_SEMIBOLD,
        FontWeight::MEDIUM => PRODUCT_FONT_MEDIUM,
        _ => PRODUCT_FONT_REGULAR,
    }
}

/// The product mono face for a weight (IBM Plex Mono derived).
pub fn product_mono_family(weight: FontWeight) -> &'static str {
    match weight {
        FontWeight::BOLD => PRODUCT_MONO_SEMIBOLD,
        FontWeight::SEMIBOLD => PRODUCT_MONO_SEMIBOLD,
        FontWeight::MEDIUM => PRODUCT_MONO_MEDIUM,
        _ => PRODUCT_MONO_REGULAR,
    }
}

/// The product mono font at a weight.
pub fn product_mono(weight: FontWeight) -> Font {
    Font {
        family: product_mono_family(weight).into(),
        weight,
        style: FontStyle::Normal,
        ..Default::default()
    }
}

/// The product sans font at a weight.
pub fn product_font(weight: FontWeight) -> Font {
    Font {
        family: product_font_family(weight).into(),
        weight,
        style: FontStyle::Normal,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_sans_registers_in_the_process_text_system() {
        let platform = gpui_platform::current_platform(true);
        let text_system = TextSystem::new(platform.text_system());
        assert!(register_product_fonts(&text_system));
        assert!(product_font_registered(&text_system));
        assert_eq!(product_font(FontWeight::BOLD).family, PRODUCT_FONT_BOLD);
        assert_eq!(
            product_font_family(FontWeight::NORMAL),
            PRODUCT_FONT_REGULAR
        );
        assert_eq!(
            product_mono(FontWeight::SEMIBOLD).family,
            PRODUCT_MONO_SEMIBOLD
        );
        assert_eq!(
            product_mono_family(FontWeight::NORMAL),
            PRODUCT_MONO_REGULAR
        );
        let settings = include_str!("settings_view.rs");
        assert!(settings.matches("mono_line(").count() >= 3);
        for (name, source) in [
            ("bar_popout_view", include_str!("bar_popout_view.rs")),
            (
                "bar_status_popout_view",
                include_str!("bar_status_popout_view.rs"),
            ),
            (
                "notification_centre_view",
                include_str!("notification_centre_view.rs"),
            ),
            ("stack_view", include_str!("deck/stack_view.rs")),
            (
                "deck_actions",
                include_str!("scene_runtime/deck_actions.rs"),
            ),
            ("deck_dock", include_str!("scene_runtime/deck_dock.rs")),
            ("utilities_view", include_str!("utilities_view.rs")),
            ("desktop_layer", include_str!("desktop_layer.rs")),
            ("product_bar", include_str!("product_bar.rs")),
            (
                "appstack_search_input",
                include_str!("product_appstack_search_input.rs"),
            ),
        ] {
            assert!(
                source.contains("product_fonts::PRODUCT_FONT_"),
                "{name} paints with the product sans"
            );
        }
    }
}
