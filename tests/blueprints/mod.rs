// Blueprint module tests

use app_architect::blueprints::*;
use app_architect::core::Point2D;
use app_architect::drafting::{Drawing2D, Element2D, Line};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blueprint_creation() {
        let blueprint = Blueprint::new("Test Blueprint", BlueprintType::FloorPlan);
        assert_eq!(blueprint.name, "Test Blueprint");
        assert_eq!(blueprint.blueprint_type, BlueprintType::FloorPlan);
    }

    #[test]
    fn test_blueprint_from_drawing() {
        let mut drawing = Drawing2D::new("Test Drawing");
        let line = Line::new(Point2D::new(0.0, 0.0), Point2D::new(100.0, 100.0));
        drawing.add_element(Element2D::Line(line));

        let blueprint = Blueprint::from_drawing(&drawing, BlueprintType::FloorPlan).unwrap();
        assert_eq!(blueprint.elements.len(), 1);
        assert!(!blueprint.viewports.is_empty());
    }

    #[test]
    fn test_paper_size_dimensions() {
        let a4 = PaperSize::A4;
        let (width, height) = a4.dimensions_mm();
        assert_eq!(width, 210.0);
        assert_eq!(height, 297.0);
    }

    #[test]
    fn test_blueprint_scale_factor() {
        assert_eq!(BlueprintScale::FullSize.factor(), 1.0);
        assert_eq!(BlueprintScale::HalfSize.factor(), 0.5);
        assert_eq!(BlueprintScale::QuarterSize.factor(), 0.25);
        assert_eq!(BlueprintScale::Custom(0.1).factor(), 0.1);
    }

    #[test]
    fn test_blueprint_generator() {
        let generator = BlueprintGenerator::new();
        let drawings = vec![Drawing2D::new("Test")];
        let models = vec![app_architect::modeling::Model3D::new("Test Model")];

        let blueprints = generator
            .generate_project_blueprints(&drawings, &models)
            .unwrap();
        assert!(!blueprints.is_empty());
    }

    #[test]
    fn test_add_annotations() {
        let mut blueprint = Blueprint::new("Test", BlueprintType::FloorPlan);

        blueprint.add_dimension(
            Point2D::new(0.0, 0.0),
            Point2D::new(100.0, 0.0),
            10.0,
            "100mm",
        );
        blueprint.add_label(Point2D::new(50.0, 50.0), "Center");

        assert_eq!(blueprint.annotations.len(), 2);
        assert!(blueprint.layers.contains(&"dimensions".to_string()));
        assert!(blueprint.layers.contains(&"labels".to_string()));
    }
}
