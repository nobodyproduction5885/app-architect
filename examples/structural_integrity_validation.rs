//! Structural Integrity Validation Example
//!
//! This example demonstrates how to use the StructuralIntegrityValidator
//! to perform comprehensive structural integrity validation on architectural elements.

use app_architect::core::{Point3D, Result};
use app_architect::materials::{Material, MaterialCategory};
use app_architect::structural::{
    Beam, BuildingCode, Column, CrossSection, Foundation, FoundationType, Load, LoadDirection,
    LoadType, StructuralAnalyzer, StructuralElement, StructuralIntegrityValidator,
};

fn main() -> Result<()> {
    println!("🏗️  Structural Integrity Validation Example");
    println!("==========================================\n");

    // Create a structural integrity validator
    let validator = StructuralIntegrityValidator::new(
        BuildingCode::IBC2021,
        200.0, // soil bearing capacity (kPa)
        45.0,  // wind speed (m/s)
        app_architect::structural::SeismicZone::Moderate,
    );

    println!("✅ Created Structural Integrity Validator");
    println!("   Building Code: {}", validator.building_code);
    println!(
        "   Soil Bearing Capacity: {} kPa",
        validator.soil_bearing_capacity
    );
    println!("   Wind Speed: {} m/s", validator.wind_speed);
    println!();

    // Create structural elements for a simple building
    let concrete = Material::new("Concrete", MaterialCategory::Concrete, 2400.0);
    let steel = Material::new("Steel", MaterialCategory::Steel, 7850.0);

    // Create a beam
    let beam = Beam {
        id: uuid::Uuid::new_v4(),
        start_point: Point3D::new(0.0, 0.0, 3000.0), // 3m high
        end_point: Point3D::new(4000.0, 0.0, 3000.0), // 4m span
        cross_section: CrossSection::Rectangular {
            width: 200.0,
            height: 400.0,
        },
        material: concrete.clone(),
        supports: vec![
            app_architect::structural::Support::Pinned,
            app_architect::structural::Support::Pinned,
        ],
    };

    // Create a column
    let column = Column {
        id: uuid::Uuid::new_v4(),
        base_point: Point3D::new(0.0, 0.0, 0.0),
        height: 3000.0,
        cross_section: CrossSection::Circular { diameter: 300.0 },
        material: concrete.clone(),
        base_support: app_architect::structural::Support::Fixed,
    };

    // Create a foundation
    let foundation = Foundation {
        id: uuid::Uuid::new_v4(),
        footprint: vec![
            Point3D::new(-500.0, -500.0, 0.0),
            Point3D::new(500.0, -500.0, 0.0),
            Point3D::new(500.0, 500.0, 0.0),
            Point3D::new(-500.0, 500.0, 0.0),
        ],
        depth: 1000.0,
        material: concrete.clone(),
        foundation_type: FoundationType::SpreadFooting,
    };

    let elements = vec![
        StructuralElement::Beam(beam),
        StructuralElement::Column(column),
        StructuralElement::Foundation(foundation),
    ];

    println!("✅ Created {} structural elements:", elements.len());
    for element in &elements {
        let name = match element {
            StructuralElement::Beam(_) => "Beam",
            StructuralElement::Column(_) => "Column",
            StructuralElement::Foundation(_) => "Foundation",
            _ => "Unknown",
        };
        println!("   - {}", name);
    }
    println!();

    // Define loads
    let loads = vec![
        Load {
            load_type: LoadType::DeadLoad,
            magnitude: 5000.0, // 5 kN dead load
            position: Point3D::new(2000.0, 0.0, 3000.0),
            direction: LoadDirection::Y,
        },
        Load {
            load_type: LoadType::LiveLoad,
            magnitude: 3000.0, // 3 kN live load
            position: Point3D::new(2000.0, 0.0, 3000.0),
            direction: LoadDirection::Y,
        },
    ];

    println!("✅ Defined {} load cases", loads.len());
    for load in &loads {
        println!("   - {}: {:.0} N", load.load_type, load.magnitude);
    }
    println!();

    // Create structural analyzer
    let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);

    // Analyze each element
    let mut analysis_results = Vec::new();

    for element in &elements {
        match element {
            StructuralElement::Beam(beam) => {
                let result = analyzer.analyze_beam(beam, &loads)?;
                analysis_results.push(result);
                println!("✅ Analyzed beam:");
                println!(
                    "   Max Stress: {:.2} MPa",
                    analysis_results.last().unwrap().max_stress / 1e6
                );
                println!(
                    "   Safety Factor: {:.2}",
                    analysis_results.last().unwrap().safety_factor
                );
                println!(
                    "   Utilization: {:.1}%",
                    analysis_results.last().unwrap().utilization_ratio * 100.0
                );
            }
            StructuralElement::Column(_) => {
                // For simplicity, create a mock result for column
                let mock_result = app_architect::structural::AnalysisResult {
                    element_id: uuid::Uuid::new_v4(),
                    max_stress: 5.0e6, // 5 MPa
                    max_deflection: 0.0,
                    safety_factor: 10.0,
                    utilization_ratio: 0.1,
                    status: app_architect::structural::AnalysisStatus::Pass,
                };
                analysis_results.push(mock_result);
                println!("✅ Analyzed column (mock result)");
            }
            StructuralElement::Foundation(_) => {
                // For simplicity, create a mock result for foundation
                let mock_result = app_architect::structural::AnalysisResult {
                    element_id: uuid::Uuid::new_v4(),
                    max_stress: 50.0e3, // 50 kPa
                    max_deflection: 0.0,
                    safety_factor: 4.0,
                    utilization_ratio: 0.25,
                    status: app_architect::structural::AnalysisStatus::Pass,
                };
                analysis_results.push(mock_result);
                println!("✅ Analyzed foundation (mock result)");
            }
            _ => {}
        }
    }
    println!();

    // Perform integrity validation
    println!("🔍 Performing Structural Integrity Validation...");
    println!("===============================================\n");

    let validation_report = validator.validate_integrity(&elements, &analysis_results)?;

    println!("📊 Validation Report:");
    println!("====================");
    println!("Overall Status: {:?}", validation_report.overall_status);
    println!();

    println!("Element Validations:");
    for validation in &validation_report.element_validations {
        println!(
            "  {} ({}) - {:?}",
            validation.element_type, validation.element_id, validation.status
        );
        for check in &validation.checks {
            println!(
                "    - {}: {:?} (Value: {:.2}, Limit: {:.2})",
                check.description, check.status, check.value, check.limit
            );
        }
    }
    println!();

    println!("System Checks:");
    for check in &validation_report.system_checks {
        println!("  - {}: {:?}", check.description, check.status);
    }
    println!();

    println!("Recommendations:");
    for recommendation in &validation_report.recommendations {
        println!("  - {}", recommendation);
    }
    println!();

    // Summary
    let passed_elements = validation_report
        .element_validations
        .iter()
        .filter(|v| matches!(v.status, app_architect::structural::IntegrityStatus::Pass))
        .count();
    let total_elements = validation_report.element_validations.len();

    let passed_system_checks = validation_report
        .system_checks
        .iter()
        .filter(|c| matches!(c.status, app_architect::structural::IntegrityStatus::Pass))
        .count();
    let total_system_checks = validation_report.system_checks.len();

    println!("📈 Summary:");
    println!("===========");
    println!("Elements: {}/{} passed", passed_elements, total_elements);
    println!(
        "System Checks: {}/{} passed",
        passed_system_checks, total_system_checks
    );
    println!("Overall Status: {:?}", validation_report.overall_status);

    if matches!(
        validation_report.overall_status,
        app_architect::structural::IntegrityStatus::Pass
    ) {
        println!("\n✅ Structure meets integrity requirements!");
    } else {
        println!("\n⚠️  Structure has integrity issues that need attention.");
    }

    Ok(())
}
