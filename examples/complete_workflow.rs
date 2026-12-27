// Example: Complete project workflow from design to cost estimate
//
// Security Note: This example outputs project data including costs and metrics
// to stdout for educational purposes. In a production environment, ensure sensitive
// project information is properly protected and not logged to insecure outputs.

use app_architect::ai::{AiDesignGenerator, DesignParameters, DesignStyle};
use app_architect::estimation::CostEstimator;
use app_architect::materials::MaterialLibrary;
use app_architect::project::Project;

fn main() {
    println!("=== Complete Architecture Project Workflow ===\n");

    // Step 1: Create a new project
    println!("Step 1: Creating project...");
    let mut project = Project::new("Community Center", "City Council");
    project.location = "456 Park Avenue".to_string();
    project.description =
        "Modern community center with meeting rooms, gym, and library".to_string();
    println!("✓ Project created: {}\n", project.name);

    // Step 2: Generate AI design proposals
    println!("Step 2: Generating AI design proposals...");
    let ai_generator = AiDesignGenerator::new();
    let params = DesignParameters {
        style: DesignStyle::Contemporary,
        area: 800.0, // 800 sqm
        floor_count: 2,
        room_count: 12,
        budget: Some(1500000.0),
        sustainability_focus: true,
        constraints: vec![
            "Wheelchair accessible".to_string(),
            "Natural lighting".to_string(),
            "Energy efficient".to_string(),
        ],
    };

    match ai_generator.generate_layouts(&params) {
        Ok(proposals) => {
            println!("✓ Generated {} design proposals:", proposals.len());
            for (i, proposal) in proposals.iter().enumerate() {
                println!(
                    "  {}. {} (Confidence: {:.0}%, Rooms: {}, Area: {:.1} sqm)",
                    i + 1,
                    proposal.name,
                    proposal.confidence_score * 100.0,
                    proposal.rooms.len(),
                    proposal.total_area_sqm(),
                );
            }
        }
        Err(e) => println!("✗ Error: {}", e),
    }
    println!();

    // Step 3: Initialize material library
    println!("Step 3: Loading material library...");
    let material_library = MaterialLibrary::new();
    println!("✓ Loaded {} materials", material_library.materials.len());
    println!(
        "  - Welding materials: {}",
        material_library.get_welding_materials().len()
    );
    println!(
        "  - Carpentry materials: {}",
        material_library.get_carpentry_materials().len()
    );
    println!(
        "  - Masonry materials: {}",
        material_library.get_masonry_materials().len()
    );
    println!();

    // Step 4: Create cost estimate
    println!("Step 4: Preparing cost estimate...");
    let cost_estimator = CostEstimator::new(material_library.clone());
    let mut estimate = cost_estimator.create_estimate(&project.name);

    // Add materials based on project requirements
    if let Some(concrete) = material_library.find_by_name("Concrete") {
        estimate.add_material(concrete, 150.0); // 150 cubic meters
    }
    if let Some(steel) = material_library.find_by_name("Steel") {
        estimate.add_material(steel, 30.0); // 30 tons
    }
    if let Some(glass) = material_library.find_by_name("Glass") {
        estimate.add_material(glass, 200.0); // 200 sqm
    }

    // Add labor estimates
    let _ = estimate.add_labor("Mason", 600.0);
    let _ = estimate.add_labor("Carpenter", 400.0);
    let _ = estimate.add_labor("Welder", 200.0);
    let _ = estimate.add_labor("Electrician", 300.0);
    let _ = estimate.add_labor("Plumber", 250.0);

    let summary = estimate.summary();
    println!("✓ Cost estimate prepared:");
    println!("  Materials: ${:.2}", summary.materials);
    println!("  Labor: ${:.2}", summary.labor);
    println!("  Subtotal: ${:.2}", summary.subtotal);
    println!("  Contingency: ${:.2}", summary.contingency);
    println!("  Overhead: ${:.2}", summary.overhead);
    println!("  TOTAL: ${:.2}", summary.total);

    project.add_cost_estimate(estimate);
    println!();

    // Step 5: Sustainability assessment
    println!("Step 5: Calculating sustainability metrics...");
    if let Some(metrics) = project.sustainability.as_mut() {
        metrics.energy_efficiency.renewable_energy_percentage = 70.0;
        metrics.energy_efficiency.insulation_rating = 9.0;
        metrics.energy_efficiency.hvac_efficiency = 92.0;
        metrics.energy_efficiency.lighting_efficiency = 95.0;

        metrics.water_conservation.rainwater_harvesting = true;
        metrics.water_conservation.greywater_recycling = true;
        metrics.water_conservation.low_flow_fixtures = true;
        metrics.water_conservation.irrigation_efficiency = 85.0;

        metrics.material_sustainability.recycled_content_percentage = 45.0;
        metrics.material_sustainability.local_materials_percentage = 70.0;
        metrics.material_sustainability.certified_wood_percentage = 100.0;
        metrics.material_sustainability.low_voc_materials = true;
        metrics
            .material_sustainability
            .recyclable_materials_percentage = 80.0;

        metrics.calculate_all_scores(50, 200000.0);

        println!("✓ Sustainability assessment complete:");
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
        println!("  Overall Score: {:.1}/100", metrics.overall_score);
        println!("  Rating: {:?}", metrics.get_rating());
    }
    println!();

    // Step 6: Add project tasks
    println!("Step 6: Setting up project tasks...");
    use app_architect::project::Task;
    let tasks = vec![
        "Site survey and analysis",
        "Concept design development",
        "Detailed design and documentation",
        "Obtain building permits",
        "Tender and contractor selection",
        "Construction phase management",
        "Final inspections and handover",
    ];

    for task_name in tasks {
        let task = Task::new(task_name);
        project.add_task(task);
    }
    println!("✓ Created {} project tasks\n", project.tasks.len());

    // Final Summary
    println!("=== Project Summary ===");
    println!("Project: {}", project.name);
    println!("Client: {}", project.client);
    println!("Location: {}", project.location);
    println!("Status: {:?}", project.status);
    println!("Total Cost: ${:.2}", project.get_total_cost());
    println!("Tasks: {}", project.tasks.len());
    println!("Progress: {:.1}%", project.get_progress());

    if let Some(metrics) = &project.sustainability {
        println!(
            "Sustainability: {:.1}/100 ({:?})",
            metrics.overall_score,
            metrics.get_rating()
        );
    }

    println!("\n✓ Project workflow complete!");
}
