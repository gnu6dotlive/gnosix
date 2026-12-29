//! APPSTACK-UX-02 / SETTINGS-UX-01: the rail of the Deck's panel.
//!
//! Both contents of the panel (the AppStack's categories, Settings'
//! categories) show a vertical list of entries beside their main area
//! (operator decisions of 2026-11-12, variant B for each). This is that
//! list's geometry, and nothing of either content: entries stand one under
//! the other in a view, a rail longer than its view scrolls, and a point is
//! on an entry only inside the view. Each entry has its own height (Settings'
//! two-line labels are taller than the AppStack's).
//!
//! Pure: no painting, no text measuring (the caller measures its labels).

use blobin_ui_core::layout::Rect;

/// An entry's height (one line).
pub const ENTRY: f32 = 36.0;
/// Between two entries.
pub const ENTRY_GAP: f32 = 2.0;
/// The label's inset from the entry's sides.
pub const INSET: f32 = 12.0;
/// An entry's corner radius.
pub const RADIUS: f32 = 10.0;

/// ADR-001 (Advanced › Matière › Arrondi): the corner radius of the shell's
/// rail entries and module tiles in force (`RADIUS` unless the shell's
/// surfaces made it a preference).
pub fn radius() -> f32 {
    #[cfg(feature = "component-lab")]
    {
        radius_for(&crate::surface_prefs::current())
    }
    #[cfg(not(feature = "component-lab"))]
    {
        RADIUS
    }
}

/// The same curvature authority for an explicit preference set: one value
/// read by the rail, the menu, the edit overlay and every product control
/// (`ProductRadius::control_for`). No surface keeps a second radius constant.
#[cfg(feature = "component-lab")]
pub fn radius_for(prefs: &crate::surface_prefs::SurfacePrefs) -> f32 {
    prefs.shape.round_px as f32
}
/// The label's size and line height.
pub const LABEL_PX: f32 = 13.0;
pub const LINE_PX: f32 = 18.0;
/// The count's slot at the entry's end (the AppStack, while searching).
pub const COUNT: f32 = 28.0;
pub const COUNT_GAP: f32 = 6.0;
/// The rail's width stays between these.
pub const MIN_WIDTH: f32 = 120.0;
pub const MAX_WIDTH: f32 = 200.0;

/// The rail's width for labels this wide, with or without a count's slot.
pub fn width(labels: &[f32], count_slot: bool) -> f32 {
    let widest = labels
        .iter()
        .copied()
        .filter(|w| w.is_finite())
        .fold(0.0_f32, f32::max);
    let count = if count_slot { COUNT + COUNT_GAP } else { 0.0 };
    (widest + 2.0 * INSET + count).clamp(MIN_WIDTH, MAX_WIDTH)
}

/// The height of all the entries, one under the other.
pub fn natural_height(heights: &[f32]) -> f32 {
    let sum: f32 = heights.iter().map(|h| h.max(0.0)).sum();
    sum + ENTRY_GAP * heights.len().saturating_sub(1) as f32
}

/// The entries laid out in a view, at a scroll.
#[derive(Clone, Debug, PartialEq)]
pub struct RailLayout {
    pub view: Rect,
    /// Each entry's rect at the scroll (it may lie outside the view).
    pub rows: Vec<Rect>,
    pub natural: f32,
    pub max_scroll: f32,
    pub scroll: f32,
    /// Each entry's top and height before scrolling, from the view's top.
    offsets: Vec<(f32, f32)>,
}

/// Lay entries of these heights out in `view`, scrolled by `scroll`
/// (clamped to what the rail can scroll).
pub fn lay_out(heights: &[f32], view: Rect, scroll: f32) -> RailLayout {
    let natural = natural_height(heights);
    let max_scroll = (natural - view.height.max(0.0)).max(0.0);
    let scroll = if scroll.is_finite() {
        scroll.clamp(0.0, max_scroll)
    } else {
        0.0
    };
    let mut offsets = Vec::with_capacity(heights.len());
    let mut top = 0.0_f32;
    for h in heights {
        let h = h.max(0.0);
        offsets.push((top, h));
        top += h + ENTRY_GAP;
    }
    let rows = offsets
        .iter()
        .map(|(top, h)| Rect::new(view.x, view.y + top - scroll, view.width, *h))
        .collect();
    RailLayout {
        view,
        rows,
        natural,
        max_scroll,
        scroll,
        offsets,
    }
}

impl RailLayout {
    /// The entry under a point, only inside the view.
    pub fn at(&self, x: f32, y: f32) -> Option<usize> {
        if !self.view.contains(x, y) {
            return None;
        }
        self.rows.iter().position(|r| r.contains(x, y))
    }

    /// The scroll that shows entry `index` whole, moving as little as
    /// possible from `scroll`.
    pub fn scroll_to_show(&self, index: usize, scroll: f32) -> f32 {
        let Some((top, h)) = self.offsets.get(index).copied() else {
            return scroll.clamp(0.0, self.max_scroll);
        };
        let scroll = scroll.max(top + h - self.view.height).min(top);
        scroll.clamp(0.0, self.max_scroll)
    }

    /// Whether entry `index` stands whole in the view.
    pub fn in_view(&self, index: usize) -> bool {
        self.rows.get(index).is_some_and(|r| {
            r.y >= self.view.y - 0.5 && r.y + r.height <= self.view.y + self.view.height + 0.5
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_stand_one_under_the_other() {
        let view = Rect::new(10.0, 20.0, 150.0, 300.0);
        let rail = lay_out(&[ENTRY; 3], view, 0.0);
        for (i, r) in rail.rows.iter().enumerate() {
            assert_eq!(*r, Rect::new(10.0, 20.0 + 38.0 * i as f32, 150.0, 36.0));
        }
        assert_eq!((rail.natural, rail.scroll), (112.0, 0.0));
        let tall = lay_out(&[ENTRY, 52.0, ENTRY], view, 0.0);
        assert_eq!(tall.rows[2].y, 20.0 + 38.0 + 52.0 + 2.0);
    }

    #[test]
    fn the_width_follows_the_widest_label_within_bounds() {
        assert_eq!(width(&[30.0, 60.0, 94.0], true), 152.0);
        assert_eq!(width(&[10.0], true), 120.0);
        assert_eq!(width(&[400.0], true), 200.0);
        assert_eq!(width(&[], true), 120.0);
        assert_eq!(width(&[94.0], false), 120.0);
        assert_eq!(width(&[180.0], false), 200.0);
    }

    #[test]
    fn a_rail_longer_than_its_view_scrolls_and_shows_what_it_must() {
        let view = Rect::new(0.0, 0.0, 150.0, 150.0);
        let rail = lay_out(&[ENTRY; 10], view, 0.0);
        assert_eq!((rail.natural, rail.max_scroll), (378.0, 228.0));
        assert_eq!(rail.scroll_to_show(9, 0.0), 228.0);
        assert_eq!(rail.scroll_to_show(0, 228.0), 0.0);
        assert_eq!(lay_out(&[ENTRY; 10], view, 999.0).scroll, 228.0);
        assert_eq!(lay_out(&[ENTRY; 10], view, -5.0).scroll, 0.0);
    }

    #[test]
    fn only_entries_in_the_view_are_hit() {
        let view = Rect::new(0.0, 0.0, 150.0, 100.0);
        let rail = lay_out(&[ENTRY; 5], view, 0.0);
        assert_eq!(rail.at(10.0, 2.0 * 38.0 + 10.0), Some(2));
        assert_eq!(rail.at(10.0, 37.0), None, "a gap");
        assert_eq!(rail.at(10.0, 4.0 * 38.0 + 10.0), None, "out of the view");
        assert_eq!(rail.at(200.0, 10.0), None, "beside the rail");
        assert!(rail.in_view(0) && !rail.in_view(4));
    }

    #[test]
    fn forty_entries_stay_bounded() {
        let view = Rect::new(0.0, 0.0, 150.0, 300.0);
        let rail = lay_out(&[ENTRY; 40], view, 0.0);
        assert!(rail.max_scroll.is_finite() && rail.max_scroll > 0.0);
        for pair in rail.rows.windows(2) {
            assert!(pair.iter().all(|r| r.y.is_finite()));
            assert_eq!(pair[1].y, pair[0].y + pair[0].height + ENTRY_GAP);
        }
    }
}
