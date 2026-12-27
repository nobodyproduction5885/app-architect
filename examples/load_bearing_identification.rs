// Load-Bearing Element Identification Example
// Demonstrates automatic identification of structural elements from architectural drawings

use app_architect::core::Point2D;
use app_architect::drafting::{Circle, Drawing2D, Element2D, Line, Rectangle};
use app_architect::structural::LoadBearingIdentifier;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🏗️  App Architect - Load-Bearing Element Identification Demo");
    println!("==========================================================");

    // Create a sample architectural drawing with various elements
    let mut drawing = Drawing2D::new("Sample Building Floor Plan");

    // Add some walls (represented as lines)
    let wall1 = Line::new(Point2D::new(0.0, 0.0), Point2D::new(10000.0, 0.0)); // Long wall - likely load-bearing
    let wall2 = Line::new(Point2D::new(0.0, 0.0), Point2D::new(0.0, 5000.0)); // Long wall - likely load-bearing
    let wall3 = Line::new(Point2D::new(2000.0, 1000.0), Point2D::new(3000.0, 1000.0)); // Short wall - partition

    drawing.add_element(Element2D::Line(wall1));
    drawing.add_element(Element2D::Line(wall2));
    drawing.add_element(Element2D::Line(wall3));

    // Add some rectangular elements (representing thicker walls)
    let thick_wall = Rectangle::new(Point2D::new(5000.0, 0.0), 300.0, 5000.0); // Thick wall
    let thin_wall = Rectangle::new(Point2D::new(8000.0, 2000.0), 100.0, 2000.0); // Thin partition

    drawing.add_element(Element2D::Rectangle(thick_wall));
    drawing.add_element(Element2D::Rectangle(thin_wall));

    // Add some circles (representing columns in plan view)
    let column1 = Circle::new(Point2D::new(2000.0, 2000.0), 300.0);
    let column2 = Circle::new(Point2D::new(8000.0, 2000.0), 300.0);
    let column3 = Circle::new(Point2D::new(5000.0, 4000.0), 300.0);

    drawing.add_element(Element2D::Circle(column1));
    drawing.add_element(Element2D::Circle(column2));
    drawing.add_element(Element2D::Circle(column3));

    println!(
        "📐 Created floor plan with {} elements",
        drawing.element_count()
    );

    // Create load-bearing identifier with default settings
    let identifier = LoadBearingIdentifier::default();

    // Analyze the drawing for load-bearing elements
    let analysis = identifier.identify_from_drawing(&drawing)?;

    println!("🔍 Load-Bearing Analysis Results:");
    println!("=================================");
    println!(
        "📊 Confidence Score: {:.1}%",
        analysis.confidence_score * 100.0
    );
    println!(
        "🏗️  Load-Bearing Walls: {}",
        analysis.load_bearing_walls.len()
    );
    println!(
        "🪟 Non-Load-Bearing Walls: {}",
        analysis.non_load_bearing_walls.len()
    );
    println!(
        "🏛️  Potential Columns: {}",
        analysis.potential_columns.len()
    );
    println!("🌉 Potential Beams: {}", analysis.potential_beams.len());

    // Display details of identified elements
    println!("\n🏗️  Load-Bearing Walls:");
    for (i, wall) in analysis.load_bearing_walls.iter().enumerate() {
        println!(
            "  {}. Thickness: {:.0}mm, Length: {:.0}mm, Material: {}",
            i + 1,
            wall.thickness,
            wall.start_point.distance(&wall.end_point),
            wall.material.name
        );
    }

    println!("\n🪟 Non-Load-Bearing Walls:");
    for (i, wall) in analysis.non_load_bearing_walls.iter().enumerate() {
        println!(
            "  {}. Thickness: {:.0}mm, Length: {:.0}mm, Material: {}",
            i + 1,
            wall.thickness,
            wall.start_point.distance(&wall.end_point),
            wall.material.name
        );
    }

    println!("\n🏛️  Potential Columns:");
    for (i, column) in analysis.potential_columns.iter().enumerate() {
        println!("  {}. Position: ({:.0}, {:.0})", i + 1, column.x, column.y);
    }

    println!("\n🌉 Potential Beams:");
    for (i, beam) in analysis.potential_beams.iter().enumerate() {
        let length = beam.start_point.distance(&beam.end_point);
        let cross_section = match beam.cross_section {
            app_architect::structural::CrossSection::Rectangular { width, height } => {
                format!("{}x{}", width, height)
            }
            _ => "Other".to_string(),
        };
        println!(
            "  {}. Length: {:.0}mm, Cross-section: {}mm, Material: {}",
            i + 1,
            length,
            cross_section,
            beam.material.name
        );
    }

    println!("\n✅ Load-bearing element identification completed!");
    println!("🏗️  App Architect can now automatically identify structural elements from drawings!");

    Ok(())
}
