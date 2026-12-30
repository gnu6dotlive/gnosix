//! Shell extrusion space negotiation.
//!
//! Context menus and sheets are members of the shell, not popouts floating
//! over it: when one extrudes, it negotiates its place with the other shell
//! components already out (the Deck, the cache handle and drawer, the
//! AppStack panel, Settings, the workspace manager …). A menu that would cover
//! the Deck slides along its rail to the nearest free slot; when no free slot
//! exists it takes the placement with the least overlap, never jumping at
//! random. Pure geometry, shared by every contextual surface.

use blobin_ui_core::layout::Rect;

/// The axis along which an extrusion anchored to a rail can slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Along a left/right rail: the menu moves in y.
    Vertical,
    /// Along a top/bottom rail: the menu moves in x.
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceStrategy {
    /// The preferred place is already clear.
    Preferred,
    /// A free slot was found along the rail.
    Slide,
    /// No free slot exists; the least-overlapping place is chosen.
    MinimalOverlap,
}

/// The negotiated place and why it was chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Negotiation {
    pub rect: Rect,
    pub moved: bool,
    pub strategy: SpaceStrategy,
    pub dx: f32,
    pub dy: f32,
    pub overlap_before: f32,
    pub overlap_after: f32,
}

pub fn overlap_area(a: Rect, b: Rect) -> f32 {
    let w = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let h = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    if w > 0.0 && h > 0.0 { w * h } else { 0.0 }
}

fn inflated(rect: Rect, gap: f32) -> Rect {
    Rect::new(
        rect.x - gap,
        rect.y - gap,
        rect.width + 2.0 * gap,
        rect.height + 2.0 * gap,
    )
}

fn total_overlap(rect: Rect, obstacles: &[Rect], gap: f32) -> f32 {
    obstacles
        .iter()
        .map(|obstacle| overlap_area(rect, inflated(*obstacle, gap)))
        .sum()
}

/// Negotiate `preferred` inside `viewport` against `obstacles`, sliding along
/// `axis`. The preferred place wins if it already clears every obstacle by
/// `gap` (or has no positive overlap when `gap` is 0); otherwise the nearest
/// free slot along the axis is chosen, else the place with the least overlap
/// (ties nearest to the preferred place). The result always stays inside
/// `margin` of the viewport.
pub fn negotiate(
    preferred: Rect,
    viewport: (f32, f32),
    obstacles: &[Rect],
    axis: Axis,
    margin: f32,
    gap: f32,
) -> Negotiation {
    let clamp = |rect: Rect| -> Rect {
        let max_x = (viewport.0 - rect.width - margin).max(margin);
        let max_y = (viewport.1 - rect.height - margin).max(margin);
        Rect::new(
            rect.x.clamp(margin, max_x),
            rect.y.clamp(margin, max_y),
            rect.width,
            rect.height,
        )
    };
    let preferred = clamp(preferred);
    let overlap_before = total_overlap(preferred, obstacles, gap);
    if obstacles.is_empty() || overlap_before <= 0.01 {
        return Negotiation {
            rect: preferred,
            moved: false,
            strategy: SpaceStrategy::Preferred,
            dx: 0.0,
            dy: 0.0,
            overlap_before: 0.0,
            overlap_after: 0.0,
        };
    }
    let (coord, size, lo, hi) = match axis {
        Axis::Vertical => (
            preferred.y,
            preferred.height,
            margin,
            (viewport.1 - preferred.height - margin).max(margin),
        ),
        Axis::Horizontal => (
            preferred.x,
            preferred.width,
            margin,
            (viewport.0 - preferred.width - margin).max(margin),
        ),
    };
    let at = |value: f32| -> Rect {
        match axis {
            Axis::Vertical => Rect::new(preferred.x, value, preferred.width, preferred.height),
            Axis::Horizontal => Rect::new(value, preferred.y, preferred.width, preferred.height),
        }
    };
    // Candidate coordinates: the preferred one, the viewport edges, and the
    // exact clearance positions before/after every obstacle.
    let mut candidates: Vec<f32> = vec![lo, hi, coord];
    for obstacle in obstacles {
        let obstacle = inflated(*obstacle, gap);
        match axis {
            Axis::Vertical => {
                candidates.push(obstacle.y - size);
                candidates.push(obstacle.y + obstacle.height);
            }
            Axis::Horizontal => {
                candidates.push(obstacle.x - size);
                candidates.push(obstacle.x + obstacle.width);
            }
        }
    }
    let mut scored: Vec<(f32, f32, f32)> = Vec::new();
    for candidate in candidates {
        let value = candidate.clamp(lo, hi);
        let rect = at(value);
        let overlap = total_overlap(rect, obstacles, gap);
        scored.push((overlap, (value - coord).abs(), value));
    }
    scored.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.total_cmp(&b.1))
            .then_with(|| a.2.total_cmp(&b.2))
    });
    let (overlap_after, _, value) = scored[0];
    let rect = at(value);
    let dx = rect.x - preferred.x;
    let dy = rect.y - preferred.y;
    Negotiation {
        rect,
        moved: dx.abs() > 0.01 || dy.abs() > 0.01,
        strategy: if overlap_after <= 0.01 {
            SpaceStrategy::Slide
        } else {
            SpaceStrategy::MinimalOverlap
        },
        dx,
        dy,
        overlap_before,
        overlap_after,
    }
}

/// Fit a sheet's wanted height into the room available between its anchor
/// and the opposite shell edge: at least one row remains, and the full
/// content scrolls/clips beyond it.
pub fn fit_sheet_height(wanted: f32, available: f32, minimum: f32) -> f32 {
    if !wanted.is_finite() || wanted <= 0.0 {
        return 0.0;
    }
    if !available.is_finite() || available <= 0.0 {
        return wanted.min(minimum.max(1.0)).max(minimum.min(wanted));
    }
    wanted.min(available.max(minimum.min(wanted)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_keeps_its_anchor_when_nothing_is_in_its_way() {
        let preferred = Rect::new(60.0, 300.0, 166.0, 158.0);
        let deck = Rect::new(90.0, 900.0, 500.0, 87.0);
        let negotiation = negotiate(
            preferred,
            (916.0, 1042.0),
            &[deck],
            Axis::Vertical,
            8.0,
            8.0,
        );
        assert_eq!(negotiation.rect, preferred);
        assert!(!negotiation.moved);
        assert_eq!(negotiation.strategy, SpaceStrategy::Preferred);
    }

    #[test]
    fn a_menu_slides_along_its_rail_to_clear_the_deck() {
        let preferred = Rect::new(60.0, 800.0, 166.0, 158.0);
        let deck = Rect::new(90.0, 900.0, 500.0, 87.0);
        let negotiation = negotiate(
            preferred,
            (916.0, 1042.0),
            &[deck],
            Axis::Vertical,
            8.0,
            8.0,
        );
        assert!(negotiation.moved);
        assert_eq!(negotiation.strategy, SpaceStrategy::Slide);
        assert_eq!(negotiation.overlap_after, 0.0);
        assert!(negotiation.overlap_before > 0.0);
        // The nearest free slot is just above the Deck, keeping the 8 px gap.
        assert!((negotiation.rect.y - (900.0 - 158.0 - 8.0)).abs() < 0.01);
        assert_eq!(negotiation.rect.x, preferred.x);
        assert!(negotiation.dy < 0.0);
    }

    #[test]
    fn a_top_bar_menu_slides_sideways_around_a_tall_panel() {
        let preferred = Rect::new(300.0, 60.0, 166.0, 158.0);
        let panel = Rect::new(240.0, 60.0, 300.0, 500.0);
        let negotiation = negotiate(
            preferred,
            (1280.0, 800.0),
            &[panel],
            Axis::Horizontal,
            8.0,
            8.0,
        );
        assert_eq!(negotiation.strategy, SpaceStrategy::Slide);
        assert_eq!(negotiation.overlap_after, 0.0);
        assert!(
            negotiation.rect.x >= panel.x + panel.width + 8.0 - 0.01
                || negotiation.rect.x + negotiation.rect.width <= panel.x - 8.0 + 0.01
        );
        assert_eq!(negotiation.rect.y, preferred.y);
        assert!(negotiation.rect.x >= 8.0 && negotiation.rect.x + negotiation.rect.width <= 1272.0);
    }

    #[test]
    fn without_a_free_slot_the_menu_takes_the_least_overlapping_place() {
        let preferred = Rect::new(60.0, 300.0, 166.0, 158.0);
        let wall_a = Rect::new(40.0, 0.0, 300.0, 400.0);
        let wall_b = Rect::new(40.0, 450.0, 300.0, 400.0);
        let negotiation = negotiate(
            preferred,
            (400.0, 900.0),
            &[wall_a, wall_b],
            Axis::Vertical,
            8.0,
            0.0,
        );
        assert_eq!(negotiation.strategy, SpaceStrategy::MinimalOverlap);
        assert!(negotiation.overlap_after > 0.0);
        assert!(negotiation.overlap_after <= negotiation.overlap_before);
        // No placement clears both walls: the chosen place never overlaps
        // more than the preferred one and stays inside the viewport.
        assert!(negotiation.rect.y >= 8.0);
    }

    #[test]
    fn the_result_always_stays_inside_the_viewport_margin() {
        let preferred = Rect::new(-40.0, 1000.0, 166.0, 158.0);
        let deck = Rect::new(90.0, 950.0, 500.0, 87.0);
        let negotiation = negotiate(
            preferred,
            (916.0, 1042.0),
            &[deck],
            Axis::Vertical,
            8.0,
            8.0,
        );
        assert!(negotiation.rect.x >= 8.0);
        assert!(negotiation.rect.y >= 8.0);
        assert!(negotiation.rect.y + negotiation.rect.height <= 1034.0 + 0.01);
    }

    #[test]
    fn a_sheet_fits_the_room_between_its_anchor_and_the_shell_edge() {
        assert_eq!(fit_sheet_height(124.0, 600.0, 64.0), 124.0);
        assert_eq!(fit_sheet_height(500.0, 240.0, 64.0), 240.0);
        // Never less than one row even on an impossible output.
        assert_eq!(fit_sheet_height(500.0, 20.0, 64.0), 64.0);
        assert_eq!(fit_sheet_height(40.0, 20.0, 64.0), 40.0);
        assert_eq!(fit_sheet_height(0.0, 100.0, 64.0), 0.0);
    }
}
