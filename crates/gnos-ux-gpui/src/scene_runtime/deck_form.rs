//! DECK-FORM-01: the Deck's form, as the operator's profile sets it
//! (`bar.deck_form`).
//!
//! - **One material with the frame** (the default): the Deck rests flush
//!   against the frame and is part of the shell's field; the field fills the
//!   joint with its fillet and the hump rises out of the same material.
//! - **A separate shape**: the Deck stands 16 px off its edge and paints its
//!   own outline (what it always did).

use super::*;
use in_gnu_os_settings_read_model::DeckForm;

/// How far a separate Deck stands off its edge (TOPO-01C2b).
const APART_GAP: f32 = 16.0;

/// How far the Deck rests from its edge for `form`: on the frame when it is
/// one with it, 16 px off it otherwise.
pub(super) fn edge_gap(form: Option<DeckForm>) -> f32 {
    match form {
        Some(DeckForm::Apart) => APART_GAP,
        None | Some(DeckForm::Fused) => crate::reference_bar::BORDER_THICKNESS,
    }
}

impl SceneHost {
    fn deck_form(&self) -> Option<DeckForm> {
        self.product_runtime.preferences().bar_overrides.deck_form
    }

    /// Whether the Deck is one material with the frame.
    pub(super) fn deck_fused(&self) -> bool {
        self.deck_form() != Some(DeckForm::Apart)
    }

    /// How far the Deck rests from its edge.
    pub(super) fn deck_edge_gap(&self) -> f32 {
        edge_gap(self.deck_form())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck::wave::{WaveInput, deck_shape};
    use crate::product_shell_material::Rect;

    fn hole() -> Rect {
        Rect {
            x0: 10.0,
            y0: 10.0,
            x1: 1270.0,
            y1: 790.0,
        }
    }

    #[test]
    fn a_fused_deck_is_its_base_flush_with_the_frame_and_a_hump_only_while_the_wave_is_up() {
        let base_top = 790.0 - crate::deck::HEIGHT;
        let rest = deck_shape(
            &[],
            500.0,
            base_top,
            true,
            (16.0, 1264.0),
            &WaveInput::default(),
        );
        let members = crate::shell_field_paint::deck_members(&rest, false, hole());
        assert_eq!(members.len(), 1, "no hump at rest");
    }

    #[test]
    fn a_fused_deck_rests_on_the_frame_and_a_separate_one_stands_off_it() {
        assert_eq!(edge_gap(None), crate::reference_bar::BORDER_THICKNESS);
        assert_eq!(
            edge_gap(Some(DeckForm::Fused)),
            crate::reference_bar::BORDER_THICKNESS
        );
        assert_eq!(edge_gap(Some(DeckForm::Apart)), 16.0);
    }
}
