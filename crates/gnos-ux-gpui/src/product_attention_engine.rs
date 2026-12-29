//! C-004: the shell's attention transitions committed through `SceneEngine`.
//!
//! The conductor (`crate::attention`) still decides which surface comes out
//! and goes in; every change is also one `SceneEngine` transaction: each
//! open attendant is a `Decoration` entity linked to the attention root by an
//! `attached` relation, and ordering, uniqueness and relation laws are the
//! engine's. A refused transaction is reported, never silently patched.

use std::collections::{BTreeSet, HashMap};

use gnos_ux_surface::grammar::GeometryRect;
use gnos_ux_surface::grammar::attention::Transition;
use in_gnu6_core::{
    EntityId, Pose2, SceneEngine, SceneEngineError, SceneEntity, SceneMutation, SceneRelation,
    SceneRole, Shape2, Vec2, Velocity2,
};

use crate::attention::Attendant;

const ROOT_ID: &str = "attention.root";

fn entity_id(slug: &str) -> EntityId {
    EntityId(format!("attention.{slug}"))
}

fn pose(position: Vec2) -> Pose2 {
    Pose2 {
        position,
        rotation: 0.0,
        scale: Vec2 { x: 1.0, y: 1.0 },
    }
}

fn still() -> Velocity2 {
    Velocity2 {
        linear: Vec2 { x: 0.0, y: 0.0 },
        angular: 0.0,
        scale: Vec2 { x: 0.0, y: 0.0 },
    }
}

fn shape(rect: Option<GeometryRect>) -> Shape2 {
    match rect {
        Some(rect) => Shape2::Rect {
            width: f64::from(rect.width()).max(1.0),
            height: f64::from(rect.height()).max(1.0),
            radius: f64::from(rect.radius()).max(0.0),
        },
        None => Shape2::Rect {
            width: 1.0,
            height: 1.0,
            radius: 0.0,
        },
    }
}

fn position(rect: Option<GeometryRect>) -> Vec2 {
    match rect {
        Some(rect) => Vec2 {
            x: f64::from(rect.left()),
            y: f64::from(rect.top()),
        },
        None => Vec2 { x: 0.0, y: 0.0 },
    }
}

/// The attention as a `SceneEngine` scene: one root and one entity per
/// surface currently out, joined to the root by `attached`.
pub(crate) struct AttentionScene {
    engine: SceneEngine,
    active: BTreeSet<String>,
}

impl Default for AttentionScene {
    fn default() -> Self {
        Self::new()
    }
}

impl AttentionScene {
    pub(crate) fn new() -> Self {
        let mut engine = SceneEngine::new();
        engine
            .mutate(SceneMutation {
                add: vec![SceneEntity {
                    id: EntityId(ROOT_ID.to_owned()),
                    role: SceneRole::Surface,
                    pose: pose(Vec2 { x: 0.0, y: 0.0 }),
                    velocity: still(),
                    shape: Shape2::Rect {
                        width: 1.0,
                        height: 1.0,
                        radius: 0.0,
                    },
                    z: 0.0,
                    visible: true,
                    parent: None,
                }],
                ..SceneMutation::default()
            })
            .expect("the fixed attention root satisfies the scene laws");
        Self {
            engine,
            active: BTreeSet::new(),
        }
    }

    /// Commit the transitions' net effect as one `SceneEngine` transaction.
    /// Returns the number of surfaces added or removed; an empty change asks
    /// the engine nothing.
    pub(crate) fn apply(
        &mut self,
        transitions: &[Transition<Attendant>],
        bodies: &[(Attendant, Option<GeometryRect>)],
    ) -> Result<usize, SceneEngineError> {
        if transitions.is_empty() {
            return Ok(0);
        }
        let mut desired = self.active.clone();
        for transition in transitions {
            let slug = transition.key.slug();
            if transition.to.is_out() {
                desired.insert(slug);
            } else {
                desired.remove(&slug);
            }
        }
        if desired == self.active {
            return Ok(0);
        }
        let body_of: HashMap<String, Option<GeometryRect>> = bodies
            .iter()
            .map(|(key, rect)| (key.slug(), *rect))
            .collect();
        let mut add = Vec::new();
        for slug in desired.difference(&self.active) {
            let rect = body_of.get(slug).copied().flatten();
            add.push(SceneEntity {
                id: entity_id(slug),
                role: SceneRole::Decoration,
                pose: pose(position(rect)),
                velocity: still(),
                shape: shape(rect),
                z: 10.0,
                visible: true,
                parent: Some(EntityId(ROOT_ID.to_owned())),
            });
        }
        let remove: Vec<EntityId> = self
            .active
            .difference(&desired)
            .map(|slug| entity_id(slug))
            .collect();
        let relations: Vec<SceneRelation> = desired
            .iter()
            .map(|slug| SceneRelation {
                kind: "attached".to_owned(),
                from: EntityId(ROOT_ID.to_owned()),
                to: entity_id(slug),
            })
            .collect();
        let changed = add.len() + remove.len();
        self.engine.mutate(SceneMutation {
            add,
            remove,
            relations: Some(relations),
            ..SceneMutation::default()
        })?;
        self.active = desired;
        Ok(changed)
    }

    pub(crate) fn visible_slugs(&self) -> String {
        self.active.iter().cloned().collect::<Vec<_>>().join(",")
    }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> &in_gnu6_core::SceneState {
        self.engine.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar_pointer_routing::StatusEntryKind;
    use gnos_ux_surface::grammar::attention::{Phase, Reason};

    fn transition(key: Attendant, from: Phase, to: Phase) -> Transition<Attendant> {
        Transition {
            key,
            from,
            to,
            reason: Reason::Click,
        }
    }

    fn body_rect() -> Option<GeometryRect> {
        GeometryRect::try_new(40.0, 80.0, 360.0, 480.0, 14.0).ok()
    }

    #[test]
    fn opening_and_closing_an_attendant_is_one_engine_transaction() {
        let mut scene = AttentionScene::new();
        assert_eq!(scene.snapshot().entities.len(), 1, "the root alone");
        assert_eq!(
            scene
                .apply(
                    &[transition(Attendant::Settings, Phase::Rest, Phase::Held)],
                    &[(Attendant::Settings, body_rect())],
                )
                .unwrap(),
            1
        );
        let state = scene.snapshot();
        assert_eq!(state.entities.len(), 2);
        let id = entity_id("settings");
        let entity = state.entity(&id).expect("the settings surface entity");
        assert_eq!(entity.role, SceneRole::Decoration);
        assert_eq!(entity.parent, Some(EntityId(ROOT_ID.to_owned())));
        assert_eq!(
            entity.shape,
            Shape2::Rect {
                width: 320.0,
                height: 400.0,
                radius: 14.0,
            }
        );
        assert_eq!(state.relations.len(), 1);
        assert_eq!(state.relations[0].kind, "attached");
        assert_eq!(state.relations[0].from, EntityId(ROOT_ID.to_owned()));
        assert_eq!(state.relations[0].to, id);

        // The surface closes: the entity and its relation leave together.
        assert_eq!(
            scene
                .apply(
                    &[transition(Attendant::Settings, Phase::Held, Phase::Rest)],
                    &[(Attendant::Settings, None)],
                )
                .unwrap(),
            1
        );
        let state = scene.snapshot();
        assert_eq!(state.entities.len(), 1);
        assert!(state.relations.is_empty());
        assert!(state.entity(&id).is_none());
        assert_eq!(scene.visible_slugs(), "");
    }

    #[test]
    fn a_handoff_between_kin_keeps_one_surface_at_a_time() {
        let mut scene = AttentionScene::new();
        let opens = [
            transition(Attendant::Dashboard, Phase::Rest, Phase::Open),
            transition(Attendant::Dashboard, Phase::Open, Phase::Rest),
            transition(
                Attendant::Status(StatusEntryKind::Audio),
                Phase::Rest,
                Phase::Held,
            ),
        ];
        assert_eq!(scene.apply(&opens, &[]).unwrap(), 1);
        let state = scene.snapshot();
        assert!(state.entity(&entity_id("dashboard")).is_none());
        assert!(state.entity(&entity_id("status.audio")).is_some());
        assert_eq!(state.relations.len(), 1);
        // Repeating the same open is a no-op, never a duplicate identity.
        assert_eq!(
            scene
                .apply(
                    &[transition(
                        Attendant::Status(StatusEntryKind::Audio),
                        Phase::Held,
                        Phase::Held,
                    )],
                    &[],
                )
                .unwrap(),
            0
        );
        assert_eq!(
            scene.apply(&[], &[]).unwrap(),
            0,
            "nothing to commit asks the engine nothing"
        );
    }

    #[test]
    fn two_panels_open_in_one_batch_and_both_link_to_the_root() {
        let mut scene = AttentionScene::new();
        let changes = [
            transition(Attendant::Utilities, Phase::Rest, Phase::Held),
            transition(Attendant::Overflow, Phase::Rest, Phase::Open),
        ];
        assert_eq!(scene.apply(&changes, &[]).unwrap(), 2);
        let state = scene.snapshot();
        assert_eq!(state.entities.len(), 3);
        assert_eq!(state.relations.len(), 2);
        assert_eq!(scene.visible_slugs(), "overflow,utilities");
        for relation in &state.relations {
            assert_eq!(relation.from, EntityId(ROOT_ID.to_owned()));
            assert!(state.has_entity(&relation.to));
        }
    }
}
