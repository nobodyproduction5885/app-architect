//! Versioned architectural concept handoff.
//!
//! This format carries a design intent and proposed rectangular room footprints.
//! It does not represent approved CAD, construction documents, or code compliance.

pub mod coverage;
pub use coverage::{CoverageDisposition, ProgramCoverageReport, RelationshipCoverage, SpaceCoverage};

use crate::ai::{AiDesignGenerator, DesignParameters, LayoutProposal};
use crate::brief::RoomProgram;
use crate::core::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

pub const SCHEMA_VERSION: u32 = 1;
pub const CONTRACT_KIND: &str = "concept_proposal";
pub const APPROVAL_STATE: &str = "proposal_only";
pub const GEOMETRY_UNIT: &str = "mm";
const SQUARE_MM_PER_SQUARE_M: f64 = 1_000_000.0;

/// Requirements supplied by a person or upstream application.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesignIntent {
    pub project_name: String,
    pub parameters: DesignParameters,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_program: Option<RoomProgram>,
}

impl DesignIntent {
    pub fn validate(&self) -> Result<()> {
        if self.project_name.trim().is_empty() || self.project_name.chars().count() > 200 {
            return Err(AppError::InvalidInput(
                "Project name must contain 1 to 200 non-whitespace characters".to_string(),
            ));
        }
        self.parameters.validate()?;
        if let Some(program) = &self.room_program {
            program.validate(&self.parameters)?;
        }
        Ok(())
    }
}

/// Stable, machine-readable *concept* exchange format. No engineering approval is implied.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureContract {
    pub schema_version: u32,
    pub kind: String,
    pub producer: String,
    pub approval_state: String,
    pub intent: DesignIntent,
    pub proposal: SelectedConcept,
    pub rooms: Vec<RoomFootprint>,
    pub review: ConceptReview,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectedConcept {
    pub id: Uuid,
    pub name: String,
    /// 0 = central corridor, 1 = open grid, 2 = courtyard.
    pub variant_index: u32,
    pub geometry_unit: String,
    /// Current composer emits a single 2D level even for multi-floor requests.
    pub represented_floors: u32,
    pub requested_floors: u32,
    pub reported_room_area_sqm: f64,
    /// Illustrative estimate derived from fixed area multipliers, not vendor quotes.
    pub illustrative_cost_usd: f64,
    pub heuristic_fit_score: f64,
    pub heuristic_sustainability_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomFootprint {
    pub id: Uuid,
    pub name: String,
    /// Brief space ID assigned by ordinal position, not by a constraint solver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program_space_id: Option<String>,
    /// Zero-based level. Version 1 supports only level 0.
    pub level_index: u32,
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub area_sqm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomOverlap {
    pub first_room_id: Uuid,
    pub second_room_id: Uuid,
    pub intersection_area_sqm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConceptReview {
    pub generator: String,
    pub room_overlap_pairs: Vec<RoomOverlap>,
    /// Hard-coded false in the v1 export: neither certification nor fabrication is supported.
    pub code_compliance_checked: bool,
    pub structural_safety_checked: bool,
    pub fabrication_ready: bool,
    /// Human and downstream domain-specialist review is always needed.
    pub requires_review: bool,
}

/// Produce an exchange artifact from the existing procedural layout generator.
pub fn generate_contract(intent: DesignIntent, variant_index: usize) -> Result<ArchitectureContract> {
    intent.validate()?;
    if variant_index > 2 {
        return Err(AppError::InvalidInput(
            "Variant index must be 0, 1, or 2".to_string(),
        ));
    }
    let proposals = AiDesignGenerator::new().generate_layouts(&intent.parameters)?;
    let chosen = proposals.get(variant_index).ok_or_else(|| {
        AppError::OperationFailed("Layout generator returned no selected proposal".to_string())
    })?;
    ArchitectureContract::from_proposal(intent, chosen, variant_index)
}

impl ArchitectureContract {
    /// Convert one existing proposal to the v1 conceptual exchange representation.
    pub fn from_proposal(
        intent: DesignIntent,
        layout: &LayoutProposal,
        variant_index: usize,
    ) -> Result<Self> {
        intent.validate()?;
        if variant_index > 2 {
            return Err(AppError::InvalidInput(
                "Variant index must be 0, 1, or 2".to_string(),
            ));
        }

        let rooms: Vec<RoomFootprint> = layout
            .rooms
            .iter()
            .enumerate()
            .map(|(index, room)| {
                let space = intent
                    .room_program
                    .as_ref()
                    .and_then(|program| program.spaces.get(index));
                RoomFootprint {
                id: room.id,
                name: space.map_or_else(|| room.name.clone(), |entry| entry.name.clone()),
                program_space_id: space.map(|entry| entry.space_id.clone()),
                level_index: 0,
                x_mm: room.origin.x,
                y_mm: room.origin.y,
                width_mm: room.width,
                height_mm: room.height,
                area_sqm: room.area_sqm,
                }
            })
            .collect();
        let overlaps = detect_room_overlaps(&rooms);
        let requested_floors = intent.parameters.floor_count;
        let requested_area = intent.parameters.area;
        let actual_area: f64 = rooms.iter().map(|room| room.area_sqm).sum();
        let mut warnings = vec![
            "Conceptual geometry only; not construction documents or an approved CAD drawing."
                .to_string(),
            "Building-code, structural, fire, accessibility, and permitting checks were not performed."
                .to_string(),
            "USD cost is an illustrative area multiplier, not a site-specific estimate or bid."
                .to_string(),
        ];

        if intent.parameters.floor_count > 1 {
            warnings.push(format!(
                "Only one 2D level is represented; {} floors were requested.",
                intent.parameters.floor_count
            ));
        }
        if let Some(program) = &intent.room_program {
            warnings.push(
                "Named spaces are assigned to procedural footprints by input order, not by an adjacency or floor-placement solver."
                    .to_string(),
            );
            if !program.relationships.is_empty() {
                warnings.push(format!(
                    "{} adjacency/separation preferences are retained but not evaluated.",
                    program.relationships.len()
                ));
            }
            if program
                .spaces
                .iter()
                .any(|space| space.preferred_level_index.is_some())
            {
                warnings.push(
                    "Preferred floor assignments are retained but not enforced in this single-level model."
                        .to_string(),
                );
            }
            let out_of_range = program
                .spaces
                .iter()
                .zip(rooms.iter())
                .filter(|(space, room)| {
                    space
                        .min_area_sqm
                        .is_some_and(|min| room.area_sqm < min)
                        || space
                            .max_area_sqm
                            .is_some_and(|max| room.area_sqm > max)
                })
                .count();
            if out_of_range > 0 {
                warnings.push(format!(
                    "{} named spaces fall outside their requested area bounds.",
                    out_of_range
                ));
            }
            if program.requested_net_area_sqm() > requested_area {
                warnings.push(
                    "Requested net space target area exceeds the overall area target (which may include circulation)."
                        .to_string(),
                );
            }
        }
        if !intent.parameters.constraints.is_empty() {
            warnings.push("Text constraints are retained but are not mechanically enforced.".to_string());
        }
        if ((actual_area - requested_area).abs() / requested_area) > 0.10 {
            warnings.push("Proposed room area differs from requested area by more than 10%.".to_string());
        }
        if let Some(budget) = intent.parameters.budget {
            if layout.estimated_cost > budget {
                warnings.push("Illustrative cost exceeds the requested budget.".to_string());
            }
        }
        if !overlaps.is_empty() {
            warnings.push(format!(
                "{} pairs of proposed room footprints overlap and require redesign.",
                overlaps.len()
            ));
        }

        let contract = Self {
            schema_version: SCHEMA_VERSION,
            kind: CONTRACT_KIND.to_string(),
            producer: "app-architect".to_string(),
            approval_state: APPROVAL_STATE.to_string(),
            intent,
            proposal: SelectedConcept {
                id: layout.id,
                name: layout.name.clone(),
                variant_index: variant_index as u32,
                geometry_unit: GEOMETRY_UNIT.to_string(),
                represented_floors: 1,
                requested_floors,
                reported_room_area_sqm: actual_area,
                illustrative_cost_usd: layout.estimated_cost,
                heuristic_fit_score: layout.confidence_score,
                heuristic_sustainability_score: layout.sustainability_score,
            },
            rooms,
            review: ConceptReview {
                generator: "deterministic_procedural_v1".to_string(),
                room_overlap_pairs: overlaps,
                code_compliance_checked: false,
                structural_safety_checked: false,
                fabrication_ready: false,
                requires_review: true,
            },
            warnings,
        };
        contract.validate()?;
        Ok(contract)
    }

    /// Validate the v1 schema and its internal geometric assertions.
    /// A valid contract is *not* a construction-ready design.
    pub fn validate(&self) -> Result<()> {
        self.intent.validate()?;
        if self.schema_version != SCHEMA_VERSION
            || self.kind != CONTRACT_KIND
            || self.producer != "app-architect"
            || self.approval_state != APPROVAL_STATE
            || self.proposal.geometry_unit != GEOMETRY_UNIT
            || self.proposal.represented_floors != 1
            || self.proposal.requested_floors != self.intent.parameters.floor_count
            || self.proposal.variant_index > 2
            || self.review.generator != "deterministic_procedural_v1"
        {
            return Err(AppError::InvalidInput(
                "Unsupported or inconsistent architectural contract version/metadata".to_string(),
            ));
        }
        if self.review.code_compliance_checked
            || self.review.structural_safety_checked
            || self.review.fabrication_ready
            || !self.review.requires_review
        {
            return Err(AppError::InvalidInput(
                "Concept v1 cannot claim engineering approval or fabrication readiness".to_string(),
            ));
        }
        if self.proposal.name.trim().is_empty()
            || self.proposal.id.is_nil()
            || self.rooms.len() != self.intent.parameters.room_count as usize
        {
            return Err(AppError::InvalidInput(
                "Proposal name, identifier, or room count is invalid".to_string(),
            ));
        }
        for (value, label) in [
            (self.proposal.heuristic_fit_score, "fit score"),
            (self.proposal.heuristic_sustainability_score, "sustainability score"),
        ] {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                return Err(AppError::InvalidInput(format!(
                    "Proposal {} must be finite and in [0, 1]",
                    label
                )));
            }
        }
        if !self.proposal.illustrative_cost_usd.is_finite()
            || self.proposal.illustrative_cost_usd < 0.0
        {
            return Err(AppError::InvalidInput(
                "Illustrative cost must be finite and non-negative".to_string(),
            ));
        }

        let mut ids = HashSet::new();
        let mut calculated_area = 0.0;
        for (index, room) in self.rooms.iter().enumerate() {
            let intended = self
                .intent
                .room_program
                .as_ref()
                .and_then(|program| program.spaces.get(index));
            if room.program_space_id.as_deref() != intended.map(|space| space.space_id.as_str())
                || intended.is_some_and(|space| room.name != space.name)
            {
                return Err(AppError::InvalidInput(
                    "Room label/space ID does not match the saved semantic design brief"
                        .to_string(),
                ));
            }
            if room.id.is_nil()
                || !ids.insert(room.id)
                || room.name.trim().is_empty()
                || room.level_index != 0
                || !room.x_mm.is_finite()
                || !room.y_mm.is_finite()
                || !room.width_mm.is_finite()
                || !room.height_mm.is_finite()
                || room.width_mm <= 0.0
                || room.height_mm <= 0.0
                || !(room.x_mm + room.width_mm).is_finite()
                || !(room.y_mm + room.height_mm).is_finite()
            {
                return Err(AppError::InvalidInput(
                    "Room footprint contains invalid geometry, level, name, or identifier".to_string(),
                ));
            }
            let area = room.width_mm * room.height_mm / SQUARE_MM_PER_SQUARE_M;
            if !area.is_finite()
                || !room.area_sqm.is_finite()
                || (room.area_sqm - area).abs() > area.max(1.0) * 1e-8
            {
                return Err(AppError::InvalidInput(
                    "Room area does not agree with its footprint".to_string(),
                ));
            }
            calculated_area += area;
        }

        if !calculated_area.is_finite()
            || !self.proposal.reported_room_area_sqm.is_finite()
            || (calculated_area - self.proposal.reported_room_area_sqm).abs()
                > calculated_area.max(1.0) * 1e-8
        {
            return Err(AppError::InvalidInput(
                "Reported area does not agree with room geometry".to_string(),
            ));
        }

        let computed = detect_room_overlaps(&self.rooms);
        if self.review.room_overlap_pairs.len() != computed.len()
            || self
                .review
                .room_overlap_pairs
                .iter()
                .zip(computed.iter())
                .any(|(declared, actual)| {
                    declared.first_room_id != actual.first_room_id
                        || declared.second_room_id != actual.second_room_id
                        || !declared.intersection_area_sqm.is_finite()
                        || (declared.intersection_area_sqm - actual.intersection_area_sqm).abs()
                            > actual.intersection_area_sqm.max(1.0) * 1e-8
                })
        {
            return Err(AppError::InvalidInput(
                "Declared room overlaps do not match room geometry".to_string(),
            ));
        }
        Ok(())
    }
}

/// AABB checks for conceptual footprints on the same represented level.
/// Shared edges are not counted as overlaps; this is not a structural or egress check.
pub fn detect_room_overlaps(rooms: &[RoomFootprint]) -> Vec<RoomOverlap> {
    let mut overlaps = Vec::new();
    for (index, a) in rooms.iter().enumerate() {
        for b in rooms.iter().skip(index + 1) {
            if a.level_index != b.level_index {
                continue;
            }
            let width = (a.x_mm + a.width_mm).min(b.x_mm + b.width_mm)
                - a.x_mm.max(b.x_mm);
            let height = (a.y_mm + a.height_mm).min(b.y_mm + b.height_mm)
                - a.y_mm.max(b.y_mm);
            if width > 0.0 && height > 0.0 {
                overlaps.push(RoomOverlap {
                    first_room_id: a.id,
                    second_room_id: b.id,
                    intersection_area_sqm: (width * height) / SQUARE_MM_PER_SQUARE_M,
                });
            }
        }
    }
    overlaps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::DesignStyle;

    fn intent() -> DesignIntent {
        DesignIntent {
            project_name: "Test concept".to_string(),
            room_program: None,
            parameters: DesignParameters {
                style: DesignStyle::Modern,
                area: 400.0,
                floor_count: 2,
                room_count: 8,
                budget: Some(200_000.0),
                sustainability_focus: true,
                constraints: vec!["Daylight preferred".to_string()],
            },
        }
    }

    #[test]
    fn round_trip_and_handoff_warnings() {
        let contract = generate_contract(intent(), 1).expect("generate grid concept");
        assert_eq!(contract.rooms.len(), 8);
        assert_eq!(contract.proposal.represented_floors, 1);
        assert_eq!(contract.proposal.requested_floors, 2);
        assert!(contract.warnings.iter().any(|warning| warning.contains("one 2D level")));
        assert!(contract.warnings.iter().any(|warning| warning.contains("constraints")));
        assert!(!contract.review.fabrication_ready);
        let text = serde_json::to_string_pretty(&contract).expect("encode");
        let decoded: ArchitectureContract = serde_json::from_str(&text).expect("decode");
        decoded.validate().expect("contract is internally valid");
    }

    #[test]
    fn detects_true_overlaps_but_not_shared_edges() {
        let id = Uuid::new_v4();
        let a = RoomFootprint {
            id,
            name: "A".to_string(),
            program_space_id: None,
            level_index: 0,
            x_mm: 0.0,
            y_mm: 0.0,
            width_mm: 3000.0,
            height_mm: 3000.0,
            area_sqm: 9.0,
        };
        let mut b = a.clone();
        b.id = Uuid::new_v4();
        b.x_mm = 3000.0;
        assert!(detect_room_overlaps(&[a.clone(), b.clone()]).is_empty());
        b.x_mm = 2000.0;
        let collisions = detect_room_overlaps(&[a, b]);
        assert_eq!(collisions.len(), 1);
        assert!((collisions[0].intersection_area_sqm - 3.0).abs() < 1e-8);
    }

    #[test]
    fn rejects_fabricated_approval_and_geometry_tampering() {
        let mut contract = generate_contract(intent(), 1).unwrap();
        contract.review.fabrication_ready = true;
        assert!(contract.validate().is_err());
        contract.review.fabrication_ready = false;
        contract.rooms[0].width_mm = f64::NAN;
        assert!(contract.validate().is_err());
    }

    #[test]
    fn named_program_is_saved_and_discloses_unchecked_preferences() {
        use crate::brief::{
            RoomProgram, SpaceRelationship, SpaceRelationshipKind, SpaceRequirement,
        };
        let mut request = intent();
        request.parameters.room_count = 2;
        request.room_program = Some(RoomProgram {
            spaces: vec![
                SpaceRequirement {
                    space_id: "workshop".to_string(),
                    name: "Workshop".to_string(),
                    target_area_sqm: 180.0,
                    min_area_sqm: Some(150.0),
                    max_area_sqm: Some(220.0),
                    preferred_level_index: Some(1),
                },
                SpaceRequirement {
                    space_id: "office".to_string(),
                    name: "Office".to_string(),
                    target_area_sqm: 20.0,
                    min_area_sqm: Some(10.0),
                    max_area_sqm: Some(30.0),
                    preferred_level_index: None,
                },
            ],
            relationships: vec![SpaceRelationship {
                from_space_id: "workshop".to_string(),
                to_space_id: "office".to_string(),
                kind: SpaceRelationshipKind::PreferSeparate,
            }],
        });
        let contract = generate_contract(request, 1).unwrap();
        assert_eq!(contract.rooms[0].program_space_id.as_deref(), Some("workshop"));
        assert_eq!(contract.rooms[0].name, "Workshop");
        assert_eq!(contract.rooms[1].program_space_id.as_deref(), Some("office"));
        assert!(contract.warnings.iter().any(|warning| warning.contains("not evaluated")));
        assert!(contract.warnings.iter().any(|warning| warning.contains("not enforced")));
        let mut modified = contract;
        modified.rooms[0].program_space_id = Some("office".to_string());
        assert!(modified.validate().is_err());
    }

    #[test]
    fn rejects_mismatched_room_program_counts() {
        use crate::brief::{RoomProgram, SpaceRequirement};
        let mut request = intent();
        request.room_program = Some(RoomProgram {
            spaces: vec![SpaceRequirement {
                space_id: "only-one".to_string(),
                name: "Only one".to_string(),
                target_area_sqm: 15.0,
                min_area_sqm: None,
                max_area_sqm: None,
                preferred_level_index: None,
            }],
            relationships: vec![],
        });
        assert!(generate_contract(request, 1).is_err());
    }

    #[test]
    fn rejects_bad_request_and_variant() {
        let mut request = intent();
        request.project_name = "  ".to_string();
        assert!(generate_contract(request, 1).is_err());
        assert!(generate_contract(intent(), 3).is_err());
    }
}
