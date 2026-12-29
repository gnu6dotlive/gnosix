//! La hiérarchie d'in.gnu6 (`src/scene/hierarchy.ts`) : la parenté est une
//! forêt, jamais un graphe dirigé arbitraire ; la pose monde compose la chaîne
//! des ancêtres.

use crate::types::{EntityId, Pose2, SceneState, Vec2};
use std::collections::HashSet;
use std::fmt;

/// Un refus de hiérarchie, avec le message du moteur de référence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HierarchyError {
    Cycle(EntityId),
    UnknownEntity(EntityId),
}

impl fmt::Display for HierarchyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cycle(id) => write!(f, "Scene hierarchy contains cycle at {id}"),
            Self::UnknownEntity(id) => write!(f, "Unknown scene entity {id}"),
        }
    }
}

impl std::error::Error for HierarchyError {}

/// Refuse une parenté cyclique : une pose monde serait alors indéfinie.
pub fn assert_acyclic_hierarchy(state: &SceneState) -> Result<(), HierarchyError> {
    for entity in &state.entities {
        let mut seen: HashSet<&EntityId> = HashSet::new();
        let mut cursor = Some(&entity.id);
        while let Some(current) = cursor {
            if !seen.insert(current) {
                return Err(HierarchyError::Cycle(current.clone()));
            }
            cursor = state
                .entity(current)
                .and_then(|found| found.parent.as_ref());
        }
    }
    Ok(())
}

/// Compose une pose enfant dans une pose parente : l'échelle d'abord, puis la
/// rotation, puis la translation ; les échelles se multiplient composante par
/// composante et la rotation s'ajoute.
pub fn compose_pose(parent: &Pose2, child: &Pose2) -> Pose2 {
    let scaled_x = child.position.x * parent.scale.x;
    let scaled_y = child.position.y * parent.scale.y;
    let cos = parent.rotation.cos();
    let sin = parent.rotation.sin();

    Pose2 {
        position: Vec2 {
            x: parent.position.x + scaled_x * cos - scaled_y * sin,
            y: parent.position.y + scaled_x * sin + scaled_y * cos,
        },
        rotation: parent.rotation + child.rotation,
        scale: Vec2 {
            x: parent.scale.x * child.scale.x,
            y: parent.scale.y * child.scale.y,
        },
    }
}

/// La pose monde d'une entité : la chaîne des ancêtres composée depuis l'identité.
pub fn world_pose(state: &SceneState, id: &EntityId) -> Result<Pose2, HierarchyError> {
    assert_acyclic_hierarchy(state)?;

    let mut chain: Vec<Pose2> = Vec::new();
    let mut cursor = Some(
        state
            .entity(id)
            .ok_or_else(|| HierarchyError::UnknownEntity(id.clone()))?,
    );
    while let Some(entity) = cursor {
        chain.push(entity.pose);
        cursor = entity
            .parent
            .as_ref()
            .and_then(|parent| state.entity(parent));
    }
    chain.reverse();

    let identity = Pose2 {
        position: Vec2 { x: 0.0, y: 0.0 },
        rotation: 0.0,
        scale: Vec2 { x: 1.0, y: 1.0 },
    };
    Ok(chain
        .iter()
        .fold(identity, |parent, child| compose_pose(&parent, child)))
}
