// Structural analysis module tests

use app_architect::core::Point3D;
use app_architect::materials::{Material, MaterialCategory};
use app_architect::structural::*;

#[cfg(test)]
mod tests {
    use super::*;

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
            id: uuid::Uuid::new_v4(),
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
    fn test_beam_analysis() {
        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        let material = Material {
            id: uuid::Uuid::new_v4(),
            name: "Steel".to_string(),
            category: MaterialCategory::Steel,
            description: "Structural steel".to_string(),
            unit: "kg".to_string(),
            unit_cost: 1000.0,
            density: 7850.0,
            strength: Some(250000000.0), // 250 MPa
            thermal_conductivity: None,
            fire_rating: None,
            sustainability_rating: 0.8,
            supplier: "Steel Corp".to_string(),
            specifications: vec![],
        };

        let beam = Beam {
            id: uuid::Uuid::new_v4(),
            start_point: Point3D::new(0.0, 0.0, 0.0),
            end_point: Point3D::new(1000.0, 0.0, 0.0),
            cross_section: CrossSection::Rectangular {
                width: 100.0,
                height: 200.0,
            },
            material,
            supports: vec![Support::Pinned, Support::Pinned],
        };

        let loads = vec![Load {
            load_type: LoadType::LiveLoad,
            magnitude: 10000.0, // 10 kN
            position: Point3D::new(500.0, 0.0, 0.0),
            direction: LoadDirection::Y,
        }];

        let result = analyzer.analyze_beam(&beam, &loads).unwrap();
        assert!(result.max_stress > 0.0);
        assert!(result.safety_factor > 0.0);
    }

    #[test]
    fn test_code_compliance_check() {
        let analyzer = StructuralAnalyzer::new(BuildingCode::IBC2021);
        let material = Material::new("Steel", MaterialCategory::Steel, 1000.0);
        let beam = Beam {
            id: uuid::Uuid::new_v4(),
            start_point: Point3D::new(0.0, 0.0, 0.0),
            end_point: Point3D::new(1000.0, 0.0, 0.0),
            cross_section: CrossSection::Rectangular {
                width: 100.0,
                height: 200.0,
            },
            material,
            supports: vec![Support::Pinned, Support::Pinned],
        };

        let result = AnalysisResult {
            element_id: beam.id,
            max_stress: 100000000.0, // 100 MPa
            max_deflection: 0.0,
            safety_factor: 2.5,
            utilization_ratio: 0.4,
            status: AnalysisStatus::Pass,
        };

        let element = StructuralElement::Beam(beam);
        let report = analyzer.check_code_compliance(&element, &result).unwrap();
        assert!(report.compliant);
        assert!(report.violations.is_empty());
    }
}
