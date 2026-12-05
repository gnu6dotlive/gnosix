//! DICTATION-UX-02: where the dictation bubble stands.
//!
//! Operator choices (2026-11-24, mock-ups `mockups/dictation-ux-02.html`):
//! the default form is the **companion**, which follows the pointer with a
//! slight delay; the **anchored** form offers two places, **on the
//! microphone card** and **in a corner of the screen**; the bubble is shown
//! on **the pointer's screen**.
//!
//! The rules every form keeps: one screen at a time; never outside the room
//! the shell leaves free; it opens toward the inside of the screen (under a
//! Deck at the top it grows downwards); it takes no click.
//!
//! Pure: from the choice, the pointer and the Deck, an anchor; the scene
//! paints the bubble from it and moves it on its springs.

/// The operator's choice (Settings › Dictée), stored as an index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleForm {
    /// Beside the pointer, following it with a slight delay.
    #[default]
    Companion,
    /// Out of the microphone's card in the Deck, toward the screen.
    OnCard,
    /// In the screen's corner away from the Deck, on the right.
    Corner,
}

impl BubbleForm {
    /// The labels of Settings, in index order.
    pub const CHOICES: &'static [&'static str] = &[
        "Companion, follows the pointer", // i18n
        "On the microphone card",         // i18n
        "Screen corner",                  // i18n
    ];

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::OnCard,
            2 => Self::Corner,
            _ => Self::Companion,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Companion => "companion",
            Self::OnCard => "card",
            Self::Corner => "corner",
        }
    }
}

/// Space kept between the bubble and what it stands beside (the pointer's
/// tip, the card, the screen's free edge).
pub const BUBBLE_GAP: f32 = 12.0;

/// What one screen's scene knows when it places the bubble.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BubbleInput {
    pub form: BubbleForm,
    /// The room the shell leaves free on this screen: left, top, right,
    /// bottom edges, in this screen's coordinates.
    pub free: (f32, f32, f32, f32),
    /// The pointer on this screen, if it is on this screen now.
    pub pointer: Option<(f32, f32)>,
    /// Whether the dictation started with the pointer on this screen. An
    /// anchored bubble stays where it opened; the companion goes with the
    /// pointer.
    pub started_here: bool,
    /// The microphone's card in this screen's Deck, if it is pinned there.
    pub card: Option<(f32, f32, f32, f32)>,
    /// Whether the Deck stands at the top of this screen.
    pub deck_on_top: bool,
    /// DECK-FORM-01D: the Deck stands on a side edge of this screen,
    /// `Some(true)` on the left, `Some(false)` on the right.
    pub deck_beside: Option<bool>,
    /// The bubble's size at its current content.
    pub size: (f32, f32),
    /// Distance from the pointer's tip (companion).
    pub pointer_gap: f32,
    /// The companion's sides last frame (right of the tip, below it), kept
    /// while they still fit: without it the bubble swapped sides each time
    /// the text grew a line or the pointer crossed the threshold
    /// (consigne 18: `grows=up`, `down`, `up` within one dictation).
    pub sides: Option<(bool, bool)>,
}

/// Where the bubble stands: its top-left corner, and the side it grows
/// from (its content grows away from the edge it hangs from).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BubbleAnchor {
    pub x: f32,
    pub y: f32,
    /// True when it hangs from its top edge and grows downwards.
    pub grows_down: bool,
    /// The companion stands right of the pointer (anchored forms: true).
    pub right_of_pointer: bool,
}

/// The anchor on this screen, or `None` when the bubble is not on this
/// screen. An anchored bubble whose microphone card is not in this screen's
/// Deck (unpinned, or the Deck hidden) stands in the corner instead.
pub fn place(input: BubbleInput) -> Option<BubbleAnchor> {
    let (left, top, right, bottom) = input.free;
    let (w, h) = input.size;
    let clamp_x = |x: f32| x.min(right - BUBBLE_GAP - w).max(left + BUBBLE_GAP);
    let clamp_y = |y: f32| y.min(bottom - BUBBLE_GAP - h).max(top + BUBBLE_GAP);
    let corner = || {
        if let Some(deck_left) = input.deck_beside {
            // Beside a Deck on a side edge: the top corner away from it.
            let x = if deck_left {
                right - BUBBLE_GAP - w
            } else {
                left + BUBBLE_GAP
            };
            return BubbleAnchor {
                x: clamp_x(x),
                y: clamp_y(top + BUBBLE_GAP),
                grows_down: true,
                right_of_pointer: true,
            };
        }
        let x = right - BUBBLE_GAP - w;
        if input.deck_on_top {
            BubbleAnchor {
                x: clamp_x(x),
                y: clamp_y(bottom - BUBBLE_GAP - h),
                grows_down: false,
                right_of_pointer: true,
            }
        } else {
            BubbleAnchor {
                x: clamp_x(x),
                y: clamp_y(top + BUBBLE_GAP),
                grows_down: true,
                right_of_pointer: true,
            }
        }
    };
    match input.form {
        BubbleForm::Companion => {
            let (px, py) = input.pointer?;
            let gap = input.pointer_gap;
            // Below and right of the tip by default; a side that does not
            // fit gives way to the other; a side already taken is kept
            // while it fits.
            let fits_right = px + gap + w <= right - BUBBLE_GAP;
            let fits_left = px - gap - w >= left + BUBBLE_GAP;
            let fits_below = py + gap + h <= bottom - BUBBLE_GAP;
            let fits_above = py - gap - h >= top + BUBBLE_GAP;
            let (was_right, was_below) = input.sides.unwrap_or((true, true));
            let on_right = if was_right {
                fits_right || !fits_left
            } else {
                !fits_left && fits_right
            };
            let below = if was_below {
                fits_below || !fits_above
            } else {
                !fits_above && fits_below
            };
            let x = if on_right { px + gap } else { px - gap - w };
            let y = if below { py + gap } else { py - gap - h };
            Some(BubbleAnchor {
                x: clamp_x(x),
                y: clamp_y(y),
                grows_down: below,
                right_of_pointer: on_right,
            })
        }
        BubbleForm::OnCard | BubbleForm::Corner if !input.started_here => None,
        BubbleForm::OnCard => {
            let Some((cx, cy, cw, ch)) = input.card else {
                return Some(corner());
            };
            if let Some(deck_left) = input.deck_beside {
                // Beside a Deck on a side edge: next to the card, toward
                // the screen, level with its top and growing downwards.
                let x = if deck_left {
                    cx + cw + BUBBLE_GAP
                } else {
                    cx - BUBBLE_GAP - w
                };
                return Some(BubbleAnchor {
                    x: clamp_x(x),
                    y: clamp_y(cy),
                    grows_down: true,
                    right_of_pointer: true,
                });
            }
            let x = clamp_x(cx + cw / 2.0 - w / 2.0);
            Some(if input.deck_on_top {
                BubbleAnchor {
                    x,
                    y: (cy + ch + BUBBLE_GAP).max(top + BUBBLE_GAP),
                    grows_down: true,
                    right_of_pointer: true,
                }
            } else {
                BubbleAnchor {
                    x,
                    y: (cy - BUBBLE_GAP - h).min(bottom - BUBBLE_GAP - h),
                    grows_down: false,
                    right_of_pointer: true,
                }
            })
        }
        BubbleForm::Corner => Some(corner()),
    }
}

// DICTATION-UX-03 (operator review, 2026-11-24): the bubble's execution.

/// The horizontal inset of content in a rounded surface: the dot and the
/// timer sat against the pill's rounded ends (12 px inside a 32 px radius).
/// Concentric rule (an inner element's radius is the outer radius minus the
/// inset): five eighths of the effective radius, at least 16 px — 20 px for
/// the 64 px pill.
pub fn content_inset(radius: f32, height: f32) -> f32 {
    let effective = radius.min(height / 2.0).max(0.0);
    (effective * 0.625).max(16.0)
}

/// The typewriter's slowest pace, and how soon it catches up on what is
/// waiting: Handy publishes about once a second, and a spring toward each
/// new length started fast and ended slow — the text came in jerks. A
/// steady pace that speeds up with the backlog keeps it flowing.
pub const TYPE_MIN_CPS: f32 = 45.0;
pub const TYPE_CATCH_UP_S: f32 = 0.35;

/// The characters shown after `dt` seconds, toward `target`. A shorter
/// target (Handy replacing its text) is shown at once; so is everything
/// under reduced motion.
pub fn typewriter_step(shown: f32, target: f32, dt: f32, instant: bool) -> f32 {
    if instant || !shown.is_finite() || target <= shown {
        return target;
    }
    let backlog = target - shown;
    let rate = TYPE_MIN_CPS.max(backlog / TYPE_CATCH_UP_S);
    (shown + rate * dt.max(0.0)).min(target)
}

/// The listening dot's breath: one cycle every 1.4 s between full and 55 %
/// opacity; steady under reduced motion.
pub const PULSE_PERIOD_S: f32 = 1.4;

pub fn pulse(seconds: f32, reduced: bool) -> f32 {
    if reduced || !seconds.is_finite() {
        return 1.0;
    }
    let phase = (seconds / PULSE_PERIOD_S).fract();
    let wave = 0.5 + 0.5 * (std::f32::consts::TAU * phase).cos();
    0.55 + 0.45 * wave
}

/// Sequenced entry and exit: each part of the bubble appears over its own
/// span of the surface's opening, after the surface itself — the header,
/// then the timer, then the text — and leaves in the reverse order as the
/// surface closes. Returns the part's opacity.
pub fn stagger(openness: f32, start: f32, span: f32) -> f32 {
    if span <= 0.0 {
        return if openness >= start { 1.0 } else { 0.0 };
    }
    ((openness - start) / span).clamp(0.0, 1.0)
}

/// The parts' spans of the opening: the header, the timer, the text.
pub const HEADER_SPAN: (f32, f32) = (0.15, 0.5);
pub const TIMER_SPAN: (f32, f32) = (0.3, 0.5);
pub const TEXT_SPAN: (f32, f32) = (0.45, 0.55);

/// How many of the last characters shown are still fading in.
pub const FADING_TAIL: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;

    /// DP-2 as the operator has it: 1080×1920, Deck at the bottom.
    fn input(form: BubbleForm) -> BubbleInput {
        BubbleInput {
            form,
            free: (0.0, 0.0, 1080.0, 1830.0),
            pointer: Some((400.0, 600.0)),
            started_here: true,
            card: Some((604.0, 1852.0, 48.0, 48.0)),
            deck_on_top: false,
            deck_beside: None,
            size: (320.0, 90.0),
            pointer_gap: 20.0,
            sides: None,
        }
    }

    fn inside(a: BubbleAnchor, i: BubbleInput) -> bool {
        let (l, t, r, b) = i.free;
        a.x >= l && a.y >= t && a.x + i.size.0 <= r && a.y + i.size.1 <= b
    }

    #[test]
    fn the_companion_stands_beside_the_tip_and_goes_round_the_edges() {
        let i = input(BubbleForm::Companion);
        let a = place(i).unwrap();
        assert_eq!((a.x, a.y, a.grows_down), (420.0, 620.0, true));
        // Near the right edge it passes to the left of the tip.
        let i = BubbleInput {
            pointer: Some((1000.0, 600.0)),
            ..input(BubbleForm::Companion)
        };
        let a = place(i).unwrap();
        assert_eq!(a.x, 1000.0 - 20.0 - 320.0);
        // Near the bottom it goes above, and grows upwards.
        let i = BubbleInput {
            pointer: Some((400.0, 1800.0)),
            ..input(BubbleForm::Companion)
        };
        let a = place(i).unwrap();
        assert_eq!((a.y, a.grows_down), (1800.0 - 20.0 - 90.0, false));
        assert!(inside(a, i));
    }

    #[test]
    fn a_bubble_is_only_on_the_pointers_screen() {
        // The companion goes with the pointer.
        let away = BubbleInput {
            pointer: None,
            ..input(BubbleForm::Companion)
        };
        assert!(place(away).is_none());
        // An anchored bubble stays on the screen where the dictation began,
        // even when the pointer leaves it.
        let anchored = BubbleInput {
            pointer: None,
            ..input(BubbleForm::OnCard)
        };
        assert!(place(anchored).is_some());
        let elsewhere = BubbleInput {
            started_here: false,
            ..input(BubbleForm::Corner)
        };
        assert!(place(elsewhere).is_none());
    }

    #[test]
    fn on_the_card_it_opens_toward_the_screen() {
        // Deck at the bottom: centred on the card, above it and clear of
        // the Deck's band (the free room ends at 1830), growing upwards.
        let i = input(BubbleForm::OnCard);
        let a = place(i).unwrap();
        assert_eq!(
            (a.x, a.y, a.grows_down),
            (468.0, 1830.0 - 12.0 - 90.0, false)
        );
        // Deck at the top (the LG): below the card, growing downwards —
        // never off the screen's top (consigne 11).
        let i = BubbleInput {
            free: (0.0, 90.0, 2560.0, 1440.0),
            card: Some((1300.0, 20.0, 48.0, 48.0)),
            deck_on_top: true,
            ..input(BubbleForm::OnCard)
        };
        let a = place(i).unwrap();
        assert!(a.grows_down);
        assert!(a.y >= 90.0 + BUBBLE_GAP);
        assert!(inside(a, i));
    }

    #[test]
    fn without_its_card_an_anchored_bubble_takes_the_corner() {
        let i = BubbleInput {
            card: None,
            ..input(BubbleForm::OnCard)
        };
        assert_eq!(place(i), place(input(BubbleForm::Corner)));
        let a = place(input(BubbleForm::Corner)).unwrap();
        assert_eq!(
            (a.x, a.y, a.grows_down),
            (1080.0 - 12.0 - 320.0, 12.0, true)
        );
        // Away from a Deck at the top: the bottom corner.
        let i = BubbleInput {
            deck_on_top: true,
            ..input(BubbleForm::Corner)
        };
        let a = place(i).unwrap();
        assert_eq!((a.y, a.grows_down), (1830.0 - 12.0 - 90.0, false));
    }

    #[test]
    fn the_stored_choice_reads_back() {
        for (i, form) in [
            BubbleForm::Companion,
            BubbleForm::OnCard,
            BubbleForm::Corner,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(BubbleForm::from_index(i as u32), form);
        }
        assert_eq!(BubbleForm::from_index(99), BubbleForm::Companion);
        assert_eq!(BubbleForm::CHOICES.len(), 3);
    }

    #[test]
    fn the_companion_keeps_its_side_while_it_fits() {
        // Pointer low on the screen: below it does not fit, above it does.
        let low = BubbleInput {
            pointer: Some((400.0, 1760.0)),
            ..input(BubbleForm::Companion)
        };
        let a = place(low).unwrap();
        assert!(!a.grows_down);
        // Once above, it stays above even where below would fit again.
        let mid = BubbleInput {
            pointer: Some((400.0, 900.0)),
            sides: Some((a.right_of_pointer, a.grows_down)),
            ..input(BubbleForm::Companion)
        };
        assert!(!place(mid).unwrap().grows_down);
        // Without a remembered side, the default is below.
        let fresh = BubbleInput {
            pointer: Some((400.0, 900.0)),
            ..input(BubbleForm::Companion)
        };
        assert!(place(fresh).unwrap().grows_down);
        // Near the top, above no longer fits: it goes back below.
        let high = BubbleInput {
            pointer: Some((400.0, 60.0)),
            sides: Some((true, false)),
            ..input(BubbleForm::Companion)
        };
        assert!(place(high).unwrap().grows_down);
    }

    #[test]
    fn content_stands_clear_of_the_rounded_ends() {
        // The operator's bubble: 64 px tall, ends fully round.
        assert_eq!(content_inset(32.0, 64.0), 20.0);
        // A radius larger than half the height is half the height.
        assert_eq!(content_inset(80.0, 64.0), 20.0);
        // A small radius keeps a 16 px floor.
        assert_eq!(content_inset(8.0, 64.0), 16.0);
    }

    #[test]
    fn the_typewriter_flows_and_catches_up_without_stalling() {
        // A small backlog runs at the steady pace.
        let shown = typewriter_step(0.0, 10.0, 0.1, false);
        assert!((shown - 4.5).abs() < 1e-4);
        // A large backlog is caught up in about TYPE_CATCH_UP_S.
        let mut shown = 0.0;
        let mut t = 0.0;
        while shown < 200.0 {
            shown = typewriter_step(shown, 200.0, 1.0 / 144.0, false);
            t += 1.0 / 144.0;
            assert!(t < 2.0, "never stalls");
        }
        assert!(t < 1.5, "caught up in {t}s");
        // Never past the target; a shorter target is taken at once.
        assert_eq!(typewriter_step(9.9, 10.0, 1.0, false), 10.0);
        assert_eq!(typewriter_step(50.0, 7.0, 0.01, false), 7.0);
        assert_eq!(typewriter_step(0.0, 120.0, 0.0, true), 120.0);
    }

    #[test]
    fn the_dot_breathes_and_holds_still_under_reduced_motion() {
        assert!((pulse(0.0, false) - 1.0).abs() < 1e-5);
        assert!((pulse(PULSE_PERIOD_S / 2.0, false) - 0.55).abs() < 1e-4);
        for i in 0..100 {
            let v = pulse(i as f32 * 0.037, false);
            assert!((0.55 - 1e-4..=1.0 + 1e-4).contains(&v));
        }
        assert_eq!(pulse(0.7, true), 1.0);
    }

    #[test]
    fn the_parts_enter_in_order_and_leave_in_reverse() {
        let at = |o: f32| {
            (
                stagger(o, HEADER_SPAN.0, HEADER_SPAN.1),
                stagger(o, TIMER_SPAN.0, TIMER_SPAN.1),
                stagger(o, TEXT_SPAN.0, TEXT_SPAN.1),
            )
        };
        // Closed: nothing; open: everything.
        assert_eq!(at(0.0), (0.0, 0.0, 0.0));
        assert_eq!(at(1.0), (1.0, 1.0, 1.0));
        // Opening, each part is ahead of the next; closing retraces the
        // same values, so the text leaves first and the header last.
        for o in [0.2_f32, 0.4, 0.6, 0.8] {
            let (h, m, x) = at(o);
            assert!(h >= m && m >= x, "at {o}: {h} {m} {x}");
        }
        assert!(at(0.3).0 > 0.0 && at(0.3).2 == 0.0);
    }

    #[test]
    fn beside_a_deck_on_a_side_edge_it_stands_toward_the_screen() {
        // A Deck on the left edge, the microphone's card at its top.
        let left = BubbleInput {
            free: (0.0, 0.0, 1920.0, 1080.0),
            card: Some((16.0, 300.0, 48.0, 48.0)),
            deck_beside: Some(true),
            ..input(BubbleForm::OnCard)
        };
        let a = place(left).unwrap();
        assert_eq!((a.x, a.y, a.grows_down), (16.0 + 48.0 + 12.0, 300.0, true));
        assert!(inside(a, left));
        // On the right edge it stands left of the card.
        let right = BubbleInput {
            card: Some((1856.0, 300.0, 48.0, 48.0)),
            deck_beside: Some(false),
            ..left
        };
        let a = place(right).unwrap();
        assert_eq!(a.x, 1856.0 - 12.0 - 320.0);
        // The corner is the top one away from the Deck.
        let corner = |deck_left| {
            place(BubbleInput {
                card: None,
                deck_beside: Some(deck_left),
                ..left
            })
            .unwrap()
        };
        assert_eq!(
            (corner(true).x, corner(true).y),
            (1920.0 - 12.0 - 320.0, 12.0)
        );
        assert_eq!((corner(false).x, corner(false).y), (12.0, 12.0));
        // The companion does not care where the Deck is.
        let companion = BubbleInput {
            form: BubbleForm::Companion,
            ..left
        };
        assert_eq!(
            place(companion),
            place(BubbleInput {
                deck_beside: None,
                ..companion
            })
        );
    }
}
