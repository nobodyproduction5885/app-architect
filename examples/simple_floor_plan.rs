// Example: Creating a simple residential floor plan

use app_architect::core::Point2D;
use app_architect::drafting::{Drawing2D, Element2D, Line};

fn main() {
    println!("Creating a simple residential floor plan...\n");

    // Create a new drawing
    let mut floor_plan = Drawing2D::new("Residential Floor Plan");
    floor_plan.scale = 1.0 / 50.0; // 1:50 scale
    floor_plan.unit = "mm".to_string();

    // Add layers
    floor_plan.add_layer("walls").unwrap();
    floor_plan.add_layer("doors").unwrap();
    floor_plan.add_layer("windows").unwrap();
    floor_plan.add_layer("furniture").unwrap();
    floor_plan.ensure_layer("annotations");

    // Create exterior walls (10m x 8m house)
    let wall_thickness = 200.0; // 200mm

    // North wall
    let mut north_wall = Line::new(Point2D::new(0.0, 0.0), Point2D::new(10000.0, 0.0));
    north_wall.layer = "walls".to_string();
    north_wall.thickness = wall_thickness;
    floor_plan.add_element(Element2D::Line(north_wall));

    // East wall
    let mut east_wall = Line::new(Point2D::new(10000.0, 0.0), Point2D::new(10000.0, 8000.0));
    east_wall.layer = "walls".to_string();
    east_wall.thickness = wall_thickness;
    floor_plan.add_element(Element2D::Line(east_wall));

    // South wall
    let mut south_wall = Line::new(Point2D::new(10000.0, 8000.0), Point2D::new(0.0, 8000.0));
    south_wall.layer = "walls".to_string();
    south_wall.thickness = wall_thickness;
    floor_plan.add_element(Element2D::Line(south_wall));

    // West wall
    let mut west_wall = Line::new(Point2D::new(0.0, 8000.0), Point2D::new(0.0, 0.0));
    west_wall.layer = "walls".to_string();
    west_wall.thickness = wall_thickness;
    floor_plan.add_element(Element2D::Line(west_wall));

    // Add interior walls
    // Vertical wall dividing living area from bedrooms
    let mut interior_wall_1 = Line::new(Point2D::new(6000.0, 0.0), Point2D::new(6000.0, 8000.0));
    interior_wall_1.layer = "walls".to_string();
    interior_wall_1.thickness = 100.0; // Interior wall
    floor_plan.add_element(Element2D::Line(interior_wall_1));

    // Add room annotations
    floor_plan
        .add_room("Living Room", Point2D::new(500.0, 500.0), 5000.0, 7000.0)
        .expect("living room added");
    floor_plan
        .add_room("Bedroom", Point2D::new(6200.0, 500.0), 3400.0, 3200.0)
        .expect("bedroom added");

    // Summary
    println!("Floor Plan Created:");
    println!("  Name: {}", floor_plan.name);
    println!("  Scale: 1:{}", (1.0 / floor_plan.scale) as i32);
    println!("  Elements: {}", floor_plan.elements.len());
    println!("  Layers: {:?}", floor_plan.layers);

    println!("\n✓ Floor plan complete!");
}
