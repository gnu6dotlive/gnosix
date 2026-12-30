//! DECK-FORM-01: the Deck's form, as the operator's profile sets it
//! (`bar.deck_form`).
//!
//! - **One material with the frame** (the default): the Deck rests flush
//!   against the frame and is part of the shell's field; the field fills the
//!   joint with its fillet and the hump rises out of the same material.
//! - **A separate shape**: the Deck stands 16 px off its edge and paints its
//!   own outline (what it always did).

use super::*;
use crate::deck::wave::DeckTurn;
use crate::rail_topology::RailSide;
use in_gnu_os_settings_read_model::{BarEdgePreference, DeckForm};

/// How far a separate Deck stands off its edge (TOPO-01C2b).
const APART_GAP: f32 = 16.0;

/// How far the Deck rests from its edge for `form`: on the frame when it is
/// one with it, 16 px off it otherwise.
pub(super) fn edge_gap(form: Option<DeckForm>) -> f32 {
    match form {
        Some(DeckForm::Apart) => APART_GAP,
        None | Some(DeckForm::Fused) => crate::reference_bar::border_thickness(),
    }
}

/// DECK-FORM-01D: the edge the Deck stands on, from the profile's
/// `deck_edge` (absent: Auto, the bottom) and the Bar's side: never the
/// Bar's edge, the opposite one then.
pub(super) fn deck_edge(bar: RailSide, wanted: Option<BarEdgePreference>) -> RailSide {
    let wanted = match wanted {
        Some(BarEdgePreference::Top) => RailSide::Top,
        Some(BarEdgePreference::Left) => RailSide::Left,
        Some(BarEdgePreference::Right) => RailSide::Right,
        Some(BarEdgePreference::Bottom) | None => RailSide::Bottom,
    };
    if wanted != bar {
        return wanted;
    }
    match bar {
        RailSide::Left => RailSide::Right,
        RailSide::Right => RailSide::Left,
        RailSide::Top => RailSide::Bottom,
        RailSide::Bottom => RailSide::Top,
    }
}

/// DECK-FORM-01D: where a Deck on a side edge (`left` or the
/// right) is laid out unturned, and where its centre is painted: upright
/// against the edge `gap` off it, centred along the free height between
/// the frame's `insets` (left, top, right, bottom). The unturned row is laid
/// in the middle of the free width, so the envelope it carries resolves.
pub(super) fn side_deck_place(
    viewport: (f32, f32),
    insets: (f32, f32, f32, f32),
    gap: f32,
    left: bool,
) -> DeckTurn {
    let (inset_left, inset_top, inset_right, inset_bottom) = insets;
    let half = crate::deck::height() / 2.0;
    let at = (
        if left {
            gap + half
        } else {
            viewport.0 - gap - half
        },
        (inset_top + viewport.1 - inset_bottom) / 2.0,
    );
    // The unturned row is only a layout place: the middle of the free width
    // keeps it, and its wave, inside the envelope's safe bounds. Against an
    // edge the solver refuses it and the scene paints nothing.
    let middle = (inset_left + viewport.0 - inset_right) / 2.0;
    // A quarter turn on both sides, so the row reads from the top down; on
    // the right the Deck hangs, so its hump still faces the screen.
    DeckTurn {
        quarter: 1,
        pivot: (middle, at.1),
        at,
    }
}

impl SceneHost {
    /// DECK-FORM-01D: the edge the Deck stands on.
    pub(super) fn deck_edge(&self) -> RailSide {
        deck_edge(
            self.rail_side(),
            self.product_runtime.preferences().bar_overrides.deck_edge,
        )
    }

    /// DECK-FORM-01D: on a side edge, the Deck's turn and where its
    /// unturned row is laid out (its centre); `None` on the top and bottom
    /// edges, laid as ever.
    pub(super) fn side_deck_centre(&mut self, viewport: SurfaceViewport) -> Option<(f32, f32)> {
        let left = match self.deck_edge() {
            RailSide::Left => Some(true),
            RailSide::Right => Some(false),
            RailSide::Top | RailSide::Bottom => None,
        };
        let turn = left.map(|left| {
            side_deck_place(
                (viewport.width, viewport.height),
                self.rail_side().insets4(),
                self.deck_edge_gap(),
                left,
            )
        });
        self.deck_side = left;
        self.deck_turn = turn;
        turn.map(|t| t.pivot)
    }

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
    use crate::deck::wave::{DeckTurn, WaveInput, deck_shape};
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
    fn the_deck_takes_its_edge_and_never_the_bars() {
        use BarEdgePreference as P;
        // Auto: the bottom, or the top when the Bar is there.
        assert_eq!(deck_edge(RailSide::Left, None), RailSide::Bottom);
        assert_eq!(deck_edge(RailSide::Bottom, None), RailSide::Top);
        assert_eq!(deck_edge(RailSide::Top, Some(P::Left)), RailSide::Left);
        assert_eq!(deck_edge(RailSide::Left, Some(P::Left)), RailSide::Right);
        assert_eq!(deck_edge(RailSide::Right, Some(P::Right)), RailSide::Left);
        assert_eq!(deck_edge(RailSide::Top, Some(P::Top)), RailSide::Bottom);
    }

    #[test]
    fn a_side_deck_stands_upright_against_its_edge_reading_from_the_top_down() {
        let view = (1280.0, 800.0);
        let insets = (10.0, 10.0, 60.0, 10.0);
        let half = crate::deck::height() / 2.0;
        let left = side_deck_place(view, insets, 10.0, true);
        assert_eq!(left.quarter, 1);
        assert_eq!(left.at, (10.0 + half, 400.0));
        // The unturned row is laid in the middle of the free width.
        assert_eq!(left.pivot, (615.0, 400.0));
        let right = side_deck_place(view, insets, 10.0, false);
        assert_eq!(right.at, (1270.0 - half, 400.0));
        assert_eq!(right.pivot, (615.0, 400.0));
        // The row's first slot is painted above its last, on both sides.
        for turn in [left, right] {
            let first = turn.map(turn.pivot.0 - 100.0, turn.pivot.1);
            let last = turn.map(turn.pivot.0 + 100.0, turn.pivot.1);
            assert!(first.1 < last.1 && (first.0 - last.0).abs() < 1e-3);
        }
        // Growing up on the left, the hump faces right; hanging on the
        // right, it faces left: toward the screen both times.
        let up = left.map(left.pivot.0, left.pivot.1 - 1.0);
        assert!(up.0 > left.at.0);
        let down = right.map(right.pivot.0, right.pivot.1 + 1.0);
        assert!(down.0 < right.at.0);
    }

    #[test]
    fn a_turned_decks_hump_is_a_field_member_beside_it() {
        let base_top = 400.0;
        let input = WaveInput {
            pointer: 60.0,
            amount: 1.0,
            ..WaveInput::default()
        };
        let cards: Vec<_> = (0..3)
            .map(|i| crate::deck::DeckCard {
                key: format!("c{i}"),
                entry: None,
                name: format!("C{i}"),
                icon: None,
                pinned: true,
                windows: Vec::new(),
                focused: false,
                suit: "♣",
            })
            .collect();
        let shape = deck_shape(&cards, 100.0, base_top, true, (0.0, 1280.0), &input);
        let pivot = (
            shape.base.x + shape.base.width / 2.0,
            shape.base.y + shape.base.height / 2.0,
        );
        let turned = shape.turned(DeckTurn {
            quarter: 1,
            pivot,
            at: (40.0, 400.0),
        });
        let members = crate::shell_field_paint::deck_members(&turned, false, hole());
        assert_eq!(members.len(), 2, "the base and the hump");
    }

    #[test]
    fn a_turned_decks_label_is_laid_across_the_row_and_stands_upright() {
        use crate::deck::wave::{TAB, TabInput};
        let cards: Vec<_> = (0..3)
            .map(|i| crate::deck::DeckCard {
                key: format!("c{i}"),
                entry: None,
                name: format!("C{i}"),
                icon: None,
                pinned: true,
                windows: Vec::new(),
                focused: false,
                suit: "♣",
            })
            .collect();
        let rest = deck_shape(
            &cards,
            100.0,
            300.0,
            true,
            (0.0, 1000.0),
            &WaveInput::default(),
        );
        let centre = rest.cards[1].x + rest.cards[1].width / 2.0;
        let label = 140.0;
        let input = WaveInput {
            tab: Some(TabInput {
                center: centre,
                width: TAB,
                extrusion: label,
                height: label,
                across: true,
            }),
            ..WaveInput::default()
        };
        let shape = deck_shape(&cards, 100.0, 300.0, true, (0.0, 1000.0), &input);
        let pivot = (
            shape.base.x + shape.base.width / 2.0,
            shape.base.y + shape.base.height / 2.0,
        );
        let turned = shape.turned(DeckTurn {
            quarter: 1,
            pivot,
            at: (60.0, 400.0),
        });
        let text = turned.tab.expect("the label turns with the Deck").text_box;
        // Turned, the text box is as wide as the label and a line high.
        assert!((text.width - label).abs() < 1.0, "{text:?}");
        assert!((text.height - TAB).abs() < 1.0, "{text:?}");
        // It stands beside the Deck, toward the screen.
        assert!(text.x >= turned.base.x + turned.base.width - 1.0);
    }

    #[test]
    fn a_fused_deck_rests_on_the_frame_and_a_separate_one_stands_off_it() {
        assert_eq!(edge_gap(None), crate::reference_bar::border_thickness());
        assert_eq!(
            edge_gap(Some(DeckForm::Fused)),
            crate::reference_bar::border_thickness()
        );
        assert_eq!(edge_gap(Some(DeckForm::Apart)), 16.0);
    }

    #[test]
    fn a_side_decks_unturned_row_resolves_its_envelope_on_either_edge() {
        use crate::product_shared_envelope::{SharedDockEnvelope, SharedMotion};
        use gnos_ux_surface::grammar::{GeometryRect, SurfaceViewport};

        let (width, height) = (357.0, crate::deck::HEIGHT);
        for (w, h) in [(1920.0_f32, 1080.0_f32), (1440.0, 2560.0)] {
            for (bar, left) in [(RailSide::Right, true), (RailSide::Left, false)] {
                let turn = side_deck_place((w, h), bar.insets4(), 10.0, left);
                let (x, y) = (turn.pivot.0 - width / 2.0, turn.pivot.1 - height / 2.0);
                let dock =
                    GeometryRect::try_new(x, y, x + width, y + height, height / 2.0).unwrap();
                let viewport = SurfaceViewport {
                    width: w,
                    height: h,
                };
                let motion = SharedMotion::endpoint(false);
                // As the scene resolves it: a Deck on the right edge hangs.
                let resolved = if left {
                    SharedDockEnvelope::resolve(viewport, dock, dock, motion)
                } else {
                    let bottom = h - crate::rail_topology::rail_width() - 16.0;
                    let safe = SharedDockEnvelope::hanging_safe(viewport, y, bottom).unwrap();
                    SharedDockEnvelope::resolve_top_anchored(viewport, dock, motion, safe)
                };
                assert!(
                    resolved.is_ok(),
                    "{w}x{h} left={left}: {:?}",
                    resolved.err()
                );
            }
        }
    }
}
