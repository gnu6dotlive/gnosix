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

const REGULAR_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-Regular.ttf");
const MEDIUM_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-Medium.ttf");
const SEMIBOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-SemiBold.ttf");
const BOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/space-grotesk/GnosixProductSans-Bold.ttf");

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
    }
}
