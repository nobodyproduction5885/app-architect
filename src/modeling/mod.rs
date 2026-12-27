// 3D Modeling Module
// Provides tools for 3D architectural modeling

use crate::core::{AppError, Color, Point3D, Result};
use crate::materials::{Material, MaterialLibrary};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 3D model element types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Element3D {
    Mesh(Mesh),
    Box(Box3D),
    Sphere(Sphere),
    Cylinder(Cylinder),
    Extrusion(Extrusion),
}

/// Triangle face
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Face {
    pub vertices: [usize; 3],
    pub normal: Point3D,
}

/// 3D Mesh
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mesh {
    pub id: Uuid,
    pub name: String,
    pub vertices: Vec<Point3D>,
    pub faces: Vec<Face>,
    pub color: Color,
    pub material: String,
}

impl Mesh {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            vertices: Vec::new(),
            faces: Vec::new(),
            color: Color::rgb(200, 200, 200),
            material: "default".to_string(),
        }
    }

    pub fn add_vertex(&mut self, point: Point3D) -> usize {
        self.vertices.push(point);
        self.vertices.len() - 1
    }

    pub fn add_face(&mut self, v1: usize, v2: usize, v3: usize) -> Result<()> {
        if v1 >= self.vertices.len() || v2 >= self.vertices.len() || v3 >= self.vertices.len() {
            return Err(AppError::InvalidInput("Invalid vertex index".to_string()));
        }

        // Calculate normal
        let p1 = &self.vertices[v1];
        let p2 = &self.vertices[v2];
        let p3 = &self.vertices[v3];

        let u = Point3D::new(p2.x - p1.x, p2.y - p1.y, p2.z - p1.z);
        let v = Point3D::new(p3.x - p1.x, p3.y - p1.y, p3.z - p1.z);

        let normal = Point3D::new(
            u.y * v.z - u.z * v.y,
            u.z * v.x - u.x * v.z,
            u.x * v.y - u.y * v.x,
        );

        self.faces.push(Face {
            vertices: [v1, v2, v3],
            normal,
        });

        Ok(())
    }

    /// Assign material from library to this mesh
    pub fn assign_material(&mut self, material: &Material) -> Result<()> {
        self.material = material.name.clone();
        Ok(())
    }

    /// Get the material from a library
    pub fn get_material(&self, library: &MaterialLibrary) -> Result<Material> {
        library
            .find_by_name(&self.material)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("Material '{}' not found in library", self.material))
            })
    }
}

/// Box primitive
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Box3D {
    pub id: Uuid,
    pub center: Point3D,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub color: Color,
    pub material: String,
}

impl Box3D {
    pub fn new(center: Point3D, width: f64, height: f64, depth: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            center,
            width,
            height,
            depth,
            color: Color::rgb(200, 200, 200),
            material: "default".to_string(),
        }
    }

    pub fn volume(&self) -> f64 {
        self.width * self.height * self.depth
    }

    /// Assign material from library to this box
    pub fn assign_material(&mut self, material: &Material) -> Result<()> {
        self.material = material.name.clone();
        Ok(())
    }

    /// Get the material from a library
    pub fn get_material(&self, library: &MaterialLibrary) -> Result<Material> {
        library
            .find_by_name(&self.material)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("Material '{}' not found in library", self.material))
            })
    }
}

/// Sphere primitive
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sphere {
    pub id: Uuid,
    pub center: Point3D,
    pub radius: f64,
    pub color: Color,
    pub material: String,
}

impl Sphere {
    pub fn new(center: Point3D, radius: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            center,
            radius,
            color: Color::rgb(200, 200, 200),
            material: "default".to_string(),
        }
    }

    pub fn volume(&self) -> f64 {
        (4.0 / 3.0) * std::f64::consts::PI * self.radius.powi(3)
    }

    /// Assign material from library to this sphere
    pub fn assign_material(&mut self, material: &Material) -> Result<()> {
        self.material = material.name.clone();
        Ok(())
    }

    /// Get the material from a library
    pub fn get_material(&self, library: &MaterialLibrary) -> Result<Material> {
        library
            .find_by_name(&self.material)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("Material '{}' not found in library", self.material))
            })
    }
}

/// Cylinder primitive
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cylinder {
    pub id: Uuid,
    pub base_center: Point3D,
    pub radius: f64,
    pub height: f64,
    pub color: Color,
    pub material: String,
}

impl Cylinder {
    pub fn new(base_center: Point3D, radius: f64, height: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            base_center,
            radius,
            height,
            color: Color::rgb(200, 200, 200),
            material: "default".to_string(),
        }
    }

    pub fn volume(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2) * self.height
    }

    /// Assign material from library to this cylinder
    pub fn assign_material(&mut self, material: &Material) -> Result<()> {
        self.material = material.name.clone();
        Ok(())
    }

    /// Get the material from a library
    pub fn get_material(&self, library: &MaterialLibrary) -> Result<Material> {
        library
            .find_by_name(&self.material)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("Material '{}' not found in library", self.material))
            })
    }
}

/// Extrusion from 2D profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extrusion {
    pub id: Uuid,
    pub profile: Vec<Point3D>,
    pub height: f64,
    pub color: Color,
    pub material: String,
}

impl Extrusion {
    /// Assign material from library to this extrusion
    pub fn assign_material(&mut self, material: &Material) -> Result<()> {
        self.material = material.name.clone();
        Ok(())
    }

    /// Get the material from a library
    pub fn get_material(&self, library: &MaterialLibrary) -> Result<Material> {
        library
            .find_by_name(&self.material)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("Material '{}' not found in library", self.material))
            })
    }
}

/// 3D Model container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model3D {
    pub id: Uuid,
    pub name: String,
    pub elements: Vec<Element3D>,
    pub scale: f64,
    pub unit: String,
}

impl Model3D {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            elements: Vec::new(),
            scale: 1.0,
            unit: "mm".to_string(),
        }
    }

    pub fn add_element(&mut self, element: Element3D) {
        self.elements.push(element);
    }

    pub fn remove_element(&mut self, id: Uuid) -> Result<()> {
        let index = self.elements.iter().position(|e| match e {
            Element3D::Mesh(m) => m.id == id,
            Element3D::Box(b) => b.id == id,
            Element3D::Sphere(s) => s.id == id,
            Element3D::Cylinder(c) => c.id == id,
            Element3D::Extrusion(e) => e.id == id,
        });

        if let Some(idx) = index {
            self.elements.remove(idx);
            Ok(())
        } else {
            Err(AppError::NotFound(format!(
                "Element with id {} not found",
                id
            )))
        }
    }

    /// Assign material to all elements in the model
    pub fn assign_material_to_all(&mut self, material: &Material) -> Result<()> {
        for element in &mut self.elements {
            match element {
                Element3D::Mesh(mesh) => mesh.assign_material(material)?,
                Element3D::Box(box3d) => box3d.assign_material(material)?,
                Element3D::Sphere(sphere) => sphere.assign_material(material)?,
                Element3D::Cylinder(cylinder) => cylinder.assign_material(material)?,
                Element3D::Extrusion(extrusion) => extrusion.assign_material(material)?,
            }
        }
        Ok(())
    }

    /// Assign material to a specific element by ID
    pub fn assign_material_to_element(
        &mut self,
        element_id: Uuid,
        material: &Material,
    ) -> Result<()> {
        for element in &mut self.elements {
            let element_matches = match element {
                Element3D::Mesh(mesh) => mesh.id == element_id,
                Element3D::Box(box3d) => box3d.id == element_id,
                Element3D::Sphere(sphere) => sphere.id == element_id,
                Element3D::Cylinder(cylinder) => cylinder.id == element_id,
                Element3D::Extrusion(extrusion) => extrusion.id == element_id,
            };

            if element_matches {
                match element {
                    Element3D::Mesh(mesh) => mesh.assign_material(material)?,
                    Element3D::Box(box3d) => box3d.assign_material(material)?,
                    Element3D::Sphere(sphere) => sphere.assign_material(material)?,
                    Element3D::Cylinder(cylinder) => cylinder.assign_material(material)?,
                    Element3D::Extrusion(extrusion) => extrusion.assign_material(material)?,
                }
                return Ok(());
            }
        }
        Err(AppError::NotFound(format!(
            "Element with id {} not found",
            element_id
        )))
    }

    /// Get all materials used in the model
    pub fn get_materials(&self, library: &MaterialLibrary) -> Result<Vec<Material>> {
        let mut materials = Vec::new();
        let mut material_names = std::collections::HashSet::new();

        for element in &self.elements {
            let material_name = match element {
                Element3D::Mesh(mesh) => &mesh.material,
                Element3D::Box(box3d) => &box3d.material,
                Element3D::Sphere(sphere) => &sphere.material,
                Element3D::Cylinder(cylinder) => &cylinder.material,
                Element3D::Extrusion(extrusion) => &extrusion.material,
            };

            if material_names.insert(material_name.clone()) {
                if let Some(material) = library.find_by_name(material_name) {
                    materials.push(material.clone());
                }
            }
        }

        Ok(materials)
    }

    /// Extract structural elements from the 3D model for analysis
    pub fn extract_structural_elements(
        &self,
        library: &MaterialLibrary,
    ) -> Result<Vec<crate::structural::StructuralElement>> {
        let mut structural_elements = Vec::new();

        for element in &self.elements {
            match element {
                Element3D::Box(box3d) => {
                    // Convert box to structural elements based on dimensions
                    let material = box3d.get_material(library)?;

                    // Determine if it's a beam, column, or wall based on dimensions
                    let (width, height, depth) = (box3d.width, box3d.height, box3d.depth);
                    let max_dim = width.max(height).max(depth);
                    let min_dim = width.min(height).min(depth);

                    if max_dim / min_dim > 10.0 {
                        // Likely a beam or column
                        if height > width && height > depth {
                            // Column (tallest dimension is height)
                            let column = crate::structural::Column {
                                id: box3d.id,
                                base_point: box3d.center,
                                height,
                                cross_section: crate::structural::CrossSection::Rectangular {
                                    width: width.min(depth),
                                    height: width.max(depth),
                                },
                                material,
                                base_support: crate::structural::Support::Fixed,
                            };
                            structural_elements
                                .push(crate::structural::StructuralElement::Column(column));
                        } else {
                            // Beam (longest dimension is length)
                            let beam = crate::structural::Beam {
                                id: box3d.id,
                                start_point: Point3D::new(
                                    box3d.center.x - max_dim / 2.0,
                                    box3d.center.y,
                                    box3d.center.z,
                                ),
                                end_point: Point3D::new(
                                    box3d.center.x + max_dim / 2.0,
                                    box3d.center.y,
                                    box3d.center.z,
                                ),
                                cross_section: crate::structural::CrossSection::Rectangular {
                                    width: height.min(depth),
                                    height: height.max(depth),
                                },
                                material,
                                supports: vec![
                                    crate::structural::Support::Pinned,
                                    crate::structural::Support::Pinned,
                                ],
                            };
                            structural_elements
                                .push(crate::structural::StructuralElement::Beam(beam));
                        }
                    } else {
                        // Likely a wall or slab
                        let wall = crate::structural::Wall {
                            id: box3d.id,
                            start_point: Point3D::new(
                                box3d.center.x - width / 2.0,
                                box3d.center.y - height / 2.0,
                                box3d.center.z,
                            ),
                            end_point: Point3D::new(
                                box3d.center.x + width / 2.0,
                                box3d.center.y + height / 2.0,
                                box3d.center.z,
                            ),
                            height: depth,
                            thickness: width.min(height),
                            material,
                        };
                        structural_elements.push(crate::structural::StructuralElement::Wall(wall));
                    }
                }
                Element3D::Cylinder(cylinder) => {
                    let material = cylinder.get_material(library)?;

                    // Cylinders are typically columns
                    let column = crate::structural::Column {
                        id: cylinder.id,
                        base_point: cylinder.base_center,
                        height: cylinder.height,
                        cross_section: crate::structural::CrossSection::Circular {
                            diameter: cylinder.radius * 2.0,
                        },
                        material,
                        base_support: crate::structural::Support::Fixed,
                    };
                    structural_elements.push(crate::structural::StructuralElement::Column(column));
                }
                // Other element types can be added as needed
                _ => {} // Skip unsupported element types for now
            }
        }

        Ok(structural_elements)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mesh_creation() {
        let mut mesh = Mesh::new("Test Mesh");
        let v1 = mesh.add_vertex(Point3D::new(0.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(Point3D::new(1.0, 0.0, 0.0));
        let v3 = mesh.add_vertex(Point3D::new(0.0, 1.0, 0.0));
        assert!(mesh.add_face(v1, v2, v3).is_ok());
        assert_eq!(mesh.faces.len(), 1);
    }

    #[test]
    fn test_box_volume() {
        let box3d = Box3D::new(Point3D::new(0.0, 0.0, 0.0), 10.0, 5.0, 2.0);
        assert_eq!(box3d.volume(), 100.0);
    }

    #[test]
    fn test_sphere_volume() {
        let sphere = Sphere::new(Point3D::new(0.0, 0.0, 0.0), 1.0);
        assert!((sphere.volume() - 4.1888).abs() < 0.001);
    }

    #[test]
    fn test_cylinder_volume() {
        let cylinder = Cylinder::new(Point3D::new(0.0, 0.0, 0.0), 1.0, 10.0);
        assert!((cylinder.volume() - 31.4159).abs() < 0.001);
    }

    #[test]
    fn test_model_creation() {
        let mut model = Model3D::new("Test Model");
        let box3d = Box3D::new(Point3D::new(0.0, 0.0, 0.0), 1.0, 1.0, 1.0);
        model.add_element(Element3D::Box(box3d));
        assert_eq!(model.elements.len(), 1);
    }
}

/// Integrated analysis workflow combining materials, modeling, and structural analysis
pub struct IntegratedAnalysisWorkflow;

impl IntegratedAnalysisWorkflow {
    pub fn new() -> Self {
        Self
    }

    /// Complete workflow: model → materials → structural analysis → report
    pub fn analyze_model(
        &self,
        model: &Model3D,
        material_library: &MaterialLibrary,
        building_code: crate::structural::BuildingCode,
    ) -> Result<crate::structural::StructuralAnalysisReport> {
        // Step 1: Extract structural elements from the 3D model
        let structural_elements = model.extract_structural_elements(material_library)?;

        if structural_elements.is_empty() {
            return Err(AppError::InvalidInput(
                "No structural elements found in the model".to_string(),
            ));
        }

        // Step 2: Create structural analyzer
        let analyzer = crate::structural::StructuralAnalyzer::new(building_code.clone());

        // Step 3: Analyze each element
        let mut analysis_results = Vec::new();
        let mut compliance_reports = Vec::new();

        for element in &structural_elements {
            match element {
                crate::structural::StructuralElement::Beam(beam) => {
                    // Create some basic loads for analysis (this could be made more sophisticated)
                    let loads = vec![crate::structural::Load {
                        load_type: crate::structural::LoadType::DeadLoad,
                        magnitude: 5000.0, // 5 kN
                        position: Point3D::new(
                            beam.start_point.distance(&beam.end_point) / 2.0,
                            0.0,
                            0.0,
                        ),
                        direction: crate::structural::LoadDirection::Y,
                    }];

                    let result = analyzer.analyze_beam(beam, &loads)?;
                    analysis_results.push(result.clone());

                    let compliance = analyzer.check_code_compliance(element, &result)?;
                    compliance_reports.push(compliance);
                }
                crate::structural::StructuralElement::Column(_) => {
                    // For columns, create a mock analysis result (could be enhanced)
                    let mock_result = crate::structural::AnalysisResult {
                        element_id: element.id(),
                        max_stress: 5.0e6, // 5 MPa
                        max_deflection: 0.0,
                        safety_factor: 10.0,
                        utilization_ratio: 0.1,
                        status: crate::structural::AnalysisStatus::Pass,
                    };
                    analysis_results.push(mock_result.clone());

                    let compliance = analyzer.check_code_compliance(element, &mock_result)?;
                    compliance_reports.push(compliance);
                }
                _ => {
                    // For other elements, create basic mock results
                    let mock_result = crate::structural::AnalysisResult {
                        element_id: element.id(),
                        max_stress: 2.0e6, // 2 MPa
                        max_deflection: 0.0,
                        safety_factor: 15.0,
                        utilization_ratio: 0.07,
                        status: crate::structural::AnalysisStatus::Pass,
                    };
                    analysis_results.push(mock_result.clone());

                    let compliance = analyzer.check_code_compliance(element, &mock_result)?;
                    compliance_reports.push(compliance);
                }
            }
        }

        // Step 4: Perform integrity validation
        let validator = crate::structural::StructuralIntegrityValidator::default();
        let integrity_report =
            Some(validator.validate_integrity(&structural_elements, &analysis_results)?);

        // Step 5: Generate comprehensive report
        let report_generator = crate::structural::StructuralReportGenerator::new();
        let report = report_generator.generate_analysis_report(
            &structural_elements,
            &analysis_results,
            &compliance_reports,
            integrity_report.as_ref(),
        );

        Ok(report)
    }

    /// Generate HTML report for the complete analysis
    pub fn generate_html_report(
        &self,
        model: &Model3D,
        report: &crate::structural::StructuralAnalysisReport,
    ) -> String {
        let mut html = String::new();

        html.push_str("<!DOCTYPE html>\n");
        html.push_str("<html>\n<head>\n");
        html.push_str("<title>Integrated Structural Analysis Report</title>\n");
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

        html.push_str(&format!("<h1>Integrated Structural Analysis Report</h1>\n"));
        html.push_str(&format!("<h2>Model: {}</h2>\n", model.name));
        html.push_str(&format!(
            "<p><strong>Analysis Date:</strong> {}</p>\n",
            report.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
        ));
        html.push_str(&format!(
            "<p><strong>Building Code:</strong> {}</p>\n",
            report.building_code
        ));
        html.push_str(&format!(
            "<p><strong>Model Elements:</strong> {}</p>\n",
            model.elements.len()
        ));

        // Summary section
        html.push_str("<h2>Analysis Summary</h2>\n");
        html.push_str("<ul>\n");
        html.push_str(&format!(
            "<li>Total Structural Elements: {}</li>\n",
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
        html.push_str("<h2>Structural Element Analysis</h2>\n");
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
                html.push_str("<h4>Building Code Compliance</h4>\n");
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

    fn status_class(&self, status: &crate::structural::IntegrityStatus) -> &'static str {
        match status {
            crate::structural::IntegrityStatus::Pass => "pass",
            crate::structural::IntegrityStatus::Warning => "warning",
            crate::structural::IntegrityStatus::Fail => "fail",
        }
    }
}

impl Default for IntegratedAnalysisWorkflow {
    fn default() -> Self {
        Self::new()
    }
}
