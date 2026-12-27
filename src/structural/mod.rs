// Structural Integrity Analysis Module
// Performs structural analysis, load calculations, and building code compliance

use crate::core::{AppError, Point2D, Point3D, Result};
use crate::drafting::{Drawing2D, Element2D, Line};
use crate::materials::Material;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Building codes for structural analysis
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BuildingCode {
    IBC2021,
    ASCE710,
    Eurocode,
    Custom(String),
}

/// Load types for structural analysis
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LoadType {
    DeadLoad,    // Permanent loads (weight of structure)
    LiveLoad,    // Temporary loads (occupants, furniture)
    WindLoad,    // Wind pressure
    SeismicLoad, // Earthquake forces
    SnowLoad,    // Snow accumulation
    RainLoad,    // Rain water weight
}

impl std::fmt::Display for LoadType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadType::DeadLoad => write!(f, "Dead Load"),
            LoadType::LiveLoad => write!(f, "Live Load"),
            LoadType::WindLoad => write!(f, "Wind Load"),
            LoadType::SeismicLoad => write!(f, "Seismic Load"),
            LoadType::SnowLoad => write!(f, "Snow Load"),
            LoadType::RainLoad => write!(f, "Rain Load"),
        }
    }
}

/// Structural element types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StructuralElement {
    Beam(Beam),
    Column(Column),
    Wall(Wall),
    Slab(Slab),
    Foundation(Foundation),
}

impl StructuralElement {
    /// Get beam reference if this is a beam element
    pub fn as_beam(&self) -> Option<&Beam> {
        match self {
            StructuralElement::Beam(beam) => Some(beam),
            _ => None,
        }
    }

    /// Get the ID of this structural element
    pub fn id(&self) -> Uuid {
        match self {
            StructuralElement::Beam(beam) => beam.id,
            StructuralElement::Column(column) => column.id,
            StructuralElement::Wall(wall) => wall.id,
            StructuralElement::Slab(slab) => slab.id,
            StructuralElement::Foundation(foundation) => foundation.id,
        }
    }
}

/// Beam element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beam {
    pub id: Uuid,
    pub start_point: Point3D,
    pub end_point: Point3D,
    pub cross_section: CrossSection,
    pub material: Material,
    pub supports: Vec<Support>,
}

/// Column element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub id: Uuid,
    pub base_point: Point3D,
    pub height: f64,
    pub cross_section: CrossSection,
    pub material: Material,
    pub base_support: Support,
}

/// Wall element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wall {
    pub id: Uuid,
    pub start_point: Point3D,
    pub end_point: Point3D,
    pub height: f64,
    pub thickness: f64,
    pub material: Material,
}

/// Slab element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slab {
    pub id: Uuid,
    pub corners: Vec<Point3D>,
    pub thickness: f64,
    pub material: Material,
}

/// Foundation element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Foundation {
    pub id: Uuid,
    pub footprint: Vec<Point3D>,
    pub depth: f64,
    pub material: Material,
    pub foundation_type: FoundationType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FoundationType {
    SpreadFooting,
    Pile,
    Mat,
    Caisson,
}

/// Cross-section shapes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CrossSection {
    Rectangular {
        width: f64,
        height: f64,
    },
    Circular {
        diameter: f64,
    },
    IBeam {
        flange_width: f64,
        flange_thickness: f64,
        web_height: f64,
        web_thickness: f64,
    },
    CChannel {
        width: f64,
        height: f64,
        thickness: f64,
    },
}

/// Support conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Support {
    Fixed,
    Pinned,
    Roller,
    Free,
}

/// Load case
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadCase {
    pub id: Uuid,
    pub name: String,
    pub loads: Vec<Load>,
    pub load_combination_factor: f64,
}

/// Individual load
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Load {
    pub load_type: LoadType,
    pub magnitude: f64, // Force in Newtons or moment in N*m
    pub position: Point3D,
    pub direction: LoadDirection,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum LoadDirection {
    X,
    Y,
    Z, // Axial directions
    Mx,
    My,
    Mz, // Moments
}

/// Analysis results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub element_id: Uuid,
    pub max_stress: f64,
    pub max_deflection: f64,
    pub safety_factor: f64,
    pub utilization_ratio: f64,
    pub status: AnalysisStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AnalysisStatus {
    Pass,
    Warning,
    Fail,
}

/// Load-bearing element identification system
pub struct LoadBearingIdentifier {
    pub min_wall_thickness_load_bearing: f64, // Minimum thickness for load-bearing walls (mm)
    pub min_column_spacing: f64,              // Minimum spacing between columns (mm)
    pub max_beam_span: f64, // Maximum span for beams without intermediate support (mm)
}

/// Results of load-bearing element identification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadBearingAnalysis {
    pub load_bearing_walls: Vec<StructuralWall>,
    pub non_load_bearing_walls: Vec<StructuralWall>,
    pub potential_columns: Vec<Point2D>,
    pub potential_beams: Vec<StructuralBeam>,
    pub confidence_score: f64,
}

/// Simplified structural wall representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralWall {
    pub start_point: Point3D,
    pub end_point: Point3D,
    pub thickness: f64,
    pub is_load_bearing: bool,
    pub material: Material,
}

/// Simplified structural beam representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralBeam {
    pub start_point: Point3D,
    pub end_point: Point3D,
    pub cross_section: CrossSection,
    pub material: Material,
}

/// Structural integrity validation system
pub struct StructuralIntegrityValidator {
    pub building_code: BuildingCode,
    pub safety_factors: SafetyFactors,
    pub soil_bearing_capacity: f64, // kPa
    pub wind_speed: f64,            // m/s
    pub seismic_zone: SeismicZone,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum SeismicZone {
    None,
    Low,
    Moderate,
    High,
    VeryHigh,
}

impl Default for StructuralIntegrityValidator {
    fn default() -> Self {
        Self {
            building_code: BuildingCode::IBC2021,
            safety_factors: SafetyFactors::default(),
            soil_bearing_capacity: 200.0, // kPa (typical for medium soil)
            wind_speed: 45.0,             // m/s (100 mph)
            seismic_zone: SeismicZone::Moderate,
        }
    }
}

impl StructuralIntegrityValidator {
    pub fn new(
        building_code: BuildingCode,
        soil_bearing_capacity: f64,
        wind_speed: f64,
        seismic_zone: SeismicZone,
    ) -> Self {
        Self {
            building_code,
            safety_factors: SafetyFactors::default(),
            soil_bearing_capacity,
            wind_speed,
            seismic_zone,
        }
    }

    /// Perform comprehensive structural integrity validation
    pub fn validate_integrity(
        &self,
        elements: &[StructuralElement],
        analysis_results: &[AnalysisResult],
    ) -> Result<IntegrityValidationReport> {
        let mut overall_status = IntegrityStatus::Pass;
        let mut element_validations = Vec::new();
        let mut system_checks = Vec::new();

        // Validate individual elements
        for (element, result) in elements.iter().zip(analysis_results.iter()) {
            let element_validation = self.validate_element(element, result)?;
            element_validations.push(element_validation.clone());

            if element_validation.status == IntegrityStatus::Fail {
                overall_status = IntegrityStatus::Fail;
            } else if element_validation.status == IntegrityStatus::Warning
                && overall_status == IntegrityStatus::Pass
            {
                overall_status = IntegrityStatus::Warning;
            }
        }

        // Perform system-level checks
        system_checks.extend(self.check_stability(elements)?);
        system_checks.extend(self.check_load_path(elements)?);
        system_checks.extend(self.check_redundancy(elements)?);

        // Update overall status based on system checks
        for check in &system_checks {
            if check.status == IntegrityStatus::Fail {
                overall_status = IntegrityStatus::Fail;
            } else if check.status == IntegrityStatus::Warning
                && overall_status == IntegrityStatus::Pass
            {
                overall_status = IntegrityStatus::Warning;
            }
        }

        // Generate recommendations before moving vectors
        let recommendations = self.generate_recommendations(&element_validations, &system_checks);

        Ok(IntegrityValidationReport {
            overall_status,
            element_validations,
            system_checks,
            recommendations,
        })
    }

    /// Validate individual structural element
    fn validate_element(
        &self,
        element: &StructuralElement,
        result: &AnalysisResult,
    ) -> Result<ElementValidation> {
        let mut checks = Vec::new();
        let mut status = IntegrityStatus::Pass;

        // Basic stress check
        if result.utilization_ratio > 1.0 {
            checks.push(ValidationCheck {
                check_type: CheckType::Stress,
                description: "Stress exceeds allowable limits".to_string(),
                value: result.utilization_ratio,
                limit: 1.0,
                status: IntegrityStatus::Fail,
            });
            status = IntegrityStatus::Fail;
        } else if result.utilization_ratio > 0.9 {
            checks.push(ValidationCheck {
                check_type: CheckType::Stress,
                description: "Stress near allowable limits".to_string(),
                value: result.utilization_ratio,
                limit: 1.0,
                status: IntegrityStatus::Warning,
            });
            if status == IntegrityStatus::Pass {
                status = IntegrityStatus::Warning;
            }
        }

        // Element-specific validations
        match element {
            StructuralElement::Beam(beam) => {
                checks.extend(self.validate_beam(beam, result)?);
            }
            StructuralElement::Column(column) => {
                checks.extend(self.validate_column(column, result)?);
            }
            StructuralElement::Wall(wall) => {
                checks.extend(self.validate_wall(wall, result)?);
            }
            StructuralElement::Foundation(foundation) => {
                checks.extend(self.validate_foundation(foundation)?);
            }
            StructuralElement::Slab(slab) => {
                checks.extend(self.validate_slab(slab, result)?);
            }
        }

        // Update status based on checks
        for check in &checks {
            if check.status == IntegrityStatus::Fail {
                status = IntegrityStatus::Fail;
            } else if check.status == IntegrityStatus::Warning && status == IntegrityStatus::Pass {
                status = IntegrityStatus::Warning;
            }
        }

        Ok(ElementValidation {
            element_id: result.element_id,
            element_type: self.element_type_name(element),
            status,
            checks,
        })
    }

    /// Validate beam-specific requirements
    fn validate_beam(&self, beam: &Beam, result: &AnalysisResult) -> Result<Vec<ValidationCheck>> {
        let mut checks = Vec::new();
        let length = beam.start_point.distance(&beam.end_point);

        // Deflection check (L/360 for beams)
        let max_deflection = length / 360.0;
        if result.max_deflection > max_deflection {
            checks.push(ValidationCheck {
                check_type: CheckType::Deflection,
                description: format!(
                    "Beam deflection exceeds L/360 limit ({:.0}mm)",
                    max_deflection
                ),
                value: result.max_deflection,
                limit: max_deflection,
                status: IntegrityStatus::Fail,
            });
        }

        // Span-to-depth ratio check
        let depth = match beam.cross_section {
            CrossSection::Rectangular { height, .. } => height,
            CrossSection::IBeam {
                flange_thickness,
                web_height,
                ..
            } => flange_thickness * 2.0 + web_height,
            _ => 0.0,
        };

        if depth > 0.0 {
            let span_depth_ratio = length / depth;
            let max_ratio = 20.0; // Typical limit for beams
            if span_depth_ratio > max_ratio {
                checks.push(ValidationCheck {
                    check_type: CheckType::Geometry,
                    description: "Span-to-depth ratio too high".to_string(),
                    value: span_depth_ratio,
                    limit: max_ratio,
                    status: IntegrityStatus::Warning,
                });
            }
        }

        Ok(checks)
    }

    /// Validate column-specific requirements
    fn validate_column(
        &self,
        column: &Column,
        _result: &AnalysisResult,
    ) -> Result<Vec<ValidationCheck>> {
        let mut checks = Vec::new();

        // Slenderness ratio check (KL/r ≤ 200 for steel, 22 for concrete)
        let radius_of_gyration = match column.cross_section {
            CrossSection::Rectangular { width, height } => {
                width.min(height) / (2.0 * (2.0_f64).sqrt())
            }
            CrossSection::Circular { diameter } => diameter / 4.0,
            _ => 0.0,
        };

        if radius_of_gyration > 0.0 {
            let slenderness_ratio = (column.height * 1000.0) / radius_of_gyration; // Convert to mm
            let max_ratio = match column.material.category {
                crate::materials::MaterialCategory::Steel => 200.0,
                crate::materials::MaterialCategory::Concrete => 22.0,
                _ => 50.0,
            };

            if slenderness_ratio > max_ratio {
                checks.push(ValidationCheck {
                    check_type: CheckType::Stability,
                    description: "Column slenderness ratio exceeds limit".to_string(),
                    value: slenderness_ratio,
                    limit: max_ratio,
                    status: IntegrityStatus::Fail,
                });
            }
        }

        Ok(checks)
    }

    /// Validate wall-specific requirements
    fn validate_wall(&self, wall: &Wall, _result: &AnalysisResult) -> Result<Vec<ValidationCheck>> {
        let mut checks = Vec::new();
        let length = wall.start_point.distance(&wall.end_point);

        // Aspect ratio check (height/length)
        let aspect_ratio = wall.height / length;
        if aspect_ratio > 4.0 {
            checks.push(ValidationCheck {
                check_type: CheckType::Geometry,
                description: "Wall aspect ratio too high (may be unstable)".to_string(),
                value: aspect_ratio,
                limit: 4.0,
                status: IntegrityStatus::Warning,
            });
        }

        // Minimum thickness check
        let min_thickness = 100.0; // mm
        if wall.thickness < min_thickness {
            checks.push(ValidationCheck {
                check_type: CheckType::Geometry,
                description: "Wall thickness below minimum".to_string(),
                value: wall.thickness,
                limit: min_thickness,
                status: IntegrityStatus::Fail,
            });
        }

        Ok(checks)
    }

    /// Validate foundation requirements
    fn validate_foundation(&self, foundation: &Foundation) -> Result<Vec<ValidationCheck>> {
        let mut checks = Vec::new();

        // Calculate foundation area
        let area = Self::calculate_polygon_area(&foundation.footprint)?;

        // Bearing capacity check (load per unit area)
        let required_capacity = foundation.material.density * foundation.depth * 9.81 / area; // kPa
        if required_capacity > self.soil_bearing_capacity {
            checks.push(ValidationCheck {
                check_type: CheckType::Foundation,
                description: "Foundation bearing capacity inadequate".to_string(),
                value: required_capacity,
                limit: self.soil_bearing_capacity,
                status: IntegrityStatus::Fail,
            });
        }

        // Minimum depth check
        let min_depth = 600.0; // mm
        if foundation.depth < min_depth {
            checks.push(ValidationCheck {
                check_type: CheckType::Foundation,
                description: "Foundation depth below minimum".to_string(),
                value: foundation.depth,
                limit: min_depth,
                status: IntegrityStatus::Warning,
            });
        }

        Ok(checks)
    }

    /// Validate slab requirements
    fn validate_slab(&self, slab: &Slab, _result: &AnalysisResult) -> Result<Vec<ValidationCheck>> {
        let mut checks = Vec::new();

        // Minimum thickness check
        let min_thickness = 75.0; // mm for typical slabs
        if slab.thickness < min_thickness {
            checks.push(ValidationCheck {
                check_type: CheckType::Geometry,
                description: "Slab thickness below minimum".to_string(),
                value: slab.thickness,
                limit: min_thickness,
                status: IntegrityStatus::Fail,
            });
        }

        Ok(checks)
    }

    /// Check overall structural stability
    fn check_stability(&self, elements: &[StructuralElement]) -> Result<Vec<SystemCheck>> {
        let mut checks = Vec::new();

        // Check for adequate foundation
        let has_foundation = elements
            .iter()
            .any(|e| matches!(e, StructuralElement::Foundation(_)));
        if !has_foundation {
            checks.push(SystemCheck {
                check_type: SystemCheckType::Stability,
                description: "No foundation elements found".to_string(),
                status: IntegrityStatus::Fail,
            });
        }

        // Check for lateral stability (walls or bracing)
        let has_lateral_elements = elements
            .iter()
            .any(|e| matches!(e, StructuralElement::Wall(_)));
        if !has_lateral_elements {
            checks.push(SystemCheck {
                check_type: SystemCheckType::Stability,
                description: "No lateral stability elements (walls) found".to_string(),
                status: IntegrityStatus::Warning,
            });
        }

        Ok(checks)
    }

    /// Check load path continuity
    fn check_load_path(&self, elements: &[StructuralElement]) -> Result<Vec<SystemCheck>> {
        let mut checks = Vec::new();

        // Check for continuous load path from roof to foundation
        let has_beams_slabs = elements
            .iter()
            .any(|e| matches!(e, StructuralElement::Beam(_) | StructuralElement::Slab(_)));
        let has_columns = elements
            .iter()
            .any(|e| matches!(e, StructuralElement::Column(_)));
        let has_foundations = elements
            .iter()
            .any(|e| matches!(e, StructuralElement::Foundation(_)));

        if !has_beams_slabs {
            checks.push(SystemCheck {
                check_type: SystemCheckType::LoadPath,
                description: "No horizontal elements (beams/slabs) for load distribution"
                    .to_string(),
                status: IntegrityStatus::Warning,
            });
        }

        if !has_columns {
            checks.push(SystemCheck {
                check_type: SystemCheckType::LoadPath,
                description: "No vertical elements (columns) for load transfer".to_string(),
                status: IntegrityStatus::Fail,
            });
        }

        if !has_foundations {
            checks.push(SystemCheck {
                check_type: SystemCheckType::LoadPath,
                description: "No foundation elements for load bearing".to_string(),
                status: IntegrityStatus::Fail,
            });
        }

        Ok(checks)
    }

    /// Check structural redundancy
    fn check_redundancy(&self, elements: &[StructuralElement]) -> Result<Vec<SystemCheck>> {
        let mut checks = Vec::new();

        // Count different element types
        let beam_count = elements
            .iter()
            .filter(|e| matches!(e, StructuralElement::Beam(_)))
            .count();
        let column_count = elements
            .iter()
            .filter(|e| matches!(e, StructuralElement::Column(_)))
            .count();

        if beam_count < 2 {
            checks.push(SystemCheck {
                check_type: SystemCheckType::Redundancy,
                description: "Low redundancy in horizontal elements".to_string(),
                status: IntegrityStatus::Warning,
            });
        }

        if column_count < 3 {
            checks.push(SystemCheck {
                check_type: SystemCheckType::Redundancy,
                description: "Low redundancy in vertical elements".to_string(),
                status: IntegrityStatus::Warning,
            });
        }

        Ok(checks)
    }

    /// Generate recommendations based on validation results
    fn generate_recommendations(
        &self,
        element_validations: &[ElementValidation],
        system_checks: &[SystemCheck],
    ) -> Vec<String> {
        let mut recommendations = Vec::new();

        // Check for common issues and provide recommendations
        let failed_elements = element_validations
            .iter()
            .filter(|v| v.status == IntegrityStatus::Fail)
            .count();
        if failed_elements > 0 {
            recommendations.push(format!(
                "{} elements failed validation - review sizing and materials",
                failed_elements
            ));
        }

        let stability_issues = system_checks
            .iter()
            .filter(|c| {
                c.check_type == SystemCheckType::Stability && c.status == IntegrityStatus::Fail
            })
            .count();
        if stability_issues > 0 {
            recommendations.push("Add foundation elements for stability".to_string());
        }

        let load_path_issues = system_checks
            .iter()
            .filter(|c| {
                c.check_type == SystemCheckType::LoadPath && c.status == IntegrityStatus::Fail
            })
            .count();
        if load_path_issues > 0 {
            recommendations.push("Ensure continuous load path from roof to foundation".to_string());
        }

        if recommendations.is_empty() {
            recommendations
                .push("Structure appears to meet basic integrity requirements".to_string());
        }

        recommendations
    }

    /// Calculate polygon area using shoelace formula
    fn calculate_polygon_area(points: &[Point3D]) -> Result<f64> {
        if points.len() < 3 {
            return Err(AppError::InvalidInput(
                "Polygon must have at least 3 points".to_string(),
            ));
        }

        let mut area = 0.0;
        let n = points.len();

        for i in 0..n {
            let j = (i + 1) % n;
            area += points[i].x * points[j].y;
            area -= points[j].x * points[i].y;
        }

        Ok(area.abs() / 2.0)
    }

    /// Get element type name for reporting
    fn element_type_name(&self, element: &StructuralElement) -> String {
        match element {
            StructuralElement::Beam(_) => "Beam".to_string(),
            StructuralElement::Column(_) => "Column".to_string(),
            StructuralElement::Wall(_) => "Wall".to_string(),
            StructuralElement::Slab(_) => "Slab".to_string(),
            StructuralElement::Foundation(_) => "Foundation".to_string(),
        }
    }
}

/// Validation check types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CheckType {
    Stress,
    Deflection,
    Stability,
    Geometry,
    Foundation,
}

/// System check types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SystemCheckType {
    Stability,
    LoadPath,
    Redundancy,
}

/// Integrity validation status
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum IntegrityStatus {
    Pass,
    Warning,
    Fail,
}

impl std::fmt::Display for IntegrityStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegrityStatus::Pass => write!(f, "Pass"),
            IntegrityStatus::Warning => write!(f, "Warning"),
            IntegrityStatus::Fail => write!(f, "Fail"),
        }
    }
}

/// Individual validation check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationCheck {
    pub check_type: CheckType,
    pub description: String,
    pub value: f64,
    pub limit: f64,
    pub status: IntegrityStatus,
}

/// Element validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementValidation {
    pub element_id: Uuid,
    pub element_type: String,
    pub status: IntegrityStatus,
    pub checks: Vec<ValidationCheck>,
}

/// System-level check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemCheck {
    pub check_type: SystemCheckType,
    pub description: String,
    pub status: IntegrityStatus,
}

/// Comprehensive integrity validation report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrityValidationReport {
    pub overall_status: IntegrityStatus,
    pub element_validations: Vec<ElementValidation>,
    pub system_checks: Vec<SystemCheck>,
    pub recommendations: Vec<String>,
}

impl Default for LoadBearingIdentifier {
    fn default() -> Self {
        Self {
            min_wall_thickness_load_bearing: 200.0, // 200mm thick walls are typically load-bearing
            min_column_spacing: 3000.0,             // 3m spacing typical for columns
            max_beam_span: 6000.0,                  // 6m max span for beams
        }
    }
}

impl LoadBearingIdentifier {
    pub fn new(min_wall_thickness: f64, min_column_spacing: f64, max_beam_span: f64) -> Self {
        Self {
            min_wall_thickness_load_bearing: min_wall_thickness,
            min_column_spacing,
            max_beam_span,
        }
    }

    /// Identify load-bearing elements from 2D architectural drawings
    pub fn identify_from_drawing(&self, drawing: &Drawing2D) -> Result<LoadBearingAnalysis> {
        let mut load_bearing_walls = Vec::new();
        let mut non_load_bearing_walls = Vec::new();
        let mut potential_columns = Vec::new();
        let mut potential_beams = Vec::new();

        // Analyze each element in the drawing
        for element in &drawing.elements {
            match element {
                Element2D::Line(line) => {
                    self.analyze_line_for_structure(
                        line,
                        &mut load_bearing_walls,
                        &mut non_load_bearing_walls,
                    );
                }
                Element2D::Rectangle(rect) => {
                    // Rectangles in architectural drawings often represent walls
                    self.analyze_rectangle_for_structure(
                        rect,
                        &mut load_bearing_walls,
                        &mut non_load_bearing_walls,
                    );
                }
                Element2D::Circle(circle) => {
                    // Circles might represent columns in plan view
                    potential_columns.push(circle.center.clone());
                }
                _ => {
                    // Other elements are not analyzed for load-bearing capacity
                }
            }
        }

        // Identify potential beam locations (horizontal elements spanning between supports)
        self.identify_beam_locations(
            &load_bearing_walls,
            &potential_columns,
            &mut potential_beams,
        );

        let confidence_score =
            self.calculate_confidence_score(&load_bearing_walls, &potential_columns);

        Ok(LoadBearingAnalysis {
            load_bearing_walls,
            non_load_bearing_walls,
            potential_columns,
            potential_beams,
            confidence_score,
        })
    }

    /// Analyze a line element for potential structural function
    fn analyze_line_for_structure(
        &self,
        line: &Line,
        load_bearing: &mut Vec<StructuralWall>,
        non_load_bearing: &mut Vec<StructuralWall>,
    ) {
        // Lines in architectural drawings typically represent wall centerlines
        // We can't determine thickness from a simple line, so we use heuristics
        let length = line.start.distance(&line.end);

        // Long continuous lines are more likely to be load-bearing
        if length > 3000.0 {
            // Longer than 3m
            load_bearing.push(StructuralWall {
                start_point: Point3D::new(line.start.x, line.start.y, 0.0),
                end_point: Point3D::new(line.end.x, line.end.y, 0.0),
                thickness: self.min_wall_thickness_load_bearing,
                is_load_bearing: true,
                material: Material::new(
                    "Concrete",
                    crate::materials::MaterialCategory::Concrete,
                    2400.0,
                ),
            });
        } else {
            non_load_bearing.push(StructuralWall {
                start_point: Point3D::new(line.start.x, line.start.y, 0.0),
                end_point: Point3D::new(line.end.x, line.end.y, 0.0),
                thickness: 100.0, // Assume thinner partition wall
                is_load_bearing: false,
                material: Material::new(
                    "Drywall",
                    crate::materials::MaterialCategory::Finishing,
                    800.0,
                ),
            });
        }
    }

    /// Analyze a rectangle element for potential structural function
    fn analyze_rectangle_for_structure(
        &self,
        rect: &crate::drafting::Rectangle,
        load_bearing: &mut Vec<StructuralWall>,
        non_load_bearing: &mut Vec<StructuralWall>,
    ) {
        // Calculate wall thickness based on rectangle dimensions
        let thickness = rect.width.min(rect.height);
        let center_x = rect.top_left.x + rect.width / 2.0;
        let center_y = rect.top_left.y + rect.height / 2.0;

        if thickness >= self.min_wall_thickness_load_bearing {
            load_bearing.push(StructuralWall {
                start_point: Point3D::new(center_x, center_y, 0.0),
                end_point: Point3D::new(center_x + rect.width, center_y, 0.0),
                thickness,
                is_load_bearing: true,
                material: Material::new(
                    "Concrete",
                    crate::materials::MaterialCategory::Concrete,
                    2400.0,
                ),
            });
        } else {
            non_load_bearing.push(StructuralWall {
                start_point: Point3D::new(center_x, center_y, 0.0),
                end_point: Point3D::new(center_x + rect.width, center_y, 0.0),
                thickness,
                is_load_bearing: false,
                material: Material::new(
                    "Drywall",
                    crate::materials::MaterialCategory::Finishing,
                    800.0,
                ),
            });
        }
    }

    /// Identify potential beam locations based on wall and column layout
    fn identify_beam_locations(
        &self,
        _walls: &[StructuralWall],
        columns: &[Point2D],
        beams: &mut Vec<StructuralBeam>,
    ) {
        // Simple heuristic: beams span between columns or along walls
        for i in 0..columns.len() {
            for j in (i + 1)..columns.len() {
                let distance = ((columns[i].x - columns[j].x).powi(2)
                    + (columns[i].y - columns[j].y).powi(2))
                .sqrt();
                if distance <= self.max_beam_span {
                    beams.push(StructuralBeam {
                        start_point: Point3D::new(columns[i].x, columns[i].y, 0.0),
                        end_point: Point3D::new(columns[j].x, columns[j].y, 0.0),
                        cross_section: CrossSection::Rectangular {
                            width: 200.0,
                            height: 400.0,
                        },
                        material: Material::new(
                            "Concrete",
                            crate::materials::MaterialCategory::Concrete,
                            2400.0,
                        ),
                    });
                }
            }
        }
    }

    /// Calculate confidence score for the analysis (0.0 to 1.0)
    fn calculate_confidence_score(&self, walls: &[StructuralWall], columns: &[Point2D]) -> f64 {
        let wall_score = if walls.len() > 0 { 0.6 } else { 0.0 };
        let column_score = if columns.len() > 2 { 0.4 } else { 0.0 };
        wall_score + column_score
    }
}

impl std::fmt::Display for BuildingCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildingCode::IBC2021 => write!(f, "IBC 2021"),
            BuildingCode::ASCE710 => write!(f, "ASCE 7-10"),
            BuildingCode::Eurocode => write!(f, "Eurocode"),
            BuildingCode::Custom(name) => write!(f, "{}", name),
        }
    }
}

/// Structural analysis engine
pub struct StructuralAnalyzer {
    pub building_code: BuildingCode,
    pub safety_factors: SafetyFactors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyFactors {
    pub dead_load: f64,
    pub live_load: f64,
    pub wind_load: f64,
    pub seismic_load: f64,
}

impl Default for SafetyFactors {
    fn default() -> Self {
        Self {
            dead_load: 1.2,
            live_load: 1.6,
            wind_load: 1.0,
            seismic_load: 1.0,
        }
    }
}

impl StructuralAnalyzer {
    pub fn new(building_code: BuildingCode) -> Self {
        Self {
            building_code,
            safety_factors: SafetyFactors::default(),
        }
    }

    /// Calculate dead load for an element
    pub fn calculate_dead_load(&self, element: &StructuralElement) -> Result<f64> {
        match element {
            StructuralElement::Beam(beam) => {
                let volume = beam.cross_section.area() * beam.start_point.distance(&beam.end_point);
                let density = beam.material.density;
                Ok(volume * density * 9.81) // Convert to weight (N)
            }
            StructuralElement::Column(column) => {
                let volume = column.cross_section.area() * column.height;
                let density = column.material.density;
                Ok(volume * density * 9.81)
            }
            StructuralElement::Wall(wall) => {
                let length = wall.start_point.distance(&wall.end_point);
                let volume = length * wall.height * wall.thickness;
                let density = wall.material.density;
                Ok(volume * density * 9.81)
            }
            StructuralElement::Slab(slab) => {
                let area = Self::calculate_polygon_area(&slab.corners)?;
                let volume = area * slab.thickness;
                let density = slab.material.density;
                Ok(volume * density * 9.81)
            }
            StructuralElement::Foundation(foundation) => {
                let area = Self::calculate_polygon_area(&foundation.footprint)?;
                let volume = area * foundation.depth;
                let density = foundation.material.density;
                Ok(volume * density * 9.81)
            }
        }
    }

    /// Calculate live load based on building code
    pub fn calculate_live_load(&self, area_type: AreaType, area: f64) -> f64 {
        match (&self.building_code, area_type) {
            (BuildingCode::IBC2021, AreaType::Residential) => 1.92 * area, // 40 psf
            (BuildingCode::IBC2021, AreaType::Office) => 2.40 * area,      // 50 psf
            (BuildingCode::IBC2021, AreaType::Retail) => 4.79 * area,      // 100 psf
            (BuildingCode::IBC2021, AreaType::Storage) => 4.79 * area,     // 100 psf
            _ => 2.40 * area,                                              // Default 50 psf
        }
    }

    /// Analyze beam for bending stress
    pub fn analyze_beam(&self, beam: &Beam, loads: &[Load]) -> Result<AnalysisResult> {
        // Calculate maximum moment
        let _length = beam.start_point.distance(&beam.end_point);
        let max_moment = self.calculate_max_moment(beam, loads)?;

        // Calculate section modulus
        let section_modulus = beam.cross_section.section_modulus()?;

        // Calculate maximum stress
        let max_stress = max_moment / section_modulus;

        // Get allowable stress from material
        let allowable_stress = beam.material.strength.unwrap_or(250.0); // Default 250 MPa

        // Calculate safety factor
        let safety_factor = allowable_stress / max_stress;

        // Calculate utilization ratio
        let utilization_ratio = max_stress / allowable_stress;

        let status = if utilization_ratio > 1.0 {
            AnalysisStatus::Fail
        } else if utilization_ratio > 0.9 {
            AnalysisStatus::Warning
        } else {
            AnalysisStatus::Pass
        };

        Ok(AnalysisResult {
            element_id: beam.id,
            max_stress,
            max_deflection: 0.0, // Placeholder
            safety_factor,
            utilization_ratio,
            status,
        })
    }

    /// Calculate maximum moment in beam
    fn calculate_max_moment(&self, beam: &Beam, loads: &[Load]) -> Result<f64> {
        // Simplified calculation for simply supported beam with uniform load
        let _length = beam.start_point.distance(&beam.end_point);
        let mut total_load = 0.0;

        for load in loads {
            if let LoadDirection::Y = load.direction {
                total_load += load.magnitude;
            }
        }

        // Maximum moment for uniformly distributed load: wL²/8
        Ok(total_load * _length * _length / 8.0)
    }

    /// Check building code compliance
    pub fn check_code_compliance(
        &self,
        element: &StructuralElement,
        result: &AnalysisResult,
    ) -> Result<ComplianceReport> {
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        // Check utilization ratio
        if result.utilization_ratio > 1.0 {
            violations.push("Utilization ratio exceeds 100%".to_string());
        } else if result.utilization_ratio > 0.9 {
            warnings.push("Utilization ratio exceeds 90%".to_string());
        }

        // Check safety factor
        if result.safety_factor < 1.5 {
            violations.push("Safety factor below minimum requirement".to_string());
        }

        // Element-specific checks
        match element {
            StructuralElement::Beam(_) => {
                if result.max_deflection > 0.0 {
                    // Check deflection limits (L/360 for beams)
                    warnings.push("Deflection analysis not implemented".to_string());
                }
            }
            StructuralElement::Column(_) => {
                // Check slenderness ratio
                warnings.push("Slenderness ratio check not implemented".to_string());
            }
            _ => {}
        }

        let compliant = violations.is_empty();

        Ok(ComplianceReport {
            element_id: result.element_id,
            building_code: self.building_code.clone(),
            violations,
            warnings,
            compliant,
        })
    }

    /// Calculate polygon area using shoelace formula
    fn calculate_polygon_area(points: &[Point3D]) -> Result<f64> {
        if points.len() < 3 {
            return Err(AppError::InvalidInput(
                "Polygon must have at least 3 points".to_string(),
            ));
        }

        let mut area = 0.0;
        let n = points.len();

        for i in 0..n {
            let j = (i + 1) % n;
            area += points[i].x * points[j].y;
            area -= points[j].x * points[i].y;
        }

        Ok(area.abs() / 2.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AreaType {
    Residential,
    Office,
    Retail,
    Storage,
    Industrial,
    Parking,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub element_id: Uuid,
    pub building_code: BuildingCode,
    pub violations: Vec<String>,
    pub warnings: Vec<String>,
    pub compliant: bool,
}

impl CrossSection {
    /// Calculate cross-sectional area
    pub fn area(&self) -> f64 {
        match self {
            CrossSection::Rectangular { width, height } => width * height,
            CrossSection::Circular { diameter } => std::f64::consts::PI * diameter * diameter / 4.0,
            CrossSection::IBeam {
                flange_width,
                flange_thickness,
                web_height,
                web_thickness,
            } => flange_width * flange_thickness * 2.0 + web_height * web_thickness,
            CrossSection::CChannel {
                width,
                height,
                thickness,
            } => (width + height) * 2.0 * thickness - thickness * thickness * 4.0,
        }
    }

    /// Calculate section modulus (for bending)
    pub fn section_modulus(&self) -> Result<f64> {
        match self {
            CrossSection::Rectangular { width, height } => Ok(width * height * height / 6.0),
            CrossSection::Circular { diameter } => {
                Ok(std::f64::consts::PI * diameter * diameter * diameter / 32.0)
            }
            CrossSection::IBeam {
                flange_width,
                flange_thickness,
                web_height,
                web_thickness: _,
            } => {
                // Simplified calculation for I-beam
                let total_height = flange_thickness * 2.0 + web_height;
                Ok(flange_width * total_height * total_height / 6.0)
            }
            CrossSection::CChannel { .. } => Err(AppError::OperationFailed(
                "Section modulus calculation not implemented for C-channel".to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::materials::MaterialCategory;

    #[test]
    fn test_cross_section_area() {
        let rect = CrossSection::Rectangular {
            width: 10.0,
            height: 5.0,
        };
        assert_eq!(rect.area(), 50.0);

        let circle = CrossSection::Circular { diameter: 10.0 };
        assert!((circle.area() - 78.54).abs() < 0.01);
    }

    #[test]
    fn test_structural_analyzer_creation() {
        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        assert!(matches!(analyzer.building_code, BuildingCode::IBC2021));
    }

    #[test]
    fn test_live_load_calculation() {
        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        let load = analyzer.calculate_live_load(AreaType::Office, 100.0);
        assert_eq!(load, 240.0); // 50 psf * 100 sq ft * conversion factor
    }

    #[test]
    fn test_dead_load_calculation() {
        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        let material = Material::new("Concrete", MaterialCategory::Concrete, 100.0);
        let beam = Beam {
            id: Uuid::new_v4(),
            start_point: Point3D::new(0.0, 0.0, 0.0),
            end_point: Point3D::new(1000.0, 0.0, 0.0),
            cross_section: CrossSection::Rectangular {
                width: 100.0,
                height: 200.0,
            },
            material,
            supports: vec![Support::Pinned, Support::Pinned],
        };

        let element = StructuralElement::Beam(beam);
        let dead_load = analyzer.calculate_dead_load(&element).unwrap();
        assert!(dead_load > 0.0);
    }

    #[test]
    fn test_structural_integrity_validator_creation() {
        let validator = StructuralIntegrityValidator::default();
        assert!(matches!(validator.building_code, BuildingCode::IBC2021));
        assert_eq!(validator.soil_bearing_capacity, 200.0);
    }

    #[test]
    fn test_element_validation() {
        let validator = StructuralIntegrityValidator::default();
        let material = Material::new("Concrete", MaterialCategory::Concrete, 2400.0);
        let beam = Beam {
            id: Uuid::new_v4(),
            start_point: Point3D::new(0.0, 0.0, 0.0),
            end_point: Point3D::new(5000.0, 0.0, 0.0),
            cross_section: CrossSection::Rectangular {
                width: 200.0,
                height: 400.0,
            },
            material,
            supports: vec![Support::Pinned, Support::Pinned],
        };

        let element = StructuralElement::Beam(beam);
        let loads = vec![Load {
            load_type: LoadType::DeadLoad,
            magnitude: 10000.0,
            position: Point3D::new(2500.0, 0.0, 0.0),
            direction: LoadDirection::Y,
        }];

        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        let result = analyzer
            .analyze_beam(&element.as_beam().unwrap(), &loads)
            .unwrap();

        let validation = validator.validate_element(&element, &result).unwrap();
        assert_eq!(validation.element_type, "Beam");
        assert!(!validation.checks.is_empty());
    }

    #[test]
    fn test_integrity_validation_report() {
        let validator = StructuralIntegrityValidator::default();
        let material = Material::new("Concrete", MaterialCategory::Concrete, 2400.0);

        // Create a simple beam element
        let beam = Beam {
            id: Uuid::new_v4(),
            start_point: Point3D::new(0.0, 0.0, 0.0),
            end_point: Point3D::new(4000.0, 0.0, 0.0),
            cross_section: CrossSection::Rectangular {
                width: 200.0,
                height: 400.0,
            },
            material: material.clone(),
            supports: vec![Support::Pinned, Support::Pinned],
        };

        let elements = vec![StructuralElement::Beam(beam)];
        let loads = vec![Load {
            load_type: LoadType::DeadLoad,
            magnitude: 5000.0,
            position: Point3D::new(2000.0, 0.0, 0.0),
            direction: LoadDirection::Y,
        }];

        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        let results: Vec<_> = elements
            .iter()
            .map(|e| {
                if let StructuralElement::Beam(b) = e {
                    analyzer.analyze_beam(b, &loads).unwrap()
                } else {
                    panic!("Expected beam");
                }
            })
            .collect();

        let report = validator.validate_integrity(&elements, &results).unwrap();
        assert!(!report.element_validations.is_empty());
        assert!(!report.recommendations.is_empty());
    }
}

/// Structural analysis report generator
pub struct StructuralReportGenerator;

impl StructuralReportGenerator {
    pub fn new() -> Self {
        Self
    }

    /// Generate comprehensive structural analysis report
    pub fn generate_analysis_report(
        &self,
        elements: &[StructuralElement],
        analysis_results: &[AnalysisResult],
        compliance_reports: &[ComplianceReport],
        integrity_report: Option<&IntegrityValidationReport>,
    ) -> StructuralAnalysisReport {
        let mut element_reports = Vec::new();

        for (i, element) in elements.iter().enumerate() {
            if let Some(result) = analysis_results.get(i) {
                let compliance = compliance_reports.get(i);

                element_reports.push(ElementAnalysisReport {
                    element_id: result.element_id,
                    element_type: self.element_type_name(element),
                    analysis_result: result.clone(),
                    compliance_report: compliance.cloned(),
                });
            }
        }

        let summary = self.generate_summary(&element_reports, integrity_report);

        StructuralAnalysisReport {
            generated_at: chrono::Utc::now(),
            building_code: BuildingCode::IBC2021, // Could be made configurable
            element_reports,
            integrity_validation: integrity_report.cloned(),
            summary,
        }
    }

    /// Generate HTML formatted report
    pub fn generate_html_report(&self, report: &StructuralAnalysisReport) -> String {
        let mut html = String::new();

        html.push_str("<!DOCTYPE html>\n");
        html.push_str("<html>\n<head>\n");
        html.push_str("<title>Structural Analysis Report</title>\n");
        html.push_str("<style>\n");
        html.push_str("body { font-family: Arial, sans-serif; margin: 20px; }\n");
        html.push_str("h1, h2, h3 { color: #333; }\n");
        html.push_str(".pass { color: green; }\n");
        html.push_str(".warning { color: orange; }\n");
        html.push_str(".fail { color: red; }\n");
        html.push_str("table { border-collapse: collapse; width: 100%; margin: 10px 0; }\n");
        html.push_str("th, td { border: 1px solid #ddd; padding: 8px; text-align: left; }\n");
        html.push_str("th { background-color: #f2f2f2; }\n");
        html.push_str("</style>\n");
        html.push_str("</head>\n<body>\n");

        html.push_str(&format!("<h1>Structural Analysis Report</h1>\n"));
        html.push_str(&format!(
            "<p><strong>Generated:</strong> {}</p>\n",
            report.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
        ));
        html.push_str(&format!(
            "<p><strong>Building Code:</strong> {}</p>\n",
            report.building_code
        ));

        // Summary section
        html.push_str("<h2>Summary</h2>\n");
        html.push_str("<ul>\n");
        html.push_str(&format!(
            "<li>Total Elements: {}</li>\n",
            report.summary.total_elements
        ));
        html.push_str(&format!(
            "<li>Passed: <span class='pass'>{}</span></li>\n",
            report.summary.passed_elements
        ));
        html.push_str(&format!(
            "<li>Warnings: <span class='warning'>{}</span></li>\n",
            report.summary.warning_elements
        ));
        html.push_str(&format!(
            "<li>Failed: <span class='fail'>{}</span></li>\n",
            report.summary.failed_elements
        ));
        html.push_str("</ul>\n");

        // Element details
        html.push_str("<h2>Element Analysis</h2>\n");
        for element_report in &report.element_reports {
            html.push_str(&format!(
                "<h3>{} ({})</h3>\n",
                element_report.element_type, element_report.element_id
            ));

            // Analysis results table
            html.push_str("<table>\n");
            html.push_str("<tr><th>Property</th><th>Value</th><th>Status</th></tr>\n");
            html.push_str(&format!(
                "<tr><td>Max Stress</td><td>{:.2} MPa</td><td>{:?}</td></tr>\n",
                element_report.analysis_result.max_stress / 1e6,
                element_report.analysis_result.status
            ));
            html.push_str(&format!(
                "<tr><td>Safety Factor</td><td>{:.2}</td><td></td></tr>\n",
                element_report.analysis_result.safety_factor
            ));
            html.push_str(&format!(
                "<tr><td>Utilization</td><td>{:.1}%</td><td></td></tr>\n",
                element_report.analysis_result.utilization_ratio * 100.0
            ));
            html.push_str("</table>\n");

            // Compliance report
            if let Some(compliance) = &element_report.compliance_report {
                html.push_str("<h4>Code Compliance</h4>\n");
                if compliance.compliant {
                    html.push_str("<p class='pass'>✓ Compliant</p>\n");
                } else {
                    html.push_str("<p class='fail'>✗ Non-compliant</p>\n");
                }

                if !compliance.violations.is_empty() {
                    html.push_str("<h5>Violations:</h5>\n<ul>\n");
                    for violation in &compliance.violations {
                        html.push_str(&format!("<li class='fail'>{}</li>\n", violation));
                    }
                    html.push_str("</ul>\n");
                }

                if !compliance.warnings.is_empty() {
                    html.push_str("<h5>Warnings:</h5>\n<ul>\n");
                    for warning in &compliance.warnings {
                        html.push_str(&format!("<li class='warning'>{}</li>\n", warning));
                    }
                    html.push_str("</ul>\n");
                }
            }
        }

        // Integrity validation
        if let Some(integrity) = &report.integrity_validation {
            html.push_str("<h2>Structural Integrity Validation</h2>\n");
            html.push_str(&format!(
                "<p><strong>Overall Status:</strong> <span class='{}'>{}</span></p>\n",
                self.status_class(&integrity.overall_status),
                integrity.overall_status
            ));

            if !integrity.recommendations.is_empty() {
                html.push_str("<h3>Recommendations</h3>\n<ul>\n");
                for recommendation in &integrity.recommendations {
                    html.push_str(&format!("<li>{}</li>\n", recommendation));
                }
                html.push_str("</ul>\n");
            }
        }

        html.push_str("</body>\n</html>\n");
        html
    }

    /// Generate text formatted report
    pub fn generate_text_report(&self, report: &StructuralAnalysisReport) -> String {
        let mut text = String::new();

        text.push_str("STRUCTURAL ANALYSIS REPORT\n");
        text.push_str("=========================\n\n");

        text.push_str(&format!(
            "Generated: {}\n",
            report.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
        ));
        text.push_str(&format!("Building Code: {}\n\n", report.building_code));

        // Summary
        text.push_str("SUMMARY\n");
        text.push_str("-------\n");
        text.push_str(&format!(
            "Total Elements: {}\n",
            report.summary.total_elements
        ));
        text.push_str(&format!("Passed: {}\n", report.summary.passed_elements));
        text.push_str(&format!("Warnings: {}\n", report.summary.warning_elements));
        text.push_str(&format!("Failed: {}\n\n", report.summary.failed_elements));

        // Element details
        text.push_str("ELEMENT ANALYSIS\n");
        text.push_str("----------------\n");
        for element_report in &report.element_reports {
            text.push_str(&format!(
                "\n{} ({})\n",
                element_report.element_type, element_report.element_id
            ));
            text.push_str(&format!(
                "  Max Stress: {:.2} MPa\n",
                element_report.analysis_result.max_stress / 1e6
            ));
            text.push_str(&format!(
                "  Safety Factor: {:.2}\n",
                element_report.analysis_result.safety_factor
            ));
            text.push_str(&format!(
                "  Utilization: {:.1}%\n",
                element_report.analysis_result.utilization_ratio * 100.0
            ));
            text.push_str(&format!(
                "  Status: {:?}\n",
                element_report.analysis_result.status
            ));

            if let Some(compliance) = &element_report.compliance_report {
                text.push_str("  Code Compliance:\n");
                text.push_str(&format!("    Compliant: {}\n", compliance.compliant));

                if !compliance.violations.is_empty() {
                    text.push_str("    Violations:\n");
                    for violation in &compliance.violations {
                        text.push_str(&format!("      - {}\n", violation));
                    }
                }

                if !compliance.warnings.is_empty() {
                    text.push_str("    Warnings:\n");
                    for warning in &compliance.warnings {
                        text.push_str(&format!("      - {}\n", warning));
                    }
                }
            }
        }

        // Integrity validation
        if let Some(integrity) = &report.integrity_validation {
            text.push_str("\nSTRUCTURAL INTEGRITY VALIDATION\n");
            text.push_str("--------------------------------\n");
            text.push_str(&format!("Overall Status: {}\n\n", integrity.overall_status));

            if !integrity.recommendations.is_empty() {
                text.push_str("Recommendations:\n");
                for recommendation in &integrity.recommendations {
                    text.push_str(&format!("  - {}\n", recommendation));
                }
            }
        }

        text
    }

    fn element_type_name(&self, element: &StructuralElement) -> String {
        match element {
            StructuralElement::Beam(_) => "Beam".to_string(),
            StructuralElement::Column(_) => "Column".to_string(),
            StructuralElement::Wall(_) => "Wall".to_string(),
            StructuralElement::Slab(_) => "Slab".to_string(),
            StructuralElement::Foundation(_) => "Foundation".to_string(),
        }
    }

    fn generate_summary(
        &self,
        element_reports: &[ElementAnalysisReport],
        integrity_report: Option<&IntegrityValidationReport>,
    ) -> AnalysisSummary {
        let total_elements = element_reports.len();
        let passed_elements = element_reports
            .iter()
            .filter(|r| matches!(r.analysis_result.status, AnalysisStatus::Pass))
            .count();
        let warning_elements = element_reports
            .iter()
            .filter(|r| matches!(r.analysis_result.status, AnalysisStatus::Warning))
            .count();
        let failed_elements = element_reports
            .iter()
            .filter(|r| matches!(r.analysis_result.status, AnalysisStatus::Fail))
            .count();

        let integrity_status = integrity_report
            .map(|r| r.overall_status)
            .unwrap_or(IntegrityStatus::Pass);

        AnalysisSummary {
            total_elements,
            passed_elements,
            warning_elements,
            failed_elements,
            integrity_status,
        }
    }

    fn status_class(&self, status: &IntegrityStatus) -> &'static str {
        match status {
            IntegrityStatus::Pass => "pass",
            IntegrityStatus::Warning => "warning",
            IntegrityStatus::Fail => "fail",
        }
    }
}

impl Default for StructuralReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// Comprehensive structural analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralAnalysisReport {
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub building_code: BuildingCode,
    pub element_reports: Vec<ElementAnalysisReport>,
    pub integrity_validation: Option<IntegrityValidationReport>,
    pub summary: AnalysisSummary,
}

/// Individual element analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementAnalysisReport {
    pub element_id: Uuid,
    pub element_type: String,
    pub analysis_result: AnalysisResult,
    pub compliance_report: Option<ComplianceReport>,
}

/// Analysis summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSummary {
    pub total_elements: usize,
    pub passed_elements: usize,
    pub warning_elements: usize,
    pub failed_elements: usize,
    pub integrity_status: IntegrityStatus,
}
