// Example: Creating a 3D building model

use app_architect::core::Point3D;
use app_architect::modeling::{Box3D, Cylinder, Element3D, Model3D};

fn main() {
    println!("Creating a 3D building model...\n");

    // Create a new 3D model
    let mut building = Model3D::new("Office Building");
    building.unit = "mm".to_string();

    // Create the main building structure (5 floors)
    let floor_height = 3500.0; // 3.5m per floor
    let building_width = 30000.0; // 30m
    let building_depth = 20000.0; // 20m
    let total_height = floor_height * 5.0;

    // Main building mass
    let main_structure = Box3D::new(
        Point3D::new(
            building_width / 2.0,
            building_depth / 2.0,
            total_height / 2.0,
        ),
        building_width,
        building_depth,
        total_height,
    );
    building.add_element(Element3D::Box(main_structure));

    // Add cylindrical columns at corners
    let column_radius = 400.0; // 400mm diameter columns
    let column_positions = [
        (1000.0, 1000.0),
        (building_width - 1000.0, 1000.0),
        (1000.0, building_depth - 1000.0),
        (building_width - 1000.0, building_depth - 1000.0),
    ];

    for (x, y) in column_positions.iter() {
        let column = Cylinder::new(Point3D::new(*x, *y, 0.0), column_radius, total_height);
        building.add_element(Element3D::Cylinder(column));
    }

    // Add entrance canopy
    let canopy = Box3D::new(
        Point3D::new(building_width / 2.0, 500.0, 3000.0),
        8000.0,
        1000.0,
        200.0,
    );
    building.add_element(Element3D::Box(canopy));

    // Calculate volume
    let main_volume = building_width * building_depth * total_height / 1_000_000_000.0; // cubic meters

    println!("Building Model Created:");
    println!("  Name: {}", building.name);
    println!("  Elements: {}", building.elements.len());
    println!(
        "  Dimensions: {}m x {}m x {}m",
        building_width / 1000.0,
        building_depth / 1000.0,
        total_height / 1000.0
    );
    println!("  Approximate Volume: {:.2} m³", main_volume);
    println!("  Floors: 5");
    println!("  Floor Height: {:.1}m", floor_height / 1000.0);

    println!("\n✓ 3D model complete!");
}
