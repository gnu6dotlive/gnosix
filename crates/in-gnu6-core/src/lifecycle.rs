//! Le cycle de vie d'une scène (`src/scene/lifecycle.ts`) : arithmétique
//! d'ensembles sur l'identité sémantique.

use crate::laws::{SceneLawsError, assert_scene_laws};
use crate::types::{EntityId, SceneState};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Les identités nées, persistantes et terminées entre deux états valides.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneLifecycleDelta {
    pub born: Vec<EntityId>,
    pub persisted: Vec<EntityId>,
    pub terminated: Vec<EntityId>,
}

/// `born = E₁ \ E₀`, `persisted = E₀ ∩ E₁`, `terminated = E₀ \ E₁` ; les
/// nées et les persistantes suivent l'ordre de la scène d'arrivée, les
/// terminées celui de la scène de départ. Les deux états doivent être valides.
pub fn diff_scene_lifecycle(
    before: &SceneState,
    after: &SceneState,
) -> Result<SceneLifecycleDelta, SceneLawsError> {
    assert_scene_laws(before)?;
    assert_scene_laws(after)?;

    let before_ids: HashSet<&EntityId> = before.entities.iter().map(|entity| &entity.id).collect();
    let after_ids: HashSet<&EntityId> = after.entities.iter().map(|entity| &entity.id).collect();

    Ok(SceneLifecycleDelta {
        born: after
            .order
            .iter()
            .filter(|id| !before_ids.contains(*id))
            .cloned()
            .collect(),
        persisted: after
            .order
            .iter()
            .filter(|id| before_ids.contains(*id))
            .cloned()
            .collect(),
        terminated: before
            .order
            .iter()
            .filter(|id| !after_ids.contains(*id))
            .cloned()
            .collect(),
    })
}
