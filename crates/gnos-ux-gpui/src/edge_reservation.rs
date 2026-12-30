//! FRAME-01: the frame kept clear of windows, on every edge.
//!
//! A layer surface reserves space (its exclusive zone) on one edge only, and
//! the scene is one full-output surface, so it could reserve the Bar's edge
//! and nothing else: windows reached under the frame on the three other
//! edges, and their focus border was drawn inside it. Each output now has
//! four transparent layer surfaces, one per edge, a pixel thick and taking no
//! input, whose only job is that edge's exclusive zone. The scene itself
//! extends over them (exclusive zone -1).
//!
//! Receipt: `GNOS_UX_EDGE_RESERVATION output=… top=… right=… bottom=… left=…`.

use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Context, DisplayId, IntoElement, Render, Window, div,
    point, px, size,
};

pub const EDGE_NAMESPACE: &str = "gnosix-edge";

/// The four edges, in the order the zones are given: top, right, bottom,
/// left.
const EDGES: [gpui::layer_shell::Anchor; 4] = [
    gpui::layer_shell::Anchor::TOP,
    gpui::layer_shell::Anchor::RIGHT,
    gpui::layer_shell::Anchor::BOTTOM,
    gpui::layer_shell::Anchor::LEFT,
];

struct EdgeSurface;

impl Render for EdgeSurface {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Nothing to see and nothing to touch: the edge of the output stays
        // the scene's (and the Bar's hover sensing reaches it).
        window.set_input_region(Some(&[]));
        div()
    }
}

/// One output's four edge surfaces and the zones last applied to them.
pub struct EdgeReservation {
    windows: [AnyWindowHandle; 4],
    applied: Option<[i32; 4]>,
}

impl EdgeReservation {
    /// Open the four surfaces on `display_id`, reserving nothing yet.
    pub fn open(cx: &mut App, display_id: Option<DisplayId>) -> Option<Self> {
        use gpui::layer_shell::Anchor;
        let mut windows = Vec::with_capacity(4);
        for edge in EDGES {
            let (across, thick) = if edge == Anchor::TOP || edge == Anchor::BOTTOM {
                (Anchor::LEFT | Anchor::RIGHT, size(px(0.0), px(1.0)))
            } else {
                (Anchor::TOP | Anchor::BOTTOM, size(px(1.0), px(0.0)))
            };
            let handle = cx
                .open_window(
                    gpui::WindowOptions {
                        titlebar: None,
                        window_bounds: Some(gpui::WindowBounds::Windowed(Bounds {
                            origin: point(px(0.0), px(0.0)),
                            size: thick,
                        })),
                        display_id,
                        app_id: Some(EDGE_NAMESPACE.to_owned()),
                        window_background: gpui::WindowBackgroundAppearance::Transparent,
                        focus: false,
                        kind: gpui::WindowKind::LayerShell(gpui::layer_shell::LayerShellOptions {
                            namespace: EDGE_NAMESPACE.to_owned(),
                            layer: gpui::layer_shell::Layer::Bottom,
                            anchor: edge | across,
                            exclusive_zone: Some(px(0.0)),
                            exclusive_edge: Some(edge),
                            keyboard_interactivity: gpui::layer_shell::KeyboardInteractivity::None,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    |_, cx| cx.new(|_| EdgeSurface),
                )
                .map_err(|e| eprintln!("GNOS_UX_EDGE_RESERVATION open failed={e}"))
                .ok()?;
            windows.push(handle.into());
        }
        let windows: [AnyWindowHandle; 4] = windows.try_into().ok()?;
        Some(Self {
            windows,
            applied: None,
        })
    }

    /// Give the edges back: they outlive their scene unless closed with it,
    /// and their zones would stack on the next scene's.
    pub fn close(self, cx: &mut App) {
        for handle in self.windows {
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }
    }

    /// Reserve `zones` (top, right, bottom, left, in logical pixels) on the
    /// four edges. Only a change reaches the compositor.
    pub fn apply(&mut self, zones: [f32; 4], output: &str, cx: &mut App) {
        let zones = zones.map(|z| z.max(0.0).round() as i32);
        if self.applied == Some(zones) {
            return;
        }
        for (handle, zone) in self.windows.iter().zip(zones) {
            let _ = handle.update(cx, |_, window, _| {
                window.set_exclusive_zone(px(zone as f32))
            });
        }
        self.applied = Some(zones);
        println!(
            "GNOS_UX_EDGE_RESERVATION output={output} top={} right={} bottom={} left={}",
            zones[0], zones[1], zones[2], zones[3]
        );
    }
}

/// The zones the scene asks of the edges: the frame's thickness (plus the
/// operator's extra space) everywhere, and the Bar's whole extent on its
/// edge while it reserves.
pub fn edge_zones(frame: f32, extra: f32, bar_edge: Option<usize>, bar_zone: f32) -> [f32; 4] {
    edge_zones_with_deck(frame, extra, bar_edge, bar_zone, None, 0.0)
}

/// The same zones, plus ADR-017's `reserve_deck`: windows leave the Deck its
/// band on the edge it stands on.
pub fn edge_zones_with_deck(
    frame: f32,
    extra: f32,
    bar_edge: Option<usize>,
    bar_zone: f32,
    deck_edge: Option<usize>,
    deck_zone: f32,
) -> [f32; 4] {
    let base = frame + extra;
    let mut zones = [base; 4];
    if let Some(i) = bar_edge {
        zones[i] = zones[i].max(bar_zone + extra);
    }
    if let Some(i) = deck_edge {
        zones[i] = zones[i].max(deck_zone + extra);
    }
    zones
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edge_keeps_the_frame_and_the_bar_edge_its_extent() {
        assert_eq!(
            edge_zones(10.0, 0.0, Some(1), 60.0),
            [10.0, 60.0, 10.0, 10.0]
        );
        // A hidden Bar reserves nothing beyond the frame.
        assert_eq!(edge_zones(10.0, 0.0, Some(1), 0.0), [10.0; 4]);
        assert_eq!(edge_zones(10.0, 4.0, None, 0.0), [14.0; 4]);
        assert_eq!(
            edge_zones(10.0, 4.0, Some(0), 60.0),
            [64.0, 14.0, 14.0, 14.0]
        );
        // ADR-017 : un Deck qui réserve sa place tient sa bande sur son bord.
        assert_eq!(
            edge_zones_with_deck(10.0, 0.0, Some(3), 60.0, Some(2), 87.0),
            [10.0, 10.0, 87.0, 60.0]
        );
    }
}
