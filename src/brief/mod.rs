//! Architecture-owned room requirements, not a CAD/geometry solver.
//!
//! Requirements are reviewed as user intent. No adjacency, circulation,
//! structural, or floor-allocation constraint is silently treated as satisfied.

use crate::ai::DesignParameters;
use crate::core::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Named spaces and intended relationships in the user's architectural brief.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomProgram {
    /// Current procedural layout assigns spaces by their list position.
    pub spaces: Vec<SpaceRequirement>,
    #[serde(default)]
    pub relationships: Vec<SpaceRelationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceRequirement {
    /// Stable, case-sensitive identifier within this design brief.
    pub space_id: String,
    pub name: String,
    /// Requested net room area, in square meters (not a completed takeoff).
    pub target_area_sqm: f64,
    /// Optional envelope, in square meters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_area_sqm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_area_sqm: Option<f64>,
    /// Requested level, zero-based; v1 cannot enforce allocation beyond level 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_level_index: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpaceRelationshipKind {
    PreferAdjacent,
    PreferSeparate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceRelationship {
    pub from_space_id: String,
    pub to_space_id: String,
    pub kind: SpaceRelationshipKind,
}

impl RoomProgram {
    /// Validate *semantic* consistency of intent; this is not a geometry solve.
    pub fn validate(&self, params: &DesignParameters) -> Result<()> {
        if self.spaces.len() != params.room_count as usize {
            return Err(AppError::InvalidInput(
                "Room program space count must equal the requested room_count".to_string(),
            ));
        }
        if self.relationships.len() > 4096 {
            return Err(AppError::InvalidInput(
                "Room program supports at most 4,096 relationship preferences".to_string(),
            ));
        }
        let mut ids = HashSet::new();
        let mut total_target_area = 0.0;

        for space in &self.spaces {
            if space.space_id.is_empty()
                || space.space_id.len() > 64
                || !space
                    .space_id
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                || !ids.insert(space.space_id.clone())
                || space.name.trim().is_empty()
                || space.name.chars().count() > 160
            {
                return Err(AppError::InvalidInput(
                    "Each space needs a unique lowercase a-z/0-9/hyphen ID (max 64 bytes) and a nonblank name (max 160 characters)".to_string(),
                ));
            }
            let target = space.target_area_sqm;
            if !target.is_finite() || target <= 0.0 || target > 10_000_000.0 {
                return Err(AppError::InvalidInput(
                    "Room target areas must be finite and in (0, 10,000,000] square meters".to_string(),
                ));
            }
            if let Some(min) = space.min_area_sqm {
                if !min.is_finite() || min <= 0.0 || min > target {
                    return Err(AppError::InvalidInput(
                        "Room minimum area must be finite, positive, and no more than target area".to_string(),
                    ));
                }
            }
            if let Some(max) = space.max_area_sqm {
                if !max.is_finite() || max < target || max > 10_000_000.0 {
                    return Err(AppError::InvalidInput(
                        "Room maximum area must be finite and at least the target area".to_string(),
                    ));
                }
            }
            if let Some(level) = space.preferred_level_index {
                if level >= params.floor_count {
                    return Err(AppError::InvalidInput(
                        "Preferred room level must be within the requested floor count".to_string(),
                    ));
                }
            }
            total_target_area += target;
        }

        if !total_target_area.is_finite() {
            return Err(AppError::InvalidInput(
                "Total room target area is non-finite".to_string(),
            ));
        }

        // No duplicated or contradictory pair, regardless of relationship order.
        let mut pairs = HashSet::new();
        for relation in &self.relationships {
            let from = &relation.from_space_id;
            let to = &relation.to_space_id;
            if from == to || !ids.contains(from) || !ids.contains(to) {
                return Err(AppError::InvalidInput(
                    "Room relationship must reference two different existing space IDs".to_string(),
                ));
            }
            let key = if from < to {
                (from.clone(), to.clone())
            } else {
                (to.clone(), from.clone())
            };
            if !pairs.insert(key) {
                return Err(AppError::InvalidInput(
                    "Duplicate or contradictory room relationships are not allowed".to_string(),
                ));
            }
        }
        Ok(())
    }

    pub fn requested_net_area_sqm(&self) -> f64 {
        self.spaces.iter().map(|space| space.target_area_sqm).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::DesignStyle;

    fn params() -> DesignParameters {
        DesignParameters {
            style: DesignStyle::Modern,
            area: 100.0,
            floor_count: 2,
            room_count: 2,
            budget: None,
            sustainability_focus: false,
            constraints: vec![],
        }
    }

    fn sample() -> RoomProgram {
        RoomProgram {
            spaces: vec![
                SpaceRequirement {
                    space_id: "kitchen".to_string(),
                    name: "Kitchen".to_string(),
                    target_area_sqm: 20.0,
                    min_area_sqm: Some(15.0),
                    max_area_sqm: Some(24.0),
                    preferred_level_index: Some(0),
                },
                SpaceRequirement {
                    space_id: "office".to_string(),
                    name: "Office".to_string(),
                    target_area_sqm: 30.0,
                    min_area_sqm: None,
                    max_area_sqm: None,
                    preferred_level_index: Some(1),
                },
            ],
            relationships: vec![SpaceRelationship {
                from_space_id: "kitchen".to_string(),
                to_space_id: "office".to_string(),
                kind: SpaceRelationshipKind::PreferSeparate,
            }],
        }
    }

    #[test]
    fn accepts_semantic_brief_without_claiming_enforcement() {
        let data = sample();
        data.validate(&params()).unwrap();
        assert_eq!(data.requested_net_area_sqm(), 50.0);
        let serialized = serde_json::to_string(&data).unwrap();
        let decoded: RoomProgram = serde_json::from_str(&serialized).unwrap();
        decoded.validate(&params()).unwrap();
    }

    #[test]
    fn rejects_unknown_space_or_self_relationship() {
        let mut data = sample();
        data.relationships[0].to_space_id = "unknown".to_string();
        assert!(data.validate(&params()).is_err());
        data.relationships[0].to_space_id = "kitchen".to_string();
        assert!(data.validate(&params()).is_err());
    }

    #[test]
    fn rejects_area_bounds_duplicate_ids_and_out_of_range_levels() {
        let mut data = sample();
        data.spaces[0].max_area_sqm = Some(10.0);
        assert!(data.validate(&params()).is_err());
        data = sample();
        data.spaces[1].space_id = "kitchen".to_string();
        assert!(data.validate(&params()).is_err());
        data = sample();
        data.spaces[1].preferred_level_index = Some(2);
        assert!(data.validate(&params()).is_err());
        data = sample();
        data.spaces[1].target_area_sqm = f64::INFINITY;
        assert!(data.validate(&params()).is_err());
    }

    #[test]
    fn rejects_conflicting_reverse_relationships() {
        let mut data = sample();
        data.relationships.push(SpaceRelationship {
            from_space_id: "office".to_string(),
            to_space_id: "kitchen".to_string(),
            kind: SpaceRelationshipKind::PreferAdjacent,
        });
        assert!(data.validate(&params()).is_err());
    }

    #[test]
    fn rejects_invalid_room_counts_and_space_ids() {
        let mut data = sample();
        data.spaces.pop();
        assert!(data.validate(&params()).is_err());
        data = sample();
        data.spaces[0].space_id = "Invalid ID".to_string();
        assert!(data.validate(&params()).is_err());
    }
}
