// Main demonstration application for app-architect
//
// Security Note: This demonstration outputs project data including costs and metrics
// to stdout for educational purposes. In a production environment, ensure sensitive
// project information is properly protected and not logged to insecure outputs.

use ai::{AiDesignGenerator, DesignParameters, DesignStyle};
use app_architect::core::{Point2D, Point3D};
use app_architect::extensions::sustainability_alert::SustainabilityAlertPlugin;
use app_architect::extensions::PluginRegistry;
use app_architect::observability::{self, HealthStatus, TelemetryConfig};
use app_architect::*;
use drafting::{Drawing2D, Line, Rectangle};
use estimation::CostEstimator;
use materials::MaterialLibrary;
use modeling::{Box3D, Model3D};
use project::{PluginRunRecord, Project, Task};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if !arguments.is_empty() {
        if let Err(error) = run_command(&arguments) {
            eprintln!("app-architect: {error}");
            std::process::exit(2);
        }
        return;
    }
    if let Err(err) = observability::init(TelemetryConfig::default()) {
        eprintln!("✗ Failed to initialize telemetry: {err}");
    } else {
        observability::metrics().mark_component_health(
            "cli",
            HealthStatus::Healthy,
            Some("demo CLI booted".to_string()),
        );
    }

    println!("=== App Architect - Concept Design Demonstration ===\n");

    // Initialize the application
    let material_library = MaterialLibrary::new();
    let cost_estimator = CostEstimator::new(material_library.clone());
    let ai_generator = AiDesignGenerator::new();
    let mut plugin_registry = PluginRegistry::new();
    plugin_registry.register(SustainabilityAlertPlugin::default());

    // Create a new project
    println!("Creating new project...");
    let mut project = Project::new("Modern Office Building", "Tech Corp Inc.");
    project.location = "123 Innovation Drive, Tech City".to_string();
    project.description = "5-story modern office building with sustainable features".to_string();

    // Add team members
    use project::TeamMember;
    project.add_team_member(TeamMember {
        id: uuid::Uuid::new_v4(),
        name: "Alice Johnson".to_string(),
        role: "Lead Architect".to_string(),
        email: "alice@example.com".to_string(),
        phone: Some("555-0101".to_string()),
    });

    println!(
        "✓ Project '{}' created for client '{}'",
        project.name, project.client
    );

    // Create 2D drawings
    println!("\nCreating 2D floor plan...");
    let mut drawing = Drawing2D::new("Ground Floor Plan");
    drawing.scale = 1.0 / 100.0; // 1:100 scale

    // Add some basic geometry
    let wall1 = Line::new(Point2D::new(0.0, 0.0), Point2D::new(20000.0, 0.0));
    let wall2 = Line::new(Point2D::new(20000.0, 0.0), Point2D::new(20000.0, 15000.0));
    drawing.add_element(drafting::Element2D::Line(wall1));
    drawing.add_element(drafting::Element2D::Line(wall2));

    let room = Rectangle::new(Point2D::new(1000.0, 1000.0), 5000.0, 4000.0);
    drawing.add_element(drafting::Element2D::Rectangle(room));

    project.add_drawing(drawing);
    println!(
        "✓ Added 2D floor plan with {} elements",
        project.drawings_2d[0].elements.len()
    );

    // Create 3D model
    println!("\nCreating 3D building model...");
    let mut model = Model3D::new("Building Exterior");
    model.unit = "mm".to_string();

    let building_shell = Box3D::new(
        Point3D::new(10000.0, 7500.0, 7500.0),
        20000.0,
        15000.0,
        15000.0,
    );
    model.add_element(modeling::Element3D::Box(building_shell));

    project.add_model(model);
    println!(
        "✓ Added 3D model with {} elements",
        project.models_3d[0].elements.len()
    );

    // Generate AI design proposals
    println!("\nGenerating procedural design proposals...");
    let design_params = DesignParameters {
        style: DesignStyle::Modern,
        area: 500.0, // 500 sqm
        floor_count: 5,
        room_count: 20,
        budget: Some(2000000.0),
        sustainability_focus: true,
        constraints: vec!["Natural lighting".to_string(), "Open plan".to_string()],
    };

    match ai_generator.generate_layouts(&design_params) {
        Ok(layouts) => {
            println!("✓ Generated {} procedural layout proposals:", layouts.len());
            for (i, layout) in layouts.iter().enumerate() {
                let total_area = layout.total_area_sqm();
                let first_room = layout
                    .rooms
                    .first()
                    .map(|room| format!("{} ({:.1} sqm)", room.name, room.area_sqm))
                    .unwrap_or_else(|| "n/a".to_string());

                println!(
                    "  {}. {} - Heuristic fit: {:.1}%, Cost: ${:.0}, Rooms: {}, Primary Room: {}",
                    i + 1,
                    layout.name,
                    layout.confidence_score * 100.0,
                    layout.estimated_cost,
                    layout.rooms.len(),
                    first_room,
                );
                println!("     Total programmable area: {:.1} sqm", total_area);
            }
        }
        Err(e) => println!("✗ Error generating layouts: {}", e),
    }

    // Access material library
    println!("\nMaterial Library:");
    println!(
        "✓ Welding materials: {}",
        material_library.get_welding_materials().len()
    );
    println!(
        "✓ Carpentry materials: {}",
        material_library.get_carpentry_materials().len()
    );
    println!(
        "✓ Masonry materials: {}",
        material_library.get_masonry_materials().len()
    );
    println!("✓ General materials: {}", material_library.materials.len());

    // Create cost estimate
    println!("\nGenerating cost estimate...");
    let mut estimate = cost_estimator.create_estimate(&project.name);

    // Add materials
    if let Some(steel) = material_library.find_by_name("Steel") {
        estimate.add_material(steel, 50.0); // 50 tons
    }
    if let Some(concrete) = material_library.find_by_name("Concrete") {
        estimate.add_material(concrete, 200.0); // 200 cubic meters
    }

    // Add labor
    let _ = estimate.add_labor("Welder", 320.0); // 320 hours
    let _ = estimate.add_labor("Carpenter", 240.0); // 240 hours
    let _ = estimate.add_labor("Mason", 400.0); // 400 hours

    let summary = estimate.summary();
    println!("✓ Cost Estimate Summary:");
    println!("  Materials: ${:.2}", summary.materials);
    println!("  Labor: ${:.2}", summary.labor);
    println!("  Subtotal: ${:.2}", summary.subtotal);
    println!("  Contingency (10%): ${:.2}", summary.contingency);
    println!("  Overhead (15%): ${:.2}", summary.overhead);
    println!("  Total: ${:.2}", summary.total);

    project.add_cost_estimate(estimate);

    // Calculate sustainability metrics
    println!("\nCalculating sustainability metrics...");
    if let Some(metrics) = project.sustainability.as_mut() {
        metrics.energy_efficiency.renewable_energy_percentage = 60.0;
        metrics.energy_efficiency.insulation_rating = 8.5;
        metrics.energy_efficiency.hvac_efficiency = 88.0;

        metrics.water_conservation.rainwater_harvesting = true;
        metrics.water_conservation.greywater_recycling = true;
        metrics.water_conservation.low_flow_fixtures = true;

        metrics.material_sustainability.recycled_content_percentage = 40.0;
        metrics.material_sustainability.local_materials_percentage = 65.0;
        metrics.material_sustainability.low_voc_materials = true;

        metrics.calculate_all_scores(50, 150000.0);

        println!("✓ Sustainability Assessment:");
        println!(
            "  Energy Efficiency: {:.1}/100",
            metrics.energy_efficiency.score
        );
        println!(
            "  Water Conservation: {:.1}/100",
            metrics.water_conservation.score
        );
        println!(
            "  Material Sustainability: {:.1}/100",
            metrics.material_sustainability.score
        );
        println!(
            "  Carbon Footprint Score: {:.1}/100",
            metrics.carbon_footprint.score
        );
        println!("  Overall Score: {:.1}/100", metrics.overall_score);
        println!("  Rating: {:?}", metrics.get_rating());
    }

    println!("\nRunning automation plugins...");
    let plugin_results = plugin_registry.evaluate_all(&project);
    for result in plugin_results {
        match result {
            Ok(report) => {
                println!(
                    "✓ Plugin '{}' summary: {}",
                    report.plugin_name, report.summary
                );
                for action in &report.recommended_actions {
                    println!("  - {}", action);
                }
                let record: PluginRunRecord = report.clone().into();
                project.record_plugin_report(record);
            }
            Err(err) => println!("✗ Plugin execution error: {err}"),
        }
    }

    // Add project tasks
    println!("\nCreating project tasks...");
    let tasks = vec![
        "Complete schematic design",
        "Finalize material selections",
        "Obtain building permits",
        "Prepare cost estimates",
        "Conduct sustainability analysis",
    ];

    for task_name in tasks {
        let task = Task::new(task_name);
        project.add_task(task);
    }
    println!("✓ Added {} tasks to project", project.tasks.len());

    // Project summary
    println!("\n=== Project Summary ===");
    println!("Project: {}", project.name);
    println!("Client: {}", project.client);
    println!("Status: {:?}", project.status);
    println!("2D Drawings: {}", project.drawings_2d.len());
    println!("3D Models: {}", project.models_3d.len());
    println!("Cost Estimates: {}", project.cost_estimates.len());
    println!("Total Estimated Cost: ${:.2}", project.get_total_cost());
    println!("Tasks: {}", project.tasks.len());
    println!("Progress: {:.1}%", project.get_progress());
    println!("Team Members: {}", project.team_members.len());
    println!("Automation Reports: {}", project.plugin_reports.len());

    println!("\n=== Application Features ===");
    println!("✓ 2D Drafting with lines, rectangles, circles, polygons");
    println!("✓ 3D Modeling with meshes, boxes, spheres, cylinders");
    println!("✓ Procedural layout and facade proposal generation");
    println!("✓ Comprehensive material library (welding, carpentry, masonry)");
    println!("✓ Detailed cost estimation with labor tracking");
    println!("✓ Sustainability metrics and environmental analysis");
    println!("✓ Project management with tasks and team members");
    println!("✓ Headless UI state models (no graphical desktop interface yet)");
    println!("✓ Procedural design evaluation and export API");
    println!("✓ Cross-platform architecture (Rust-based)");

    println!("\nApp Architect v{} - Demo complete; concept output is not construction-approved.", VERSION);
}


/// Minimal, local-first entry points for producing and checking an architecture handoff.
/// Output is created exclusively with create_new to prevent overwriting existing artifacts.
fn run_command(arguments: &[String]) -> app_architect::Result<()> {
    use app_architect::contract::{generate_contract, ArchitectureContract, DesignIntent};
    use app_architect::core::AppError;
    use std::io::Write;

    match arguments.first().map(String::as_str) {
        Some("export-contract") if arguments.len() == 3 || arguments.len() == 4 => {
            let variant_index = if arguments.len() == 4 {
                arguments[3].parse::<usize>().map_err(|_| {
                    AppError::InvalidInput("Variant index must be 0, 1, or 2".to_string())
                })?
            } else {
                1 // Grid variant is the default for the v1 single-level example.
            };
            let input = std::fs::read_to_string(&arguments[1])?;
            let intent: DesignIntent = serde_json::from_str(&input)?;
            let contract = generate_contract(intent, variant_index)?;
            let bytes = serde_json::to_vec_pretty(&contract)?;
            let mut output = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&arguments[2])?;
            output.write_all(&bytes)?;
            output.write_all(b"\n")?;
            output.flush()?;
            println!(
                "Concept v1 exported: {} rooms, {} flagged room overlaps. Requires external review.",
                contract.rooms.len(),
                contract.review.room_overlap_pairs.len()
            );
            Ok(())
        }
        Some("compare-concepts") if arguments.len() == 2 => {
            let input = std::fs::read_to_string(&arguments[1])?;
            let intent: DesignIntent = serde_json::from_str(&input)?;
            intent.validate()?;
            let choices = AiDesignGenerator::new().generate_layouts(&intent.parameters)?;
            let mut summaries = Vec::new();
            for (index, layout) in choices.iter().enumerate() {
                let contract =
                    ArchitectureContract::from_proposal(intent.clone(), layout, index)?;
                summaries.push(serde_json::json!({
                    "variant_index": index,
                    "proposal_id": contract.proposal.id,
                    "proposal_name": contract.proposal.name,
                    "represented_floors": contract.proposal.represented_floors,
                    "requested_floors": contract.proposal.requested_floors,
                    "room_area_sqm": contract.proposal.reported_room_area_sqm,
                    "illustrative_cost_usd": contract.proposal.illustrative_cost_usd,
                    "heuristic_fit_score": contract.proposal.heuristic_fit_score,
                    "heuristic_sustainability_score": contract.proposal.heuristic_sustainability_score,
                    "overlap_pair_count": contract.review.room_overlap_pairs.len(),
                    "constraint_coverage": contract.program_coverage()?,
                    "warnings": contract.warnings,
                }));
            }
            println!("{}", serde_json::to_string_pretty(&summaries)?);
            Ok(())
        }
        Some("validate-contract") if arguments.len() == 2 => {
            let bytes = std::fs::read(&arguments[1])?;
            let contract: ArchitectureContract = serde_json::from_slice(&bytes)?;
            contract.validate()?;
            println!(
                "Valid concept contract v{}: {} rooms, {} flagged overlaps; NOT construction-approved.",
                contract.schema_version,
                contract.rooms.len(),
                contract.review.room_overlap_pairs.len()
            );
            Ok(())
        }
        _ => Err(AppError::InvalidInput(
            "Usage: app-architect [compare-concepts <intent.json> | export-contract <intent.json> <new-output.json> [0|1|2] | validate-contract <contract.json>]".to_string(),
        )),
    }
}
