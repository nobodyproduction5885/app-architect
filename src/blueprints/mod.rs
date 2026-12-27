// Blueprint Generation Module
// Generates architectural blueprints from 2D drawings and 3D models

use crate::core::{AppError, Point2D, Result};
use crate::drafting::{Drawing2D, Element2D};
use crate::modeling::Model3D;
use printpdf::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Blueprint types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlueprintType {
    FloorPlan,
    Elevation,
    Section,
    SitePlan,
    Detail,
    Electrical,
    Plumbing,
    HVAC,
}

/// Blueprint scale
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BlueprintScale {
    FullSize,
    HalfSize,
    QuarterSize,
    EighthSize,
    Custom(f64),
}

impl BlueprintScale {
    pub fn factor(&self) -> f64 {
        match self {
            BlueprintScale::FullSize => 1.0,
            BlueprintScale::HalfSize => 0.5,
            BlueprintScale::QuarterSize => 0.25,
            BlueprintScale::EighthSize => 0.125,
            BlueprintScale::Custom(factor) => *factor,
        }
    }
}

/// Blueprint annotation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlueprintAnnotation {
    pub id: Uuid,
    pub position: Point2D,
    pub text: String,
    pub annotation_type: AnnotationType,
    pub layer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnnotationType {
    Dimension,
    Label,
    Note,
    Symbol,
}

/// Blueprint viewport/cut
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Viewport {
    pub id: Uuid,
    pub name: String,
    pub position: Point2D,
    pub width: f64,
    pub height: f64,
    pub scale: BlueprintScale,
    pub view_type: ViewType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ViewType {
    Plan,
    Elevation,
    Section,
    Isometric,
}

/// Architectural blueprint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blueprint {
    pub id: Uuid,
    pub name: String,
    pub blueprint_type: BlueprintType,
    pub scale: BlueprintScale,
    pub paper_size: PaperSize,
    pub elements: Vec<Element2D>,
    pub annotations: Vec<BlueprintAnnotation>,
    pub viewports: Vec<Viewport>,
    pub layers: Vec<String>,
    pub title_block: TitleBlock,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub modified_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PaperSize {
    A4,
    A3,
    A2,
    A1,
    A0,
    Letter,
    Legal,
    Custom { width: f64, height: f64 },
}

impl PaperSize {
    pub fn dimensions_mm(&self) -> (f64, f64) {
        match self {
            PaperSize::A4 => (210.0, 297.0),
            PaperSize::A3 => (297.0, 420.0),
            PaperSize::A2 => (420.0, 594.0),
            PaperSize::A1 => (594.0, 841.0),
            PaperSize::A0 => (841.0, 1189.0),
            PaperSize::Letter => (216.0, 279.0),
            PaperSize::Legal => (216.0, 356.0),
            PaperSize::Custom { width, height } => (*width, *height),
        }
    }
}

/// Title block information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TitleBlock {
    pub project_name: String,
    pub drawing_title: String,
    pub drawing_number: String,
    pub revision: String,
    pub date: String,
    pub drawn_by: String,
    pub checked_by: String,
    pub approved_by: String,
    pub scale_text: String,
    pub sheet_number: String,
}

impl Blueprint {
    pub fn new(name: impl Into<String>, blueprint_type: BlueprintType) -> Self {
        let now = chrono::Utc::now();
        let name = name.into();
        Self {
            id: Uuid::new_v4(),
            name: name.clone(),
            blueprint_type,
            scale: BlueprintScale::QuarterSize,
            paper_size: PaperSize::A3,
            elements: Vec::new(),
            annotations: Vec::new(),
            viewports: Vec::new(),
            layers: vec![
                "walls".to_string(),
                "doors".to_string(),
                "windows".to_string(),
            ],
            title_block: TitleBlock {
                project_name: String::new(),
                drawing_title: name,
                drawing_number: String::new(),
                revision: "A".to_string(),
                date: now.format("%Y-%m-%d").to_string(),
                drawn_by: String::new(),
                checked_by: String::new(),
                approved_by: String::new(),
                scale_text: "1:50".to_string(),
                sheet_number: "1".to_string(),
            },
            created_at: now,
            modified_at: now,
        }
    }

    /// Generate floor plan blueprint from 2D drawing
    pub fn from_drawing(drawing: &Drawing2D, blueprint_type: BlueprintType) -> Result<Self> {
        let mut blueprint = Self::new(
            format!(
                "{} - {}",
                drawing.name,
                blueprint_type_to_string(blueprint_type)
            ),
            blueprint_type,
        );

        // Copy elements from drawing
        blueprint.elements = drawing.elements.clone();

        // Add standard layers
        blueprint.layers.extend(drawing.layers.clone());
        blueprint.layers.dedup();

        // Generate title block
        blueprint.title_block.drawing_title =
            format!("{} Plan", blueprint_type_to_string(blueprint_type));
        blueprint.title_block.project_name = "Generated Project".to_string();

        // Add viewport for the entire drawing
        if let Some((min_point, max_point)) = drawing.bounding_box() {
            let viewport = Viewport {
                id: Uuid::new_v4(),
                name: "Main View".to_string(),
                position: Point2D::new(50.0, 50.0), // Margin from paper edge
                width: max_point.x - min_point.x,
                height: max_point.y - min_point.y,
                scale: BlueprintScale::QuarterSize,
                view_type: ViewType::Plan,
            };
            blueprint.viewports.push(viewport);
        }

        Ok(blueprint)
    }

    /// Generate elevation blueprint from 3D model
    pub fn elevation_from_model(model: &Model3D, direction: ElevationDirection) -> Result<Self> {
        let mut blueprint = Self::new(
            format!(
                "{} Elevation - {}",
                model.name,
                direction_to_string(direction)
            ),
            BlueprintType::Elevation,
        );

        // This would project the 3D model onto a 2D plane based on direction
        // For now, create a placeholder elevation
        blueprint.title_block.drawing_title =
            format!("{} Elevation", direction_to_string(direction));

        Ok(blueprint)
    }

    /// Add dimension annotation
    pub fn add_dimension(
        &mut self,
        start: Point2D,
        end: Point2D,
        offset: f64,
        text: impl Into<String>,
    ) {
        let mid_point = Point2D::new((start.x + end.x) / 2.0, (start.y + end.y) / 2.0);

        let annotation = BlueprintAnnotation {
            id: Uuid::new_v4(),
            position: mid_point,
            text: text.into(),
            annotation_type: AnnotationType::Dimension,
            layer: "dimensions".to_string(),
        };

        self.annotations.push(annotation);
        self.ensure_layer("dimensions");
    }

    /// Add label annotation
    pub fn add_label(&mut self, position: Point2D, text: impl Into<String>) {
        let annotation = BlueprintAnnotation {
            id: Uuid::new_v4(),
            position,
            text: text.into(),
            annotation_type: AnnotationType::Label,
            layer: "labels".to_string(),
        };

        self.annotations.push(annotation);
        self.ensure_layer("labels");
    }

    fn ensure_layer(&mut self, layer: impl Into<String>) {
        let layer_name = layer.into();
        if !self.layers.contains(&layer_name) {
            self.layers.push(layer_name);
        }
    }

    /// Export blueprint to different formats
    pub fn export(&self, format: ExportFormat) -> Result<Vec<u8>> {
        match format {
            ExportFormat::PDF => self.export_pdf(),
            ExportFormat::DWG => self.export_dwg(),
            ExportFormat::SVG => self.export_svg(),
        }
    }

    /// Export blueprint as PDF
    fn export_pdf(&self) -> Result<Vec<u8>> {
        use std::io::BufWriter;

        // Create a new PDF document
        let (doc, page1, layer1) = PdfDocument::new(
            &self.title_block.drawing_title,
            Mm(210.0), // A4 width
            Mm(297.0), // A4 height
            "Layer 1",
        );

        let current_layer = doc.get_page(page1).get_layer(layer1);

        // Add title block information
        let font = doc.add_builtin_font(BuiltinFont::Helvetica)?;
        current_layer.use_text(
            &self.title_block.drawing_title,
            14.0,
            Mm(10.0),
            Mm(280.0),
            &font,
        );
        current_layer.use_text(
            &format!("Scale: {}", self.title_block.scale_text),
            10.0,
            Mm(10.0),
            Mm(270.0),
            &font,
        );
        current_layer.use_text(
            &format!("Type: {}", self.blueprint_type_to_string()),
            10.0,
            Mm(10.0),
            Mm(260.0),
            &font,
        );
        current_layer.use_text(
            &format!("Date: {}", self.title_block.date),
            10.0,
            Mm(10.0),
            Mm(250.0),
            &font,
        );

        // Draw viewport border
        if let Some(viewport) = self.viewports.first() {
            // Draw simple rectangle using lines
            let border_color = Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None));
            current_layer.set_outline_color(border_color);
            current_layer.set_outline_thickness(1.0);

            // Top line
            current_layer.add_line(Line {
                points: vec![
                    (
                        Point::new(
                            Mm(viewport.position.x as f32),
                            Mm(viewport.position.y as f32),
                        ),
                        false,
                    ),
                    (
                        Point::new(
                            Mm((viewport.position.x + viewport.width) as f32),
                            Mm(viewport.position.y as f32),
                        ),
                        false,
                    ),
                ],
                is_closed: false,
            });

            // Right line
            current_layer.add_line(Line {
                points: vec![
                    (
                        Point::new(
                            Mm((viewport.position.x + viewport.width) as f32),
                            Mm(viewport.position.y as f32),
                        ),
                        false,
                    ),
                    (
                        Point::new(
                            Mm((viewport.position.x + viewport.width) as f32),
                            Mm((viewport.position.y + viewport.height) as f32),
                        ),
                        false,
                    ),
                ],
                is_closed: false,
            });

            // Bottom line
            current_layer.add_line(Line {
                points: vec![
                    (
                        Point::new(
                            Mm((viewport.position.x + viewport.width) as f32),
                            Mm((viewport.position.y + viewport.height) as f32),
                        ),
                        false,
                    ),
                    (
                        Point::new(
                            Mm(viewport.position.x as f32),
                            Mm((viewport.position.y + viewport.height) as f32),
                        ),
                        false,
                    ),
                ],
                is_closed: false,
            });

            // Left line
            current_layer.add_line(Line {
                points: vec![
                    (
                        Point::new(
                            Mm(viewport.position.x as f32),
                            Mm((viewport.position.y + viewport.height) as f32),
                        ),
                        false,
                    ),
                    (
                        Point::new(
                            Mm(viewport.position.x as f32),
                            Mm(viewport.position.y as f32),
                        ),
                        false,
                    ),
                ],
                is_closed: false,
            });
        }

        // Add annotations
        for annotation in &self.annotations {
            current_layer.use_text(
                &annotation.text,
                8.0,
                Mm(annotation.position.x as f32),
                Mm(annotation.position.y as f32),
                &font,
            );
        }

        // Save the PDF to bytes
        let mut bytes = Vec::new();
        {
            let mut writer = BufWriter::new(&mut bytes);
            doc.save(&mut writer)?;
        }
        Ok(bytes)
    }

    /// Deliberately refuse fake DWG exports: DWG is a binary CAD format.
    fn export_dwg(&self) -> Result<Vec<u8>> {
        Err(AppError::OperationFailed(
            "DWG export is unsupported; use the concept JSON handoff for CAD integration"
                .to_string(),
        ))
    }

    fn export_svg(&self) -> Result<Vec<u8>> {
        // Simple SVG export placeholder
        let svg_content = format!(
            r#"<svg width="800" height="600" xmlns="http://www.w3.org/2000/svg">
                <text x="10" y="20" font-family="Arial" font-size="16">{}</text>
                <text x="10" y="40" font-family="Arial" font-size="12">Scale: {}</text>
                <text x="10" y="60" font-family="Arial" font-size="12">Type: {}</text>
            </svg>"#,
            escape_xml(&self.title_block.drawing_title),
            escape_xml(&self.title_block.scale_text),
            self.blueprint_type_to_string()
        );

        Ok(svg_content.into_bytes())
    }

    pub fn blueprint_type_to_string(&self) -> &'static str {
        match self.blueprint_type {
            BlueprintType::FloorPlan => "Floor Plan",
            BlueprintType::Elevation => "Elevation",
            BlueprintType::Section => "Section",
            BlueprintType::SitePlan => "Site Plan",
            BlueprintType::Detail => "Detail",
            BlueprintType::Electrical => "Electrical",
            BlueprintType::Plumbing => "Plumbing",
            BlueprintType::HVAC => "HVAC",
        }
    }
}


fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[derive(Debug, Clone, Copy)]
pub enum ElevationDirection {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, Copy)]
pub enum ExportFormat {
    PDF,
    DWG,
    SVG,
}

fn direction_to_string(direction: ElevationDirection) -> &'static str {
    match direction {
        ElevationDirection::North => "North",
        ElevationDirection::South => "South",
        ElevationDirection::East => "East",
        ElevationDirection::West => "West",
    }
}

fn blueprint_type_to_string(blueprint_type: BlueprintType) -> &'static str {
    match blueprint_type {
        BlueprintType::FloorPlan => "Floor Plan",
        BlueprintType::Elevation => "Elevation",
        BlueprintType::Section => "Section",
        BlueprintType::SitePlan => "Site Plan",
        BlueprintType::Detail => "Detail",
        BlueprintType::Electrical => "Electrical",
        BlueprintType::Plumbing => "Plumbing",
        BlueprintType::HVAC => "HVAC",
    }
}

/// Blueprint generator utility
pub struct BlueprintGenerator;

impl BlueprintGenerator {
    pub fn new() -> Self {
        Self
    }

    /// Generate complete set of blueprints for a project
    pub fn generate_project_blueprints(
        &self,
        drawings: &[Drawing2D],
        models: &[Model3D],
    ) -> Result<Vec<Blueprint>> {
        let mut blueprints = Vec::new();

        // Generate floor plans from drawings
        for drawing in drawings {
            if let Ok(floor_plan) = Blueprint::from_drawing(drawing, BlueprintType::FloorPlan) {
                blueprints.push(floor_plan);
            }
        }

        // Generate elevations from models
        for model in models {
            for direction in &[
                ElevationDirection::North,
                ElevationDirection::South,
                ElevationDirection::East,
                ElevationDirection::West,
            ] {
                if let Ok(elevation) = Blueprint::elevation_from_model(model, *direction) {
                    blueprints.push(elevation);
                }
            }
        }

        Ok(blueprints)
    }
}

impl Default for BlueprintGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drafting::Line;

    #[test]
    fn test_blueprint_creation() {
        let blueprint = Blueprint::new("Test Blueprint", BlueprintType::FloorPlan);
        assert_eq!(blueprint.name, "Test Blueprint");
        assert_eq!(blueprint.blueprint_type, BlueprintType::FloorPlan);
    }

    #[test]
    fn dwg_never_masquerades_as_valid_cad() {
        let blueprint = Blueprint::new("Test", BlueprintType::FloorPlan);
        assert!(blueprint.export(ExportFormat::DWG).is_err());
    }

    #[test]
    fn svg_title_is_xml_escaped() {
        let blueprint = Blueprint::new("A & <B>", BlueprintType::FloorPlan);
        let svg = blueprint.export(ExportFormat::SVG).expect("svg");
        let rendered = String::from_utf8(svg).expect("utf8");
        assert!(rendered.contains("A &amp; &lt;B&gt;"));
        assert!(!rendered.contains("A & <B>"));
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
        let models = vec![Model3D::new("Test Model")];

        let blueprints = generator
            .generate_project_blueprints(&drawings, &models)
            .unwrap();
        assert!(!blueprints.is_empty());
    }
}
