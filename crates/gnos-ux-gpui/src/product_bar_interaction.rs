use crate::product_preferences::EffectiveProductPreferences;
use gnos_ux_surface::{
    envelope::SurfaceEdge,
    grammar::{GeometryRect, Point2, ResolvedBarPlacement, SurfaceViewport},
    pointer_regions::project_resolved_bar_pointer_regions,
    scene::{SceneFrame, SceneReservationIntent},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarRevealMode {
    AlwaysVisible,
    HoverReveal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarInteractionPolicy {
    mode: BarRevealMode,
    /// BAR-03A: whether a Bar shown on hover reserves its space while out.
    reveal_reserves: bool,
}

impl BarInteractionPolicy {
    pub const fn always_visible() -> Self {
        Self {
            mode: BarRevealMode::AlwaysVisible,
            reveal_reserves: false,
        }
    }

    /// A Bar shown on hover; by default it overlays the windows when it comes
    /// out, so nothing moves under the pointer.
    pub const fn hover_reveal() -> Self {
        Self {
            mode: BarRevealMode::HoverReveal,
            reveal_reserves: false,
        }
    }

    /// The same policy, with a Bar shown on hover reserving its space (or not)
    /// while it is out.
    pub const fn reserving_when_shown(self, reveal_reserves: bool) -> Self {
        Self {
            reveal_reserves,
            ..self
        }
    }

    pub fn from_preferences(preferences: &EffectiveProductPreferences) -> Self {
        let overrides = &preferences.bar_overrides;
        if overrides.persistent == Some(false) && overrides.show_on_hover == Some(true) {
            Self::hover_reveal().reserving_when_shown(overrides.reveal_reserves == Some(true))
        } else {
            Self::always_visible()
        }
    }

    /// The policy a scene may act on (BAR-03B). Until the profile's first read
    /// has settled, the scene does not know whether its Bar is persistent: it
    /// holds the Bar like one shown on hover (hidden, reserving nothing), so a
    /// Bar that turns out to be shown on hover never pushes the windows aside
    /// for the few frames the read takes.
    pub fn settled(preferences: &EffectiveProductPreferences, profile_settled: bool) -> Self {
        if profile_settled {
            Self::from_preferences(preferences)
        } else {
            Self::hover_reveal()
        }
    }

    pub const fn mode(self) -> BarRevealMode {
        self.mode
    }

    /// Whether the Bar reserves its space in `state`: a persistent Bar always,
    /// a hidden one never, and one shown on hover only when the operator chose
    /// it (BAR-03A).
    pub const fn reserves(self, state: BarRevealState) -> bool {
        state.is_visible()
            && match self.mode {
                BarRevealMode::AlwaysVisible => true,
                BarRevealMode::HoverReveal => self.reveal_reserves,
            }
    }

    pub const fn initial_state(self) -> BarRevealState {
        match self.mode {
            BarRevealMode::AlwaysVisible => BarRevealState::Visible,
            BarRevealMode::HoverReveal => BarRevealState::Hidden,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarRevealState {
    Hidden,
    Visible,
}

impl BarRevealState {
    pub const fn is_visible(self) -> bool {
        matches!(self, Self::Visible)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarPointerZone {
    Outside,
    Reveal,
    Surface,
}

pub const fn next_state(
    policy: BarInteractionPolicy,
    current: BarRevealState,
    pointer_zone: BarPointerZone,
    panel_open: bool,
) -> BarRevealState {
    match policy.mode {
        BarRevealMode::AlwaysVisible => BarRevealState::Visible,
        BarRevealMode::HoverReveal => {
            if panel_open
                || matches!(pointer_zone, BarPointerZone::Reveal)
                || (current.is_visible() && matches!(pointer_zone, BarPointerZone::Surface))
            {
                BarRevealState::Visible
            } else {
                BarRevealState::Hidden
            }
        }
    }
}

/// The strip along the screen edge that reveals a hidden Bar whose body touches
/// that edge. Hyprland keeps a 10 px outer gap there while nothing is reserved,
/// so 8 px stays clear of the windows.
pub const EDGE_TOUCHING_REVEAL_STRIP: f32 = 8.0;

/// What reveals the Bar while it is hidden.
///
/// The grammar gives a sensing region only for the gap between an inset body
/// and its edge: a body touching its edge is meant to be its own input. A
/// hidden body is not input, though, so such a Bar (the native rail) would
/// never come back. For it, the reveal is the body's own strip along the edge.
pub fn hidden_reveal_region(
    viewport: SurfaceViewport,
    placement: ResolvedBarPlacement,
) -> Option<GeometryRect> {
    if let Some(sensing) = placement.sensing_region() {
        return Some(sensing);
    }
    let body = placement.allocation();
    let strip = EDGE_TOUCHING_REVEAL_STRIP;
    let (left, top, right, bottom) = match placement.edge() {
        SurfaceEdge::Left if body.left() <= 0.0 => {
            (0.0, body.top(), strip.min(body.right()), body.bottom())
        }
        SurfaceEdge::Right if body.right() >= viewport.width => (
            (viewport.width - strip).max(body.left()),
            body.top(),
            viewport.width,
            body.bottom(),
        ),
        SurfaceEdge::Top if body.top() <= 0.0 => {
            (body.left(), 0.0, body.right(), strip.min(body.bottom()))
        }
        SurfaceEdge::Bottom if body.bottom() >= viewport.height => (
            body.left(),
            (viewport.height - strip).max(body.top()),
            body.right(),
            viewport.height,
        ),
        _ => return None,
    };
    GeometryRect::try_new(left, top, right, bottom, 0.0)
        .ok()
        .filter(|rect| rect.width() > 0.0 && rect.height() > 0.0)
}

pub fn pointer_zone(
    viewport: SurfaceViewport,
    placement: ResolvedBarPlacement,
    painted_state: BarRevealState,
    pointer: Point2,
) -> BarPointerZone {
    // The retained semantic allocation is not input while its Bar is unpainted.
    // Other surfaces (notably the bottom Dock) may occupy those same bounds.
    if !painted_state.is_visible() {
        return if hidden_reveal_region(viewport, placement)
            .is_some_and(|reveal| reveal.contains_point(pointer.x(), pointer.y()))
        {
            BarPointerZone::Reveal
        } else {
            BarPointerZone::Outside
        };
    }
    let Ok(regions) = project_resolved_bar_pointer_regions(viewport, placement) else {
        return BarPointerZone::Outside;
    };
    let within = |role: &str| {
        regions.regions().iter().any(|region| {
            region.role().as_str() == role
                && region.bounds().contains_point(pointer.x(), pointer.y())
        })
    };
    if within("surface") {
        BarPointerZone::Surface
    } else if within("reveal") {
        BarPointerZone::Reveal
    } else {
        BarPointerZone::Outside
    }
}

pub fn project_frame(
    policy: BarInteractionPolicy,
    mut frame: SceneFrame,
    viewport: SurfaceViewport,
    placement: ResolvedBarPlacement,
    state: BarRevealState,
) -> SceneFrame {
    if state.is_visible() {
        if !policy.reserves(state) {
            frame.reservation = SceneReservationIntent::NONE;
        }
        return frame;
    }
    if let Ok(regions) = project_resolved_bar_pointer_regions(viewport, placement) {
        let surface_regions = regions
            .regions()
            .iter()
            .filter(|region| region.role().as_str() == "surface")
            .map(|region| region.bounds())
            .collect::<Vec<_>>();
        frame
            .input_regions
            .retain(|input| !surface_regions.iter().any(|surface| surface == input));
    }
    // An edge-touching body has no grammar sensor in the frame: its reveal
    // strip has to be input, or the hidden surface never hears the pointer.
    if let Some(reveal) = hidden_reveal_region(viewport, placement)
        && !frame.input_regions.contains(&reveal)
    {
        frame.input_regions.push(reveal);
    }
    frame.reservation = SceneReservationIntent::NONE;
    frame
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::product_preferences::{
        ProductPreferenceDefaults, SystemProductPreferences, resolve_without_profile_authority,
    };
    use gnos_ux_surface::grammar::GeometryRect;

    fn center(rect: GeometryRect) -> Point2 {
        Point2::new(
            (rect.left() + rect.right()) * 0.5,
            (rect.top() + rect.bottom()) * 0.5,
        )
    }

    fn sensor_center(rect: GeometryRect) -> Point2 {
        center(rect)
    }
    fn body_center(rect: GeometryRect) -> Point2 {
        center(rect)
    }

    fn rectangles_overlap(a: GeometryRect, b: GeometryRect) -> bool {
        a.left() < b.right() && a.right() > b.left() && a.top() < b.bottom() && a.bottom() > b.top()
    }

    fn preferences(
        persistent: Option<bool>,
        show_on_hover: Option<bool>,
    ) -> crate::product_preferences::EffectiveProductPreferences {
        let mut preferences = resolve_without_profile_authority(
            ProductPreferenceDefaults::default(),
            SystemProductPreferences::default(),
        );
        preferences.bar_overrides.persistent = persistent;
        preferences.bar_overrides.show_on_hover = show_on_hover;
        preferences
    }

    #[test]
    fn hidden_bar_surface_cannot_reveal_without_edge_sensor() {
        assert_eq!(
            next_state(
                BarInteractionPolicy::hover_reveal(),
                BarRevealState::Hidden,
                BarPointerZone::Surface,
                false,
            ),
            BarRevealState::Hidden,
            "an unpainted Bar body is not a reveal sensor",
        );
    }

    #[test]
    fn hidden_bottom_dock_hover_does_not_reveal_or_displace_dock() {
        use gnos_ux_surface::{
            envelope::SurfaceEdge,
            grammar::{BarReservationPolicy, BarSensingPolicy},
        };
        let viewport = SurfaceViewport::try_new(1280.0, 800.0).unwrap();
        let mut solver = None;
        let layout = crate::product_scene::ProductLayout::resolve_reactive_at_edge_with_policies(
            viewport,
            &mut solver,
            false,
            true,
            None,
            SurfaceEdge::Bottom,
            14.0,
            BarReservationPolicy::Overlay,
            BarSensingPolicy::EdgeStrip { thickness: 16.0 },
        )
        .unwrap();
        let dock_pointer = center(layout.dock);
        assert!(
            layout
                .bar
                .contains_point(dock_pointer.x(), dock_pointer.y())
        );
        let zone = pointer_zone(
            viewport,
            layout.bar_placement,
            BarRevealState::Hidden,
            dock_pointer,
        );
        assert_eq!(zone, BarPointerZone::Outside);
        assert_eq!(
            next_state(
                BarInteractionPolicy::hover_reveal(),
                BarRevealState::Hidden,
                zone,
                false
            ),
            BarRevealState::Hidden,
            "moving horizontally onto the hidden-state Dock must not reveal the overlapping invisible Bar",
        );
    }

    #[test]
    fn absent_or_incomplete_overrides_preserve_the_existing_visible_bar() {
        for (persistent, show_on_hover) in [
            (None, None),
            (Some(false), None),
            (Some(false), Some(false)),
            (Some(true), Some(true)),
            (Some(true), Some(false)),
        ] {
            let policy =
                BarInteractionPolicy::from_preferences(&preferences(persistent, show_on_hover));
            assert_eq!(policy.mode(), BarRevealMode::AlwaysVisible);
            assert_eq!(policy.initial_state(), BarRevealState::Visible);
        }
    }

    #[test]
    fn explicit_nonpersistent_plus_hover_enables_bounded_auto_hide() {
        let policy = BarInteractionPolicy::from_preferences(&preferences(Some(false), Some(true)));
        assert_eq!(policy.mode(), BarRevealMode::HoverReveal);
        assert_eq!(policy.initial_state(), BarRevealState::Hidden);
    }

    #[test]
    fn edge_sensor_reveals_and_painted_surface_holds_the_auto_hidden_bar() {
        let policy = BarInteractionPolicy::hover_reveal();
        assert_eq!(
            next_state(
                policy,
                BarRevealState::Hidden,
                BarPointerZone::Reveal,
                false
            ),
            BarRevealState::Visible
        );
        assert_eq!(
            next_state(
                policy,
                BarRevealState::Hidden,
                BarPointerZone::Surface,
                false
            ),
            BarRevealState::Hidden
        );
        assert_eq!(
            next_state(
                policy,
                BarRevealState::Visible,
                BarPointerZone::Surface,
                false
            ),
            BarRevealState::Visible
        );
    }

    #[test]
    fn leaving_hides_only_when_no_product_panel_holds_the_bar_open() {
        let policy = BarInteractionPolicy::hover_reveal();
        assert_eq!(
            next_state(
                policy,
                BarRevealState::Visible,
                BarPointerZone::Outside,
                false
            ),
            BarRevealState::Hidden
        );
        assert_eq!(
            next_state(
                policy,
                BarRevealState::Visible,
                BarPointerZone::Outside,
                true
            ),
            BarRevealState::Visible
        );
    }

    #[test]
    fn always_visible_policy_ignores_pointer_departure() {
        let policy = BarInteractionPolicy::always_visible();
        assert_eq!(
            next_state(
                policy,
                BarRevealState::Hidden,
                BarPointerZone::Outside,
                false
            ),
            BarRevealState::Visible
        );
    }
    #[test]
    fn hover_reveal_projects_a_non_overlapping_sensor_on_every_cardinal_edge() {
        use gnos_ux_surface::{
            envelope::SurfaceEdge,
            grammar::{BarSensingPolicy, SurfaceViewport},
        };
        let viewport = SurfaceViewport::try_new(1280.0, 800.0).unwrap();
        for edge in [
            SurfaceEdge::Top,
            SurfaceEdge::Right,
            SurfaceEdge::Bottom,
            SurfaceEdge::Left,
        ] {
            let placement = crate::product_bar::presentation_placement_with_sensing(
                viewport,
                edge,
                14.0,
                BarSensingPolicy::EdgeStrip { thickness: 16.0 },
            )
            .unwrap()
            .resolve(viewport)
            .unwrap();
            let sensor = placement.sensing_region().expect("hover reveal sensor");
            let body = placement.allocation();
            assert_eq!(
                pointer_zone(
                    viewport,
                    placement,
                    BarRevealState::Hidden,
                    sensor_center(sensor)
                ),
                BarPointerZone::Reveal
            );
            assert_eq!(
                pointer_zone(
                    viewport,
                    placement,
                    BarRevealState::Visible,
                    body_center(body)
                ),
                BarPointerZone::Surface
            );
            assert!(!rectangles_overlap(sensor, body));
            assert_eq!(
                pointer_zone(
                    viewport,
                    placement,
                    BarRevealState::Hidden,
                    body_center(body)
                ),
                BarPointerZone::Outside,
            );
            match edge {
                SurfaceEdge::Top => assert_eq!(sensor.top(), 0.0),
                SurfaceEdge::Right => assert_eq!(sensor.right(), viewport.width),
                SurfaceEdge::Bottom => assert_eq!(sensor.bottom(), viewport.height),
                SurfaceEdge::Left => assert_eq!(sensor.left(), 0.0),
            }
        }
    }

    #[test]
    fn hidden_frame_keeps_bar_identity_and_reveal_input_but_drops_surface_input_and_reservation() {
        use gnos_ux_surface::{
            envelope::SurfaceEdge,
            grammar::{BarSensingPolicy, SurfaceViewport},
            scene::{MonitorSceneId, SceneEpoch, SceneNodeId, SceneReservationIntent},
        };
        let viewport = SurfaceViewport::try_new(1280.0, 800.0).unwrap();
        let mut solver = None;
        let layout = crate::product_scene::ProductLayout::resolve_reactive_at_edge_with_sensing(
            viewport,
            &mut solver,
            false,
            true,
            None,
            SurfaceEdge::Top,
            14.0,
            BarSensingPolicy::EdgeStrip { thickness: 16.0 },
        )
        .unwrap();
        let frame = layout.frame(MonitorSceneId::new(9), SceneEpoch::new(3));
        let projected = project_frame(
            BarInteractionPolicy::hover_reveal(),
            frame,
            viewport,
            layout.bar_placement,
            BarRevealState::Hidden,
        );
        let regions = gnos_ux_surface::pointer_regions::project_resolved_bar_pointer_regions(
            viewport,
            layout.bar_placement,
        )
        .unwrap();
        let reveal = regions
            .regions()
            .iter()
            .find(|r| r.role().as_str() == "reveal")
            .unwrap()
            .bounds();
        let surfaces = regions
            .regions()
            .iter()
            .filter(|r| r.role().as_str() == "surface")
            .map(|r| r.bounds())
            .collect::<Vec<_>>();
        assert!(projected.node(SceneNodeId::BAR).is_some());
        assert!(projected.input_regions.contains(&reveal));
        assert!(
            surfaces
                .iter()
                .all(|surface| !projected.input_regions.contains(surface))
        );
        assert_eq!(projected.reservation, SceneReservationIntent::NONE);
        assert!(projected.validate().is_valid());
    }

    #[test]
    fn a_reserving_visible_frame_preserves_surface_input_and_full_reservation() {
        use gnos_ux_surface::{
            envelope::SurfaceEdge,
            grammar::{BarSensingPolicy, SurfaceViewport},
            scene::{MonitorSceneId, SceneEpoch},
        };
        let viewport = SurfaceViewport::try_new(1280.0, 800.0).unwrap();
        let mut solver = None;
        let layout = crate::product_scene::ProductLayout::resolve_reactive_at_edge_with_sensing(
            viewport,
            &mut solver,
            false,
            true,
            None,
            SurfaceEdge::Left,
            14.0,
            BarSensingPolicy::EdgeStrip { thickness: 16.0 },
        )
        .unwrap();
        let frame = layout.frame(MonitorSceneId::new(9), SceneEpoch::new(4));
        let expected_input = frame.input_regions.clone();
        let expected_reservation = frame.reservation;
        for policy in [
            BarInteractionPolicy::always_visible(),
            BarInteractionPolicy::hover_reveal().reserving_when_shown(true),
        ] {
            let projected = project_frame(
                policy,
                frame.clone(),
                viewport,
                layout.bar_placement,
                BarRevealState::Visible,
            );
            assert_eq!(projected.input_regions, expected_input);
            assert_eq!(projected.reservation, expected_reservation);
        }
    }

    #[test]
    fn a_bar_shown_on_hover_overlays_the_windows_by_default() {
        use gnos_ux_surface::scene::{MonitorSceneId, SceneEpoch, SceneNodeId};
        let viewport = SurfaceViewport::try_new(1920.0, 1080.0).unwrap();
        let policy = BarInteractionPolicy::hover_reveal();
        for edge in EDGES {
            let layout = native_layout(viewport, edge);
            let frame = layout.frame(MonitorSceneId::new(9), SceneEpoch::new(6));
            let expected_input = frame.input_regions.clone();
            assert_ne!(frame.reservation, SceneReservationIntent::NONE, "{edge:?}");
            let shown = project_frame(
                policy,
                frame,
                viewport,
                layout.bar_placement,
                BarRevealState::Visible,
            );
            // Out and hearing the pointer, but nothing under it moves.
            assert_eq!(shown.reservation, SceneReservationIntent::NONE, "{edge:?}");
            assert_eq!(shown.input_regions, expected_input, "{edge:?}");
            assert!(shown.node(SceneNodeId::BAR).is_some());
            assert!(shown.validate().is_valid(), "{edge:?}");
        }
    }

    #[test]
    fn only_a_chosen_reservation_or_a_persistent_bar_reserves() {
        use BarRevealState::{Hidden, Visible};
        let overlay = BarInteractionPolicy::hover_reveal();
        let reserving = overlay.reserving_when_shown(true);
        let persistent = BarInteractionPolicy::always_visible();
        assert!(!overlay.reserves(Visible));
        assert!(!overlay.reserves(Hidden));
        assert!(reserving.reserves(Visible));
        assert!(!reserving.reserves(Hidden));
        assert!(persistent.reserves(Visible));
        // The choice means nothing to a persistent Bar.
        assert!(persistent.reserving_when_shown(false).reserves(Visible));
    }

    #[test]
    fn nothing_is_reserved_until_the_profile_has_settled() {
        // BAR-03B: defaults would make a persistent Bar; before the read
        // settles, the scene holds it hidden and reserves nothing.
        let preferences = resolve_without_profile_authority(
            ProductPreferenceDefaults::default(),
            SystemProductPreferences::default(),
        );
        assert_eq!(
            BarInteractionPolicy::from_preferences(&preferences).mode(),
            BarRevealMode::AlwaysVisible
        );
        let waiting = BarInteractionPolicy::settled(&preferences, false);
        assert_eq!(waiting.initial_state(), BarRevealState::Hidden);
        assert!(!waiting.reserves(BarRevealState::Hidden));
        assert!(!waiting.reserves(BarRevealState::Visible));
        // Once settled, the profile decides.
        let settled = BarInteractionPolicy::settled(&preferences, true);
        assert_eq!(
            settled,
            BarInteractionPolicy::from_preferences(&preferences)
        );
        assert!(settled.reserves(BarRevealState::Visible));
    }

    #[test]
    fn the_profile_chooses_the_reservation_of_a_bar_shown_on_hover() {
        let mut preferences = resolve_without_profile_authority(
            ProductPreferenceDefaults::default(),
            SystemProductPreferences::default(),
        );
        preferences.bar_overrides.persistent = Some(false);
        preferences.bar_overrides.show_on_hover = Some(true);
        for (choice, reserves) in [(None, false), (Some(false), false), (Some(true), true)] {
            preferences.bar_overrides.reveal_reserves = choice;
            let policy = BarInteractionPolicy::from_preferences(&preferences);
            assert_eq!(policy.mode(), BarRevealMode::HoverReveal);
            assert_eq!(
                policy.reserves(BarRevealState::Visible),
                reserves,
                "{choice:?}"
            );
        }
        // On a persistent Bar the choice changes nothing.
        preferences.bar_overrides.persistent = Some(true);
        preferences.bar_overrides.reveal_reserves = Some(false);
        let policy = BarInteractionPolicy::from_preferences(&preferences);
        assert!(policy.reserves(BarRevealState::Visible));
    }

    const EDGES: [gnos_ux_surface::envelope::SurfaceEdge; 4] = [
        SurfaceEdge::Top,
        SurfaceEdge::Right,
        SurfaceEdge::Bottom,
        SurfaceEdge::Left,
    ];

    fn native_layout(
        viewport: SurfaceViewport,
        edge: SurfaceEdge,
    ) -> crate::product_scene::ProductLayout {
        let placement = crate::reference_bar::native_bar_placement(viewport, edge).unwrap();
        crate::product_scene::ProductLayout::resolve_reactive_with_exact_bar_placement(
            viewport, &mut None, false, true, None, placement,
        )
        .unwrap()
    }

    /// L2 (2026-12-03): the seed's hover-reveal Bar on the native rail stayed
    /// hidden for good, because a body touching its edge has no grammar sensor.
    #[test]
    fn a_hidden_native_rail_comes_back_from_its_screen_edge() {
        let viewport = SurfaceViewport::try_new(1920.0, 1080.0).unwrap();
        let policy = BarInteractionPolicy::hover_reveal();
        for edge in EDGES {
            let placement = native_layout(viewport, edge).bar_placement;
            assert!(placement.sensing_region().is_none(), "{edge:?}");
            let body = placement.allocation();
            let reveal = hidden_reveal_region(viewport, placement).expect("edge strip");
            let at_edge = match edge {
                SurfaceEdge::Top => Point2::new(body.left() + body.width() * 0.5, 0.5),
                SurfaceEdge::Bottom => {
                    Point2::new(body.left() + body.width() * 0.5, viewport.height - 0.5)
                }
                SurfaceEdge::Left => Point2::new(0.5, body.top() + body.height() * 0.5),
                SurfaceEdge::Right => {
                    Point2::new(viewport.width - 0.5, body.top() + body.height() * 0.5)
                }
            };
            let zone = pointer_zone(viewport, placement, policy.initial_state(), at_edge);
            assert_eq!(zone, BarPointerZone::Reveal, "{edge:?}");
            let shown = next_state(policy, policy.initial_state(), zone, false);
            assert_eq!(shown, BarRevealState::Visible, "{edge:?}");
            // Once painted, the body holds it; leaving the body hides it again.
            let inside = body_center(body);
            let zone = pointer_zone(viewport, placement, shown, inside);
            assert_eq!(zone, BarPointerZone::Surface, "{edge:?}");
            assert_eq!(next_state(policy, shown, zone, false), shown);
            let away = center(
                GeometryRect::try_new(0.0, 0.0, viewport.width, viewport.height, 0.0).unwrap(),
            );
            let zone = pointer_zone(viewport, placement, shown, away);
            assert_eq!(
                next_state(policy, shown, zone, false),
                BarRevealState::Hidden,
                "{edge:?}"
            );
            // The hidden body itself is not a sensor: only its edge strip.
            assert_eq!(
                pointer_zone(viewport, placement, BarRevealState::Hidden, inside),
                BarPointerZone::Outside,
                "{edge:?}"
            );
            let across = match edge {
                SurfaceEdge::Top | SurfaceEdge::Bottom => reveal.height(),
                SurfaceEdge::Left | SurfaceEdge::Right => reveal.width(),
            };
            assert_eq!(across, EDGE_TOUCHING_REVEAL_STRIP, "{edge:?}");
        }
    }

    #[test]
    fn a_hidden_native_rail_frame_takes_input_only_on_its_edge_strip() {
        use gnos_ux_surface::scene::{MonitorSceneId, SceneEpoch, SceneNodeId};
        let viewport = SurfaceViewport::try_new(1920.0, 1080.0).unwrap();
        for edge in EDGES {
            let layout = native_layout(viewport, edge);
            let placement = layout.bar_placement;
            let frame = layout.frame(MonitorSceneId::new(9), SceneEpoch::new(5));
            let projected = project_frame(
                BarInteractionPolicy::hover_reveal(),
                frame,
                viewport,
                placement,
                BarRevealState::Hidden,
            );
            let reveal = hidden_reveal_region(viewport, placement).unwrap();
            assert!(projected.input_regions.contains(&reveal), "{edge:?}");
            assert!(
                !projected.input_regions.contains(&placement.allocation()),
                "{edge:?}"
            );
            assert!(projected.node(SceneNodeId::BAR).is_some());
            assert_eq!(projected.reservation, SceneReservationIntent::NONE);
            assert!(projected.validate().is_valid(), "{edge:?}");
            assert!(!rectangles_overlap(reveal, layout.dock), "{edge:?}");
            // Projecting twice does not add the strip twice.
            let again = project_frame(
                BarInteractionPolicy::hover_reveal(),
                projected.clone(),
                viewport,
                placement,
                BarRevealState::Hidden,
            );
            assert_eq!(again.input_regions, projected.input_regions);
        }
    }

    #[test]
    fn an_inset_bar_keeps_the_grammar_sensor_as_its_reveal() {
        let viewport = SurfaceViewport::try_new(1280.0, 800.0).unwrap();
        for edge in EDGES {
            let placement = crate::product_bar::presentation_placement_with_sensing(
                viewport,
                edge,
                14.0,
                gnos_ux_surface::grammar::BarSensingPolicy::EdgeStrip { thickness: 16.0 },
            )
            .unwrap()
            .resolve(viewport)
            .unwrap();
            assert_eq!(
                hidden_reveal_region(viewport, placement),
                placement.sensing_region(),
                "{edge:?}"
            );
        }
    }
}
