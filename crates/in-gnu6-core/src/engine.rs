//! Le moteur de scène d'in.gnu6 (`src/scene/engine.ts`) : mutations
//! transactionnelles, cibles, pas de temps, poses et états posés.
//!
//! Le moteur possède l'intégration du temps, pas l'intention du produit : il
//! ne connaît que l'ensemble fini des identités, les relations, une
//! permutation d'ordre déterministe, une carte de cibles et l'évolution
//! continue de l'état. Une mutation ne s'engage que si l'état résultant
//! satisfait toutes les lois.

use crate::laws::{LawViolation, SceneLawsError, assert_scene_laws};
use crate::math::zero_velocity;
use crate::spring::spring_step;
use crate::types::{
    EntityId, Pose2, PoseTarget, SceneEntity, SceneMutation, SceneState, Shape2, Vec2, Velocity2,
};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const DEFAULT_SETTLE_THRESHOLDS: SettleThresholds = SettleThresholds {
    position: 0.001,
    rotation: 0.001,
    scale: 0.001,
    velocity: 0.001,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettleThresholds {
    pub position: f64,
    pub rotation: f64,
    pub scale: f64,
    pub velocity: f64,
}

/// Le refus d'une opération du moteur, avec le message du moteur de référence.
#[derive(Clone, Debug, PartialEq)]
pub enum SceneEngineError {
    Laws(SceneLawsError),
    DuplicateIdentity(EntityId),
    TargetOwnerNotInScene(EntityId),
    UnknownEntity(EntityId),
    NoTarget(EntityId),
}

impl From<SceneLawsError> for SceneEngineError {
    fn from(error: SceneLawsError) -> Self {
        Self::Laws(error)
    }
}

impl fmt::Display for SceneEngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Laws(error) => write!(f, "{error}"),
            Self::DuplicateIdentity(id) => write!(f, "Duplicate scene identity: {id}"),
            Self::TargetOwnerNotInScene(id) => write!(f, "Target owner is not in scene: {id}"),
            Self::UnknownEntity(id) => write!(f, "Unknown scene entity: {id}"),
            Self::NoTarget(id) => write!(f, "Scene entity has no target: {id}"),
        }
    }
}

impl std::error::Error for SceneEngineError {}

impl SceneEngineError {
    /// Les violations de lois portées par ce refus, s'il y en a.
    pub fn violations(&self) -> Option<&[LawViolation]> {
        match self {
            Self::Laws(error) => Some(&error.violations),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SceneEngine {
    state: SceneState,
}

impl Default for SceneEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneEngine {
    /// Un moteur vide : aucune entité, aucune relation, aucune cible.
    pub fn new() -> Self {
        Self {
            state: SceneState {
                time: 0.0,
                entities: Vec::new(),
                relations: Vec::new(),
                order: Vec::new(),
                targets: Vec::new(),
                fields: Vec::new(),
            },
        }
    }

    /// Un moteur qui part d'un état donné, refusé entier s'il viole une loi.
    pub fn from_state(initial: SceneState) -> Result<Self, SceneEngineError> {
        assert_scene_laws(&initial)?;
        Ok(Self { state: initial })
    }

    pub fn snapshot(&self) -> &SceneState {
        &self.state
    }

    /// Transaction : `E' = (E ∪ add) \ remove`. Les retraits emportent la
    /// cible, les relations touchant un point absent et la place dans l'ordre ;
    /// une cible remplacée garde sa place d'insertion.
    pub fn mutate(&mut self, change: SceneMutation) -> Result<&SceneState, SceneEngineError> {
        let mut entities = self.state.entities.clone();
        let mut order = self.state.order.clone();
        let mut targets = self.state.targets.clone();

        for id in &change.remove {
            entities.retain(|entity| &entity.id != id);
            targets.retain(|target| &target.entity_id != id);
            if let Some(index) = order.iter().position(|entry| entry == id) {
                order.remove(index);
            }
        }

        for entity in &change.add {
            if entities.iter().any(|existing| existing.id == entity.id) {
                return Err(SceneEngineError::DuplicateIdentity(entity.id.clone()));
            }
            entities.push(entity.clone());
            order.push(entity.id.clone());
        }

        for target in &change.targets {
            if !entities.iter().any(|entity| entity.id == target.entity_id) {
                return Err(SceneEngineError::TargetOwnerNotInScene(
                    target.entity_id.clone(),
                ));
            }
            if let Some(existing) = targets
                .iter_mut()
                .find(|existing| existing.entity_id == target.entity_id)
            {
                *existing = target.clone();
            } else {
                targets.push(target.clone());
            }
        }

        let relations = match change.relations {
            Some(relations) => relations,
            None => self
                .state
                .relations
                .iter()
                .filter(|relation| {
                    entities.iter().any(|entity| entity.id == relation.from)
                        && entities.iter().any(|entity| entity.id == relation.to)
                })
                .cloned()
                .collect(),
        };

        let next = SceneState {
            time: self.state.time,
            entities,
            relations,
            order,
            targets,
            fields: self.state.fields.clone(),
        };

        assert_scene_laws(&next)?;
        self.state = next;
        Ok(&self.state)
    }

    pub fn set_target(&mut self, target: PoseTarget) -> Result<&SceneState, SceneEngineError> {
        self.mutate(SceneMutation {
            targets: vec![target],
            ..SceneMutation::default()
        })
    }

    pub fn clear_target(&mut self, id: &EntityId) -> Result<&SceneState, SceneEngineError> {
        let mut targets = self.state.targets.clone();
        targets.retain(|target| &target.entity_id != id);
        let next = SceneState {
            targets,
            ..self.state.clone()
        };
        assert_scene_laws(&next)?;
        self.state = next;
        Ok(&self.state)
    }

    /// Remplace uniquement la représentation géométrique d'un sujet existant
    /// (identité, ordre, pose, vitesse, parenté et cible intacts).
    pub fn set_shape(
        &mut self,
        id: &EntityId,
        shape: Shape2,
    ) -> Result<&SceneState, SceneEngineError> {
        let index = self
            .state
            .entities
            .iter()
            .position(|entity| &entity.id == id)
            .ok_or_else(|| SceneEngineError::UnknownEntity(id.clone()))?;
        let mut entities = self.state.entities.clone();
        entities[index].shape = clone_shape(shape);
        let next = SceneState {
            entities,
            ..self.state.clone()
        };
        assert_scene_laws(&next)?;
        self.state = next;
        Ok(&self.state)
    }

    /// Posé est une relation entre l'état dynamique courant et sa cible exacte :
    /// le temps écoulé n'est pas une preuve de sommeil.
    pub fn is_target_settled(&self, id: &EntityId, thresholds: &SettleThresholds) -> bool {
        let Some(entity) = self.state.entity(id) else {
            return false;
        };
        let Some(target) = self.state.target(id) else {
            return false;
        };
        is_entity_target_settled(entity, target, thresholds)
    }

    /// Atterrit directement sur la pose de la cible, au repos, sans changer la
    /// déclaration de cible (le chemin du mouvement réduit).
    pub fn settle_target(&mut self, id: &EntityId) -> Result<&SceneState, SceneEngineError> {
        let index = self
            .state
            .entities
            .iter()
            .position(|entity| &entity.id == id)
            .ok_or_else(|| SceneEngineError::UnknownEntity(id.clone()))?;
        let target = self
            .state
            .target(id)
            .ok_or_else(|| SceneEngineError::NoTarget(id.clone()))?
            .clone();
        let mut entities = self.state.entities.clone();
        entities[index].pose = Pose2 {
            position: target.pose.position,
            rotation: target.pose.rotation,
            scale: target.pose.scale,
        };
        entities[index].velocity = zero_velocity();
        let next = SceneState {
            entities,
            ..self.state.clone()
        };
        assert_scene_laws(&next)?;
        self.state = next;
        Ok(&self.state)
    }

    /// Avance chaque entité ciblée d'un pas borné : `dt` est borné à `[0, 1/15]`
    /// pour qu'une horloge suspendue ne rejoue pas un mur de temps.
    pub fn step(&mut self, dt_seconds: f64) -> Result<&SceneState, SceneEngineError> {
        let dt = (1.0 / 15.0_f64).min(dt_seconds.max(0.0));
        if dt == 0.0 {
            return Ok(&self.state);
        }

        let mut entities = self.state.entities.clone();
        for target in &self.state.targets {
            if let Some(index) = entities
                .iter()
                .position(|entity| entity.id == target.entity_id)
            {
                entities[index] = integrate_entity(&entities[index], target, dt);
            }
        }

        let next = SceneState {
            entities,
            time: self.state.time + dt,
            ..self.state.clone()
        };
        assert_scene_laws(&next)?;
        self.state = next;
        Ok(&self.state)
    }
}

pub fn is_entity_target_settled(
    entity: &SceneEntity,
    target: &PoseTarget,
    thresholds: &SettleThresholds,
) -> bool {
    let position_error = (entity.pose.position.x - target.pose.position.x)
        .hypot(entity.pose.position.y - target.pose.position.y);
    let scale_error = (entity.pose.scale.x - target.pose.scale.x)
        .abs()
        .max((entity.pose.scale.y - target.pose.scale.y).abs());
    let velocity = entity
        .velocity
        .linear
        .x
        .abs()
        .max(entity.velocity.linear.y.abs())
        .max(entity.velocity.angular.abs())
        .max(entity.velocity.scale.x.abs())
        .max(entity.velocity.scale.y.abs());

    position_error <= thresholds.position
        && (entity.pose.rotation - target.pose.rotation).abs() <= thresholds.rotation
        && scale_error <= thresholds.scale
        && velocity <= thresholds.velocity
}

fn clone_shape(shape: Shape2) -> Shape2 {
    match shape {
        Shape2::Rect {
            width,
            height,
            radius,
        } => Shape2::Rect {
            width,
            height,
            radius,
        },
        Shape2::Polygon { vertices, .. } => Shape2::Polygon {
            vertices,
            closed: true,
        },
    }
}

fn integrate_entity(entity: &SceneEntity, target: &PoseTarget, dt: f64) -> SceneEntity {
    let law = &target.spring;
    let at = |position: f64, velocity: f64, aim: f64| {
        spring_step(
            law,
            &crate::types::SpringState { position, velocity },
            aim,
            dt,
        )
    };

    let x = at(
        entity.pose.position.x,
        entity.velocity.linear.x,
        target.pose.position.x,
    );
    let y = at(
        entity.pose.position.y,
        entity.velocity.linear.y,
        target.pose.position.y,
    );
    let rotation = at(
        entity.pose.rotation,
        entity.velocity.angular,
        target.pose.rotation,
    );
    let scale_x = at(
        entity.pose.scale.x,
        entity.velocity.scale.x,
        target.pose.scale.x,
    );
    let scale_y = at(
        entity.pose.scale.y,
        entity.velocity.scale.y,
        target.pose.scale.y,
    );

    SceneEntity {
        pose: Pose2 {
            position: Vec2 {
                x: x.position,
                y: y.position,
            },
            rotation: rotation.position,
            scale: Vec2 {
                x: scale_x.position,
                y: scale_y.position,
            },
        },
        velocity: Velocity2 {
            linear: Vec2 {
                x: x.velocity,
                y: y.velocity,
            },
            angular: rotation.velocity,
            scale: Vec2 {
                x: scale_x.velocity,
                y: scale_y.velocity,
            },
        },
        ..entity.clone()
    }
}
