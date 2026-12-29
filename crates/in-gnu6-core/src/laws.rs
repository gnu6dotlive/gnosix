//! Les lois d'admissibilité de scène d'in.gnu6 (`src/algebra/laws.ts`).
//!
//! Les états valides forment `Ω = { s | L1(s) ∧ … ∧ Ln(s) }`. Une mutation
//! n'est autorisée que si l'état résultant reste dans `Ω` : il n'y a pas de
//! succès partiel.

use crate::math::valid_pose;
use crate::types::{EntityId, SceneState};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

/// Une violation d'une loi de scène, telle que le moteur de référence la
/// rapporte : le nom de la loi et son détail, dans l'ordre des itérations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LawViolation {
    pub law: String,
    pub detail: String,
}

impl LawViolation {
    fn new(law: &str, detail: String) -> Self {
        Self {
            law: law.to_owned(),
            detail,
        }
    }
}

impl fmt::Display for LawViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.law, self.detail)
    }
}

/// L'identité d'une entité ne peut pas être vide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityIdError;

impl fmt::Display for EntityIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Entity identity must be non-empty")
    }
}

impl std::error::Error for EntityIdError {}

pub fn as_entity_id(value: &str) -> Result<EntityId, EntityIdError> {
    if value.is_empty() {
        return Err(EntityIdError);
    }
    Ok(EntityId(value.to_owned()))
}

/// L'état viole une ou plusieurs lois de scène : le message est la liste des
/// violations, une par ligne (`LOI: détail`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneLawsError {
    pub violations: Vec<LawViolation>,
}

impl fmt::Display for SceneLawsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, violation) in self.violations.iter().enumerate() {
            if index > 0 {
                f.write_str("\n")?;
            }
            write!(f, "{violation}")?;
        }
        Ok(())
    }
}

impl std::error::Error for SceneLawsError {}

/// Inspecte une scène et rend ses violations dans l'ordre du moteur de
/// référence (entités dans l'ordre d'insertion, puis relations, puis cibles).
pub fn inspect_scene_laws(state: &SceneState) -> Vec<LawViolation> {
    let mut violations = Vec::new();
    let ordered_ids: HashSet<&EntityId> = state.order.iter().collect();
    let entity_ids: HashSet<&EntityId> = state.entities.iter().map(|entity| &entity.id).collect();

    if ordered_ids.len() != state.order.len() {
        violations.push(LawViolation::new(
            "ORDER_IS_INJECTIVE",
            "scene order contains duplicate identity".to_owned(),
        ));
    }

    let same_cardinality = ordered_ids.len() == entity_ids.len();
    let same_members = entity_ids.iter().all(|id| ordered_ids.contains(*id));
    if !same_cardinality || !same_members {
        violations.push(LawViolation::new(
            "ORDER_IS_PERMUTATION_OF_ENTITIES",
            "scene order and entity set differ".to_owned(),
        ));
    }

    for entity in &state.entities {
        if !valid_pose(&entity.pose) {
            violations.push(LawViolation::new(
                "POSE_IS_FINITE_WITH_POSITIVE_SCALE",
                format!("invalid pose for {}", entity.id),
            ));
        }
        if let Some(parent) = &entity.parent
            && !entity_ids.contains(parent)
        {
            violations.push(LawViolation::new(
                "PARENT_BELONGS_TO_ENTITY_SET",
                format!("{} refers to missing parent {}", entity.id, parent),
            ));
        }
    }

    // `parent` est une fonction partielle : chaque marche répétée doit finir
    // sur null ; un cycle rendrait la pose monde indéfinie.
    for entity in &state.entities {
        let id = &entity.id;
        let mut seen: HashSet<&EntityId> = HashSet::new();
        let mut cursor: Option<&EntityId> = Some(id);

        while let Some(current) = cursor {
            if seen.contains(current) {
                violations.push(LawViolation::new(
                    "HIERARCHY_IS_ACYCLIC",
                    format!("parent cycle reaches {current} from {id}"),
                ));
                break;
            }
            seen.insert(current);
            cursor = state
                .entity(current)
                .and_then(|found| found.parent.as_ref());
        }
    }

    // `R` est un ensemble de triplets sémantiques, pas un multiensemble.
    let mut relation_keys: HashSet<String> = HashSet::new();
    for relation in &state.relations {
        if !valid_relation_kind(&relation.kind) {
            violations.push(LawViolation::new(
                "RELATION_KIND_IS_EXPLICIT",
                format!(
                    "relation kind must be attached or ext:<name>, received {}",
                    json_string(&relation.kind)
                ),
            ));
        }

        let relation_key = format!(
            "{}\u{0}{}\u{0}{}",
            relation.kind, relation.from, relation.to
        );
        if !relation_keys.insert(relation_key) {
            violations.push(LawViolation::new(
                "RELATIONS_ARE_SET",
                format!(
                    "duplicate relation {}: {} -> {}",
                    relation.kind, relation.from, relation.to
                ),
            ));
        }

        if !entity_ids.contains(&relation.from) || !entity_ids.contains(&relation.to) {
            violations.push(LawViolation::new(
                "RELATION_ENDPOINTS_EXIST",
                format!("{}: {} -> {}", relation.kind, relation.from, relation.to),
            ));
        }
    }

    for target in &state.targets {
        if !entity_ids.contains(&target.entity_id) {
            violations.push(LawViolation::new(
                "TARGET_HAS_EXACT_ENTITY_OWNER",
                format!("inconsistent target owner {}", target.entity_id),
            ));
        }
    }

    violations
}

/// Refuse un état qui viole une loi de scène.
pub fn assert_scene_laws(state: &SceneState) -> Result<(), SceneLawsError> {
    let violations = inspect_scene_laws(state);
    if violations.is_empty() {
        Ok(())
    } else {
        Err(SceneLawsError { violations })
    }
}

fn valid_relation_kind(kind: &str) -> bool {
    if kind == "attached" {
        return true;
    }
    kind.strip_prefix("ext:")
        .is_some_and(|name| !name.is_empty())
}

/// `JSON.stringify` d'une chaîne, pour dire le genre reçu comme le moteur de
/// référence le dit (guillemets, échappements de contrôle).
pub(crate) fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
