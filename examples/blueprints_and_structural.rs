// Blueprint and Structural Analysis Example
// Demonstrates the integration of blueprint generation and structural analysis

use app_architect::blueprints::{Blueprint, BlueprintGenerator, BlueprintType};
use app_architect::core::Point2D;
use app_architect::drafting::{Drawing2D, Element2D, Line};
use app_architect::materials::{Material, MaterialCategory};
use app_architect::modeling::Model3D;
use app_architect::structural::{
    AreaType, Beam, BuildingCode, CrossSection, Load, LoadDirection, LoadType, StructuralAnalyzer,
    StructuralElement, Support,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🏗️  App Architect - Blueprint & Structural Analysis Demo");
    println!("====================================================");

    // Create a sample floor plan drawing
    let mut floor_plan = Drawing2D::new("Sample Office Building");
    floor_plan.add_room("Reception", Point2D::new(0.0, 0.0), 4000.0, 3000.0)?;
    floor_plan.add_room("Office 1", Point2D::new(4000.0, 0.0), 3000.0, 3000.0)?;
    floor_plan.add_room("Office 2", Point2D::new(0.0, 3000.0), 3000.0, 3000.0)?;
    floor_plan.add_room("Conference", Point2D::new(3000.0, 3000.0), 4000.0, 3000.0)?;

    // Add some walls
    floor_plan.add_element(Element2D::Line(Line::new(
        Point2D::new(0.0, 0.0),
        Point2D::new(7000.0, 0.0),
    )));
    floor_plan.add_element(Element2D::Line(Line::new(
        Point2D::new(0.0, 0.0),
        Point2D::new(0.0, 6000.0),
    )));

    println!(
        "📐 Created floor plan with {} elements",
        floor_plan.element_count()
    );

    // Generate blueprint from the drawing
    let blueprint = Blueprint::from_drawing(&floor_plan, BlueprintType::FloorPlan)?;
    println!(
        "📋 Generated {} blueprint: {}",
        blueprint.blueprint_type_to_string(),
        blueprint.name
    );
    println!("   Scale: 1:{}", 1000.0 / blueprint.scale.factor());
    println!(
        "   Paper size: {}mm x {}mm",
        blueprint.paper_size.dimensions_mm().0 as i32,
        blueprint.paper_size.dimensions_mm().1 as i32
    );

    // Create a 3D model for structural analysis
    let mut model = Model3D::new("Office Building Model");

    // Create a sample 3D model (placeholder - would be generated from drawings)
    println!("🏗️  Created 3D model: {}", model.name);

    // Generate complete blueprint set
    let generator = BlueprintGenerator::new();
    let drawings = vec![floor_plan];
    let models = vec![model];
    let all_blueprints = generator.generate_project_blueprints(&drawings, &models)?;

    println!("📚 Generated {} blueprints total:", all_blueprints.len());
    for bp in &all_blueprints {
        println!("   - {} ({})", bp.name, bp.blueprint_type_to_string());
    }

    // Structural Analysis Demo
    println!("\n🔧 Structural Analysis");
    println!("======================");

    let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);

    // Create a structural beam
    let steel_material = Material {
        id: uuid::Uuid::new_v4(),
        name: "Structural Steel".to_string(),
        category: MaterialCategory::Steel,
        description: "ASTM A36 structural steel".to_string(),
        unit: "kg".to_string(),
        unit_cost: 1200.0,
        density: 7850.0,
        strength: Some(250000000.0), // 250 MPa
        thermal_conductivity: Some(50.0),
        fire_rating: Some("2 hours".to_string()),
        sustainability_rating: 0.7,
        supplier: "Steel Corp".to_string(),
        specifications: vec![],
    };

    let beam = Beam {
        id: uuid::Uuid::new_v4(),
        start_point: app_architect::core::Point3D::new(0.0, 0.0, 3000.0),
        end_point: app_architect::core::Point3D::new(4000.0, 0.0, 3000.0),
        cross_section: CrossSection::IBeam {
            flange_width: 150.0,
            flange_thickness: 10.0,
            web_height: 200.0,
            web_thickness: 8.0,
        },
        material: steel_material,
        supports: vec![Support::Fixed, Support::Pinned],
    };

    // Calculate dead load
    let element = StructuralElement::Beam(beam.clone());
    let dead_load = analyzer.calculate_dead_load(&element)?;
    println!(
        "⚖️  Dead load on beam: {:.2} N ({:.2} kN)",
        dead_load,
        dead_load / 1000.0
    );

    // Calculate live load for office space
    let area = 4000.0 * 3000.0; // mm²
    let live_load = analyzer.calculate_live_load(AreaType::Office, area / 1_000_000.0); // convert to m²
    println!("🏢 Live load for office space: {:.2} N/m²", live_load);

    // Analyze beam for structural integrity
    let loads = vec![
        Load {
            load_type: LoadType::DeadLoad,
            magnitude: dead_load,
            position: app_architect::core::Point3D::new(2000.0, 0.0, 3000.0),
            direction: LoadDirection::Y,
        },
        Load {
            load_type: LoadType::LiveLoad,
            magnitude: live_load * (area / 1_000_000.0), // Total live load
            position: app_architect::core::Point3D::new(2000.0, 0.0, 3000.0),
            direction: LoadDirection::Y,
        },
    ];

    let analysis_result = analyzer.analyze_beam(&beam, &loads)?;
    println!("📊 Beam Analysis Results:");
    println!(
        "   Max Stress: {:.2} MPa",
        analysis_result.max_stress / 1_000_000.0
    );
    println!("   Safety Factor: {:.2}", analysis_result.safety_factor);
    println!(
        "   Utilization Ratio: {:.1}%",
        analysis_result.utilization_ratio * 100.0
    );
    println!("   Status: {:?}", analysis_result.status);

    // Check building code compliance
    let compliance_report = analyzer.check_code_compliance(&element, &analysis_result)?;
    println!(
        "📋 Code Compliance ({}): {}",
        analyzer.building_code.to_string(),
        if compliance_report.compliant {
            "PASS"
        } else {
            "FAIL"
        }
    );

    if !compliance_report.violations.is_empty() {
        println!("   Violations:");
        for violation in &compliance_report.violations {
            println!("   - {}", violation);
        }
    }

    if !compliance_report.warnings.is_empty() {
        println!("   Warnings:");
        for warning in &compliance_report.warnings {
            println!("   - {}", warning);
        }
    }

    // Export blueprint (placeholder)
    let svg_data = blueprint.export(app_architect::blueprints::ExportFormat::SVG)?;
    println!("💾 Exported blueprint as SVG ({} bytes)", svg_data.len());

    println!("\n✅ Demo completed successfully!");
    println!("🏗️  App Architect is ready for architectural design and analysis!");

    Ok(())
}
