//! Le vocabulaire de scène d'in.gnu6 (`src/algebra/types.ts`) : identités,
//! poses, relations, cibles et l'état d'une scène.
//!
//! La scène est un graphe attribué fini `G = (E, R)` : `order` est une
//! permutation de `E`, `R` est un ensemble de triplets sémantiques, et les
//! cibles ne sont que des déclarations de mouvement, jamais une autorité.

use serde::{Deserialize, Serialize};
use std::fmt;

/// L'identité sémantique d'une entité de scène : une chaîne non vide.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub String);

impl EntityId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose2 {
    pub position: Vec2,
    pub rotation: f64,
    pub scale: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Velocity2 {
    pub linear: Vec2,
    pub angular: f64,
    pub scale: Vec2,
}

/// Un rectangle ou un polygone fermé : la topologie d'un polygone est un cycle
/// ordonné, pas un sac de points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Shape2 {
    Rect {
        width: f64,
        height: f64,
        radius: f64,
    },
    Polygon {
        vertices: Vec<Vec2>,
        closed: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneRole {
    Card,
    Surface,
    Control,
    Proxy,
    Anchor,
    Decoration,
}

/// Une relation dirigée sur des identités sémantiques : `attached`, ou
/// `ext:<nom>` ; la grammaire est vérifiée par les lois de scène.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneRelation {
    pub kind: String,
    pub from: EntityId,
    pub to: EntityId,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpringConfig {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpringState {
    pub position: f64,
    pub velocity: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PoseTarget {
    pub entity_id: EntityId,
    pub pose: Pose2,
    pub spring: SpringConfig,
}

/// Un champ radial `φ` centré en `c` : `influence(p) = strength * kernel(d/radius)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RadialField {
    pub id: String,
    pub kind: String,
    pub center: Vec2,
    pub radius: f64,
    pub strength: f64,
    pub falloff: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneEntity {
    pub id: EntityId,
    pub role: SceneRole,
    pub pose: Pose2,
    pub velocity: Velocity2,
    pub shape: Shape2,
    pub z: f64,
    pub visible: bool,
    pub parent: Option<EntityId>,
}

/// L'état d'une scène. `entities` et `targets` gardent l'ordre d'insertion de
/// la Map du moteur de référence : les violations sont rapportées dans cet ordre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneState {
    pub time: f64,
    pub entities: Vec<SceneEntity>,
    pub relations: Vec<SceneRelation>,
    pub order: Vec<EntityId>,
    pub targets: Vec<PoseTarget>,
    pub fields: Vec<RadialField>,
}

impl SceneState {
    pub fn entity(&self, id: &EntityId) -> Option<&SceneEntity> {
        self.entities.iter().find(|entity| &entity.id == id)
    }

    pub fn has_entity(&self, id: &EntityId) -> bool {
        self.entities.iter().any(|entity| &entity.id == id)
    }

    pub fn target(&self, id: &EntityId) -> Option<&PoseTarget> {
        self.targets.iter().find(|target| &target.entity_id == id)
    }
}

/// Une transaction de scène : ajouts, retraits, relations (absentes = les
/// relations existantes sont conservées pour les seuls points encore présents)
/// et cibles.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneMutation {
    #[serde(default)]
    pub add: Vec<SceneEntity>,
    #[serde(default)]
    pub remove: Vec<EntityId>,
    #[serde(default)]
    pub relations: Option<Vec<SceneRelation>>,
    #[serde(default)]
    pub targets: Vec<PoseTarget>,
}
