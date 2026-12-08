//! BAR-04B: the Deck hides and comes back, as the operator chose.
//!
//! The choice is durable (`bar.deck_hides` in the profile; absent, the Deck
//! stays visible). Hidden, the Deck slides out through its own edge, the way
//! it leaves an edge when the Bar takes it (BAR-01C): it is extruded, never
//! faded. A strip along that edge brings it back. It stays while the pointer
//! is over it, while the AppStack or a card's sheet is out, and while
//! something is pressed or carried. The strip's width and both delays are
//! advanced settings.
//!
//! This module is the pure part: what the Deck wants, where it listens, how
//! far it has slid. The scene owns the delays and the receipt
//! (`GNOS_UX_DECK_REVEAL`).

/// How fast the Deck slides: the time constant of its ease, in seconds.
pub const SLIDE_TIME_S: f32 = 0.09;

/// What keeps the Deck out whatever the pointer does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeckHolds {
    pub appstack_open: bool,
    pub sheet_open: bool,
    pub carrying: bool,
    pub pressed: bool,
}

impl DeckHolds {
    pub const fn any(self) -> bool {
        self.appstack_open || self.sheet_open || self.carrying || self.pressed
    }
}

/// A rectangle as (left, top, width, height), in scene pixels.
pub type Area = (f32, f32, f32, f32);

fn contains((l, t, w, h): Area, (x, y): (f32, f32)) -> bool {
    x >= l && x <= l + w && y >= t && y <= t + h
}

/// DECK-FORM-01D: the strip that brings back a Deck on a side edge: the
/// output's left side, or its right.
pub fn reveal_strip_side(viewport: (f32, f32), left: bool, strip_px: f32) -> Area {
    let strip = strip_px.max(1.0);
    if left {
        (0.0, 0.0, strip, viewport.1)
    } else {
        (viewport.0 - strip, 0.0, strip, viewport.1)
    }
}

/// The strip along the Deck's edge that brings it back: the top of the
/// output when the Deck stands at the top, else its bottom.
pub fn reveal_strip(viewport: (f32, f32), on_top: bool, strip_px: f32) -> Area {
    let strip = strip_px.max(1.0);
    if on_top {
        (0.0, 0.0, viewport.0, strip)
    } else {
        (0.0, viewport.1 - strip, viewport.0, strip)
    }
}

/// Whether the Deck wants to be hidden now.
///
/// `deck` is where the Deck is painted; it counts only while the Deck is
/// mostly out (`hide < 0.5`), so a Deck sliding away does not hold itself
/// by passing under a still pointer.
pub fn wants_hidden(
    hides: bool,
    holds: DeckHolds,
    pointer: Option<(f32, f32)>,
    strip: Area,
    deck: Option<Area>,
    hide: f32,
) -> bool {
    if !hides || holds.any() {
        return false;
    }
    let Some(pointer) = pointer else {
        return true;
    };
    let on_strip = contains(strip, pointer);
    let on_deck = hide < 0.5 && deck.is_some_and(|deck| contains(deck, pointer));
    !(on_strip || on_deck)
}

/// One step of the slide toward `hidden` after `dt_s` seconds; with reduced
/// motion the Deck lands at once.
pub fn ease(hide: f32, hidden: bool, dt_s: f32, reduced: bool) -> f32 {
    let target = if hidden { 1.0 } else { 0.0 };
    let k = if reduced {
        1.0
    } else {
        1.0 - (-dt_s.max(0.0) / SLIDE_TIME_S).exp()
    };
    let next = hide + (target - hide) * k;
    if (next - target).abs() < 0.002 {
        target
    } else {
        next
    }
}

/// How far to move a Deck painted at `deck_top`/`deck_height` when it has
/// slid `hide` of the way out through its edge, with `clearance` beyond it.
pub fn slide_offset(
    hide: f32,
    deck_top: f32,
    deck_height: f32,
    viewport_height: f32,
    on_top: bool,
    clearance: f32,
) -> f32 {
    if on_top {
        -hide * (deck_top + deck_height + clearance)
    } else {
        hide * (viewport_height - deck_top + clearance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: (f32, f32) = (1920.0, 1080.0);
    const DECK: Area = (700.0, 1000.0, 520.0, 64.0);

    fn strip() -> Area {
        reveal_strip(VIEW, false, 10.0)
    }

    #[test]
    fn a_deck_that_is_not_set_to_hide_never_hides() {
        assert!(!wants_hidden(
            false,
            DeckHolds::default(),
            None,
            strip(),
            Some(DECK),
            0.0
        ));
    }

    #[test]
    fn a_hiding_deck_stays_while_the_pointer_is_on_it_or_its_edge() {
        let holds = DeckHolds::default();
        // Nowhere near: it goes.
        assert!(wants_hidden(
            true,
            holds,
            Some((100.0, 100.0)),
            strip(),
            Some(DECK),
            0.0
        ));
        assert!(wants_hidden(true, holds, None, strip(), Some(DECK), 0.0));
        // On the strip at the bottom edge: it comes back.
        assert!(!wants_hidden(
            true,
            holds,
            Some((10.0, 1075.0)),
            strip(),
            Some(DECK),
            1.0
        ));
        // Over the Deck while it is out: it stays.
        assert!(!wants_hidden(
            true,
            holds,
            Some((800.0, 1020.0)),
            strip(),
            Some(DECK),
            0.0
        ));
        // Over where it was once it has mostly gone: that does not hold it.
        assert!(wants_hidden(
            true,
            holds,
            Some((800.0, 1020.0)),
            strip(),
            Some(DECK),
            0.6
        ));
    }

    #[test]
    fn the_appstack_a_sheet_a_press_or_a_carry_keeps_the_deck_out() {
        for holds in [
            DeckHolds {
                appstack_open: true,
                ..Default::default()
            },
            DeckHolds {
                sheet_open: true,
                ..Default::default()
            },
            DeckHolds {
                carrying: true,
                ..Default::default()
            },
            DeckHolds {
                pressed: true,
                ..Default::default()
            },
        ] {
            assert!(!wants_hidden(
                true,
                holds,
                Some((100.0, 100.0)),
                strip(),
                Some(DECK),
                0.0
            ));
        }
    }

    #[test]
    fn the_strip_follows_the_decks_edge() {
        assert_eq!(reveal_strip(VIEW, false, 10.0), (0.0, 1070.0, 1920.0, 10.0));
        assert_eq!(reveal_strip(VIEW, true, 10.0), (0.0, 0.0, 1920.0, 10.0));
        assert_eq!(reveal_strip(VIEW, true, 0.0).3, 1.0);
        // DECK-FORM-01D: a side Deck comes back from its side.
        assert_eq!(
            reveal_strip_side(VIEW, true, 10.0),
            (0.0, 0.0, 10.0, 1080.0)
        );
        assert_eq!(
            reveal_strip_side(VIEW, false, 10.0),
            (1910.0, 0.0, 10.0, 1080.0)
        );
    }

    #[test]
    fn the_deck_slides_toward_its_target_and_lands() {
        let mut hide = 0.0;
        let mut steps = 0;
        while hide < 1.0 {
            let next = ease(hide, true, 1.0 / 60.0, false);
            assert!(next > hide);
            hide = next;
            steps += 1;
            assert!(steps < 200, "never lands");
        }
        assert_eq!(hide, 1.0);
        assert_eq!(
            ease(0.7, false, 1.0 / 60.0, true),
            0.0,
            "reduced motion lands at once"
        );
        assert_eq!(ease(1.0, true, 1.0 / 60.0, false), 1.0);
    }

    #[test]
    fn a_hidden_deck_is_moved_wholly_past_its_edge() {
        // Bottom Deck: fully hidden, its top passes below the output.
        let dy = slide_offset(1.0, 1000.0, 64.0, 1080.0, false, 4.0);
        assert!(1000.0 + dy >= 1080.0);
        // Top Deck: fully hidden, its bottom passes above the output.
        let dy = slide_offset(1.0, 16.0, 64.0, 1080.0, true, 4.0);
        assert!(16.0 + 64.0 + dy <= 0.0);
        assert_eq!(slide_offset(0.0, 1000.0, 64.0, 1080.0, false, 4.0), 0.0);
    }
}
