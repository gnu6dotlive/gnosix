//! Wave 2 (engine wiring): the product's `SceneFrame` passes through the
//! `in.gnu6` scene engine.
//!
//! Every scene node is an entity in a `SceneState` committed through
//! `SceneEngine::mutate`, its parent relation is carried as `attached` /
//! `ext:*`, and a child's envelope origin is recomputed from its parent's
//! world pose through `world_pose` (the hierarchy law and the pose
//! composition of `in-gnu6-core`), never by a second hand-written rule.

use gnos_ux_surface::grammar::{GeometryError, GeometryRect};
use gnos_ux_surface::scene::{SceneFrame, SceneNodeFrame, SceneNodeRole, SceneRelationState};
use in_gnu6_core::{
    EntityId, HierarchyError, Pose2, SceneEngine, SceneEngineError, SceneEntity, SceneMutation,
    SceneRelation, SceneRole, Shape2, Vec2, Velocity2, world_pose,
};

#[derive(Debug)]
pub enum FrameEngineError {
    Engine(SceneEngineError),
    Geometry(GeometryError),
    Hierarchy(HierarchyError),
}

impl std::fmt::Display for FrameEngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Engine(error) => write!(f, "scene engine refused the frame: {error}"),
            Self::Geometry(error) => write!(f, "scene geometry refused: {error:?}"),
            Self::Hierarchy(error) => write!(f, "scene hierarchy refused: {error}"),
        }
    }
}

impl std::error::Error for FrameEngineError {}

impl From<SceneEngineError> for FrameEngineError {
    fn from(error: SceneEngineError) -> Self {
        Self::Engine(error)
    }
}

impl From<GeometryError> for FrameEngineError {
    fn from(error: GeometryError) -> Self {
        Self::Geometry(error)
    }
}

impl From<HierarchyError> for FrameEngineError {
    fn from(error: HierarchyError) -> Self {
        Self::Hierarchy(error)
    }
}

fn entity_id(id: gnos_ux_surface::scene::SceneNodeId) -> EntityId {
    EntityId(format!("scene.node.{}", id.value()))
}

fn role(role: SceneNodeRole) -> SceneRole {
    match role {
        SceneNodeRole::Bar
        | SceneNodeRole::Body
        | SceneNodeRole::Dock
        | SceneNodeRole::AppStack => SceneRole::Surface,
        SceneNodeRole::Notification | SceneNodeRole::Overlay | SceneNodeRole::Plugin => {
            SceneRole::Decoration
        }
    }
}

fn relation_kind(state: SceneRelationState) -> &'static str {
    match state {
        SceneRelationState::Connected => "attached",
        SceneRelationState::Bridged => "ext:bridged",
        SceneRelationState::Detached => "ext:detached",
    }
}

/// Commit the frame's nodes and relations through `SceneEngine::mutate`, then
/// rebuild each node's envelope origin from `world_pose` of its entity.
pub fn review_frame(frame: &SceneFrame) -> Result<SceneFrame, FrameEngineError> {
    let parent_of = |id: gnos_ux_surface::scene::SceneNodeId| {
        frame
            .relations
            .iter()
            .find(|r| r.to == id && r.from != id)
            .map(|r| r.from)
    };
    let mut entities = Vec::with_capacity(frame.nodes.len());
    for node in &frame.nodes {
        let pose = match parent_of(node.id).and_then(|p| {
            frame
                .nodes
                .iter()
                .find(|other| other.id == p)
                .map(|parent| (parent, p))
        }) {
            Some((parent, _)) => Pose2 {
                position: Vec2 {
                    x: f64::from(node.envelope.left() - parent.envelope.left()),
                    y: f64::from(node.envelope.top() - parent.envelope.top()),
                },
                rotation: 0.0,
                scale: Vec2 { x: 1.0, y: 1.0 },
            },
            None => Pose2 {
                position: Vec2 {
                    x: f64::from(node.envelope.left()),
                    y: f64::from(node.envelope.top()),
                },
                rotation: 0.0,
                scale: Vec2 { x: 1.0, y: 1.0 },
            },
        };
        entities.push(SceneEntity {
            id: entity_id(node.id),
            role: role(node.role),
            pose,
            velocity: Velocity2 {
                linear: Vec2 { x: 0.0, y: 0.0 },
                angular: 0.0,
                scale: Vec2 { x: 0.0, y: 0.0 },
            },
            shape: Shape2::Rect {
                width: f64::from(node.envelope.width()),
                height: f64::from(node.envelope.height()),
                radius: f64::from(node.envelope.radius()),
            },
            z: 0.0,
            visible: true,
            parent: parent_of(node.id).map(entity_id),
        });
    }
    let relations = frame
        .relations
        .iter()
        .map(|r| SceneRelation {
            kind: relation_kind(r.state).to_owned(),
            from: entity_id(r.from),
            to: entity_id(r.to),
        })
        .collect();
    let mut engine = SceneEngine::new();
    engine.mutate(SceneMutation {
        add: entities,
        relations: Some(relations),
        ..SceneMutation::default()
    })?;
    let state = engine.snapshot();
    let mut nodes = Vec::with_capacity(frame.nodes.len());
    for node in &frame.nodes {
        let id = entity_id(node.id);
        let pose = world_pose(state, &id)?;
        let envelope = GeometryRect::try_new(
            pose.position.x as f32,
            pose.position.y as f32,
            pose.position.x as f32 + node.envelope.width(),
            pose.position.y as f32 + node.envelope.height(),
            node.envelope.radius(),
        )?;
        nodes.push(SceneNodeFrame { envelope, ..*node });
    }
    Ok(SceneFrame {
        nodes,
        ..frame.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gnos_ux_surface::grammar::SurfaceViewport;
    use gnos_ux_surface::grammar::UnitInterval;
    use gnos_ux_surface::scene::{
        MonitorSceneId, SceneCycleStep, SceneEpoch, SceneNodeId, SceneRelationState,
        SceneReservationIntent,
    };

    fn node(id: SceneNodeId, role: SceneNodeRole, rect: GeometryRect) -> SceneNodeFrame {
        SceneNodeFrame {
            id,
            role,
            envelope: rect,
            velocity: gnos_ux_surface::grammar::Vector2::try_new(0.0, 0.0).unwrap(),
        }
    }

    fn frame() -> SceneFrame {
        let viewport = SurfaceViewport::try_new(1280.0, 800.0).unwrap();
        SceneFrame {
            scene_id: MonitorSceneId::new(1),
            epoch: SceneEpoch::new(1),
            viewport,
            cycle_step: SceneCycleStep::Rest,
            nodes: vec![
                node(
                    SceneNodeId::BAR,
                    SceneNodeRole::Bar,
                    GeometryRect::try_new(0.0, 0.0, 60.0, 800.0, 25.0).unwrap(),
                ),
                node(
                    SceneNodeId::DOCK,
                    SceneNodeRole::Dock,
                    GeometryRect::try_new(380.0, 700.0, 900.0, 760.0, 30.0).unwrap(),
                ),
                node(
                    SceneNodeId::APPSTACK,
                    SceneNodeRole::AppStack,
                    GeometryRect::try_new(420.0, 460.0, 860.0, 700.0, 30.0).unwrap(),
                ),
            ],
            relations: vec![gnos_ux_surface::scene::SceneRelationFrame {
                from: SceneNodeId::DOCK,
                to: SceneNodeId::APPSTACK,
                state: SceneRelationState::Connected,
                presence: UnitInterval::clamped(1.0),
                connector: gnos_ux_surface::grammar::CubicJoinPair::from_controls(
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                ),
            }],
            input_regions: Vec::new(),
            reservation: SceneReservationIntent::NONE,
            influence_pressure: 0.0,
        }
    }

    #[test]
    fn the_engine_reviews_the_frame_and_world_pose_keeps_the_child_where_it_was() {
        let before = frame();
        let after = review_frame(&before).unwrap();
        assert_eq!(after.nodes, before.nodes);
    }

    #[test]
    fn the_engine_refuses_a_parent_cycle() {
        let mut bad = frame();
        bad.relations
            .push(gnos_ux_surface::scene::SceneRelationFrame {
                from: SceneNodeId::APPSTACK,
                to: SceneNodeId::DOCK,
                state: SceneRelationState::Connected,
                presence: UnitInterval::clamped(1.0),
                connector: gnos_ux_surface::grammar::CubicJoinPair::from_controls(
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                    gnos_ux_surface::grammar::Point2::new(0.0, 0.0),
                ),
            });
        assert!(matches!(
            review_frame(&bad),
            Err(FrameEngineError::Engine(_))
        ));
    }
}
