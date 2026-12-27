//! Source-backed concept constraint coverage; no CAD floor/adjacency solver.
//! Only observed conceptual rectangle areas can be compared with requested bands.

use super::ArchitectureContract;
use crate::brief::SpaceRelationshipKind;
use crate::core::Result;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageDisposition {
    WithinRequestedBand,
    OutsideRequestedBand,
    Unassessed,
}

#[derive(Debug, Clone, Serialize)]
pub struct SpaceCoverage {
    pub space_id: String,
    pub room_id: Uuid,
    pub assignment_basis: &'static str,
    pub target_area_sqm: f64,
    pub observed_footprint_area_sqm: f64,
    pub signed_target_gap_sqm: f64,
    pub area_disposition: CoverageDisposition,
    pub preferred_level_index: Option<u32>,
    pub floor_allocation_disposition: CoverageDisposition,
}

#[derive(Debug, Clone, Serialize)]
pub struct RelationshipCoverage {
    pub from_space_id: String,
    pub to_space_id: String,
    pub kind: SpaceRelationshipKind,
    pub disposition: CoverageDisposition,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProgramCoverageReport {
    pub report_kind: &'static str,
    pub has_named_room_program: bool,
    pub requested_floors: u32,
    pub represented_floors: u32,
    pub source_proposal_id: Uuid,
    pub spaces: Vec<SpaceCoverage>,
    pub relationships: Vec<RelationshipCoverage>,
    pub unassessed_free_text_constraints: usize,
    pub overlapping_footprint_pairs: usize,
    pub nonapproval_notice: &'static str,
}

impl ArchitectureContract {
    /// Validate first, then report *observed* areas and *unassessed* desires.
    /// A band match does not establish a functional room, adjacency, circulation,
    /// daylight, code compliance, safety, or a true floor assignment.
    pub fn program_coverage(&self) -> Result<ProgramCoverageReport> {
        self.validate()?;
        let mut spaces = Vec::new();
        let mut relationships = Vec::new();
        if let Some(program) = &self.intent.room_program {
            for (requirement, footprint) in program.spaces.iter().zip(self.rooms.iter()) {
                let within_min = requirement.min_area_sqm
                    .is_none_or(|value| footprint.area_sqm >= value);
                let within_max = requirement.max_area_sqm
                    .is_none_or(|value| footprint.area_sqm <= value);
                let area_disposition = if requirement.min_area_sqm.is_none()
                    && requirement.max_area_sqm.is_none()
                {
                    // Exact target values are goals; no acceptance tolerance was provided.
                    CoverageDisposition::Unassessed
                } else if within_min && within_max {
                    CoverageDisposition::WithinRequestedBand
                } else {
                    CoverageDisposition::OutsideRequestedBand
                };
                spaces.push(SpaceCoverage {
                    space_id: requirement.space_id.clone(),
                    room_id: footprint.id,
                    assignment_basis: "ordinal_only_no_constraint_solution",
                    target_area_sqm: requirement.target_area_sqm,
                    observed_footprint_area_sqm: footprint.area_sqm,
                    signed_target_gap_sqm: footprint.area_sqm - requirement.target_area_sqm,
                    area_disposition,
                    preferred_level_index: requirement.preferred_level_index,
                    floor_allocation_disposition: CoverageDisposition::Unassessed,
                });
            }
            for relationship in &program.relationships {
                relationships.push(RelationshipCoverage {
                    from_space_id: relationship.from_space_id.clone(),
                    to_space_id: relationship.to_space_id.clone(),
                    kind: relationship.kind,
                    disposition: CoverageDisposition::Unassessed,
                });
            }
        }
        Ok(ProgramCoverageReport {
            report_kind: "concept_constraint_coverage_v0_unapproved",
            has_named_room_program: self.intent.room_program.is_some(),
            requested_floors: self.intent.parameters.floor_count,
            represented_floors: self.proposal.represented_floors,
            source_proposal_id: self.proposal.id,
            spaces,
            relationships,
            unassessed_free_text_constraints: self.intent.parameters.constraints.len(),
            overlapping_footprint_pairs: self.review.room_overlap_pairs.len(),
            nonapproval_notice: "Area bands are arithmetic comparisons only. Floor allocation, adjacency, circulation, safety, daylight and legal compliance were not solved or approved.",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{DesignParameters, DesignStyle};
    use crate::brief::{RoomProgram, SpaceRelationship, SpaceRequirement};
    use crate::contract::{generate_contract, DesignIntent};

    fn intent() -> DesignIntent {
        DesignIntent {
            project_name: "Coverage fixture".to_string(),
            parameters: DesignParameters {
                style: DesignStyle::Modern,
                area: 200.0,
                floor_count: 2,
                room_count: 2,
                budget: None,
                sustainability_focus: false,
                constraints: vec!["Daylight desired".to_string()],
            },
            room_program: Some(RoomProgram {
                spaces: vec![
                    SpaceRequirement {
                        space_id: "work".to_string(),
                        name: "Work".to_string(),
                        target_area_sqm: 70.0,
                        min_area_sqm: Some(60.0),
                        max_area_sqm: Some(80.0),
                        preferred_level_index: Some(1),
                    },
                    SpaceRequirement {
                        space_id: "rest".to_string(),
                        name: "Rest".to_string(),
                        target_area_sqm: 40.0,
                        min_area_sqm: None,
                        max_area_sqm: None,
                        preferred_level_index: Some(0),
                    },
                ],
                relationships: vec![SpaceRelationship {
                    from_space_id: "work".to_string(),
                    to_space_id: "rest".to_string(),
                    kind: SpaceRelationshipKind::PreferAdjacent,
                }],
            }),
        }
    }

    #[test]
    fn preserves_lineage_but_does_not_claim_floor_or_relationship_compliance() {
        let contract = generate_contract(intent(), 1).unwrap();
        let report = contract.program_coverage().unwrap();
        assert_eq!(report.report_kind, "concept_constraint_coverage_v0_unapproved");
        assert!(report.has_named_room_program);
        assert_eq!(report.spaces.len(), 2);
        assert_eq!(report.spaces[0].space_id, "work");
        assert_eq!(report.spaces[0].room_id, contract.rooms[0].id);
        assert_eq!(report.spaces[0].assignment_basis, "ordinal_only_no_constraint_solution");
        assert_eq!(report.spaces[0].floor_allocation_disposition, CoverageDisposition::Unassessed);
        assert_eq!(report.spaces[1].area_disposition, CoverageDisposition::Unassessed);
        assert_eq!(report.relationships.len(), 1);
        assert_eq!(report.relationships[0].disposition, CoverageDisposition::Unassessed);
        assert_eq!(report.unassessed_free_text_constraints, 1);
        assert_eq!(report.represented_floors, 1);
        assert_eq!(report.requested_floors, 2);
    }

    #[test]
    fn area_outside_user_band_is_reported_without_geometry_rewriting() {
        let mut contract = generate_contract(intent(), 1).unwrap();
        let observed = contract.rooms[0].area_sqm;
        let program = contract.intent.room_program.as_mut().unwrap();
        program.spaces[0].target_area_sqm = observed * 3.0;
        program.spaces[0].min_area_sqm = Some(observed * 2.0);
        program.spaces[0].max_area_sqm = Some(observed * 4.0);
        let report = contract.program_coverage().unwrap();
        assert_eq!(report.spaces[0].area_disposition, CoverageDisposition::OutsideRequestedBand);
        assert_eq!(contract.rooms[0].area_sqm, observed);
    }

    #[test]
    fn legacy_intent_gets_no_fabricated_named_space_coverage() {
        let mut legacy = intent();
        legacy.room_program = None;
        let report = generate_contract(legacy, 1).unwrap().program_coverage().unwrap();
        assert!(!report.has_named_room_program);
        assert!(report.spaces.is_empty());
        assert!(report.relationships.is_empty());
    }

    #[test]
    fn malformed_contract_cannot_produce_clean_coverage() {
        let mut contract = generate_contract(intent(), 1).unwrap();
        contract.review.fabrication_ready = true;
        assert!(contract.program_coverage().is_err());
    }
}
