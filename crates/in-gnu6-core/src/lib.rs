//! Le cœur d'in.gnu6 porté en Rust (Q5, `docs/MAQUETTE.md`).
//!
//! `in.gnu6` reste la référence : cette crate porte ses lois de scène, son
//! moteur transactionnel, sa hiérarchie, son cycle de vie et sa dynamique
//! analytique, et reproduit les vecteurs de conformité exportés par le moteur
//! TypeScript (`ENGINE-CONFORMANCE-v1`). Elle ne connaît ni produit, ni
//! rendu : une scène est un graphe attribué fini, et une mutation ne s'engage
//! que si l'état résultant satisfait toutes les lois.

pub mod engine;
pub mod hierarchy;
pub mod laws;
pub mod lifecycle;
pub mod math;
pub mod spring;
pub mod types;

pub use engine::{
    DEFAULT_SETTLE_THRESHOLDS, SceneEngine, SceneEngineError, SettleThresholds,
    is_entity_target_settled,
};
pub use hierarchy::{HierarchyError, assert_acyclic_hierarchy, compose_pose, world_pose};
pub use laws::{
    EntityIdError, LawViolation, SceneLawsError, as_entity_id, assert_scene_laws,
    inspect_scene_laws,
};
pub use lifecycle::{SceneLifecycleDelta, diff_scene_lifecycle};
pub use math::{
    EPSILON, add, clamp, distance, integrate_scalar, magnitude, mul, spring_acceleration, sub,
    valid_pose, vec, zero_velocity,
};
pub use spring::{
    AnalyticSpring, MAX_SPRING_STEP, SPRING_EPSILON, SpringError, canonical, propagator,
    spring_settled, spring_step, spring_step_ramp, valid_spring,
};
pub use types::{
    EntityId, Pose2, PoseTarget, RadialField, SceneEntity, SceneMutation, SceneRelation, SceneRole,
    SceneState, Shape2, SpringConfig, SpringState, Vec2, Velocity2,
};
