// 2D Drafting Module
// Provides tools for 2D architectural drawings

use crate::core::{AppError, Color, Point2D, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 2D drawing element types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Element2D {
    Line(Line),
    Rectangle(Rectangle),
    Circle(Circle),
    Arc(Arc),
    Polygon(Polygon),
    Text(Text),
    Dimension(Dimension),
}

/// Line in 2D space
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Line {
    pub id: Uuid,
    pub start: Point2D,
    pub end: Point2D,
    pub color: Color,
    pub thickness: f64,
    pub layer: String,
}

impl Line {
    pub fn new(start: Point2D, end: Point2D) -> Self {
        Self {
            id: Uuid::new_v4(),
            start,
            end,
            color: Color::rgb(0, 0, 0),
            thickness: 1.0,
            layer: "default".to_string(),
        }
    }

    pub fn length(&self) -> f64 {
        self.start.distance(&self.end)
    }
}

/// Rectangle in 2D space
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rectangle {
    pub id: Uuid,
    pub top_left: Point2D,
    pub width: f64,
    pub height: f64,
    pub color: Color,
    pub thickness: f64,
    pub filled: bool,
    pub layer: String,
}

impl Rectangle {
    pub fn new(top_left: Point2D, width: f64, height: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            top_left,
            width,
            height,
            color: Color::rgb(0, 0, 0),
            thickness: 1.0,
            filled: false,
            layer: "default".to_string(),
        }
    }

    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// Circle in 2D space
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Circle {
    pub id: Uuid,
    pub center: Point2D,
    pub radius: f64,
    pub color: Color,
    pub thickness: f64,
    pub filled: bool,
    pub layer: String,
}

impl Circle {
    pub fn new(center: Point2D, radius: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            center,
            radius,
            color: Color::rgb(0, 0, 0),
            thickness: 1.0,
            filled: false,
            layer: "default".to_string(),
        }
    }

    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

/// Arc in 2D space
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Arc {
    pub id: Uuid,
    pub center: Point2D,
    pub radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub color: Color,
    pub thickness: f64,
    pub layer: String,
}

impl Arc {
    pub fn new(center: Point2D, radius: f64, start_angle: f64, end_angle: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            center,
            radius,
            start_angle,
            end_angle,
            color: Color::rgb(0, 0, 0),
            thickness: 1.0,
            layer: "default".to_string(),
        }
    }
}

/// Polygon in 2D space
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Polygon {
    pub id: Uuid,
    pub points: Vec<Point2D>,
    pub color: Color,
    pub thickness: f64,
    pub filled: bool,
    pub layer: String,
}

impl Polygon {
    pub fn new(points: Vec<Point2D>) -> Result<Self> {
        if points.len() < 3 {
            return Err(AppError::InvalidInput(
                "Polygon requires at least three points".to_string(),
            ));
        }

        Ok(Self {
            id: Uuid::new_v4(),
            points,
            color: Color::rgb(0, 0, 0),
            thickness: 1.0,
            filled: false,
            layer: "default".to_string(),
        })
    }
}

/// Text annotation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Text {
    pub id: Uuid,
    pub position: Point2D,
    pub content: String,
    pub font_size: f64,
    pub color: Color,
    pub layer: String,
}

impl Text {
    pub fn new(position: Point2D, content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            position,
            content: content.into(),
            font_size: 12.0,
            color: Color::rgb(30, 30, 30),
            layer: "default".to_string(),
        }
    }
}

/// Dimension annotation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dimension {
    pub id: Uuid,
    pub start: Point2D,
    pub end: Point2D,
    pub offset: f64,
    pub text: String,
    pub layer: String,
}

impl Dimension {
    pub fn new(start: Point2D, end: Point2D, offset: f64, text: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            start,
            end,
            offset,
            text: text.into(),
            layer: "default".to_string(),
        }
    }
}

/// 2D Drawing canvas
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drawing2D {
    pub id: Uuid,
    pub name: String,
    pub elements: Vec<Element2D>,
    pub layers: Vec<String>,
    pub scale: f64,
    pub unit: String,
}

impl Drawing2D {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            elements: Vec::new(),
            layers: vec!["default".to_string()],
            scale: 1.0,
            unit: "mm".to_string(),
        }
    }

    pub fn add_element(&mut self, element: Element2D) {
        self.elements.push(element);
    }

    pub fn add_layer(&mut self, layer: impl Into<String>) -> Result<()> {
        let layer_name = layer.into();
        if self.layers.contains(&layer_name) {
            return Err(AppError::InvalidInput(format!(
                "Layer '{}' already exists",
                layer_name
            )));
        }
        self.layers.push(layer_name);
        Ok(())
    }

    pub fn ensure_layer(&mut self, layer: impl Into<String>) {
        let name = layer.into();
        if !self.layers.iter().any(|l| l == &name) {
            self.layers.push(name);
        }
    }

    pub fn remove_element(&mut self, id: Uuid) -> Result<()> {
        let index = self.elements.iter().position(|e| match e {
            Element2D::Line(l) => l.id == id,
            Element2D::Rectangle(r) => r.id == id,
            Element2D::Circle(c) => c.id == id,
            Element2D::Arc(a) => a.id == id,
            Element2D::Polygon(p) => p.id == id,
            Element2D::Text(t) => t.id == id,
            Element2D::Dimension(d) => d.id == id,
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

    pub fn element_count(&self) -> usize {
        self.elements.len()
    }

    pub fn bounding_box(&self) -> Option<(Point2D, Point2D)> {
        if self.elements.is_empty() {
            return None;
        }

        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for element in &self.elements {
            match element {
                Element2D::Line(line) => {
                    let xs = [line.start.x, line.end.x];
                    let ys = [line.start.y, line.end.y];
                    for (&x, &y) in xs.iter().zip(ys.iter()) {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                        min_y = min_y.min(y);
                        max_y = max_y.max(y);
                    }
                }
                Element2D::Rectangle(rect) => {
                    min_x = min_x.min(rect.top_left.x);
                    min_y = min_y.min(rect.top_left.y);
                    max_x = max_x.max(rect.top_left.x + rect.width);
                    max_y = max_y.max(rect.top_left.y + rect.height);
                }
                Element2D::Circle(circle) => {
                    min_x = min_x.min(circle.center.x - circle.radius);
                    min_y = min_y.min(circle.center.y - circle.radius);
                    max_x = max_x.max(circle.center.x + circle.radius);
                    max_y = max_y.max(circle.center.y + circle.radius);
                }
                Element2D::Arc(arc) => {
                    min_x = min_x.min(arc.center.x - arc.radius);
                    min_y = min_y.min(arc.center.y - arc.radius);
                    max_x = max_x.max(arc.center.x + arc.radius);
                    max_y = max_y.max(arc.center.y + arc.radius);
                }
                Element2D::Polygon(poly) => {
                    for point in &poly.points {
                        min_x = min_x.min(point.x);
                        max_x = max_x.max(point.x);
                        min_y = min_y.min(point.y);
                        max_y = max_y.max(point.y);
                    }
                }
                Element2D::Text(text) => {
                    min_x = min_x.min(text.position.x);
                    max_x = max_x.max(text.position.x);
                    min_y = min_y.min(text.position.y);
                    max_y = max_y.max(text.position.y);
                }
                Element2D::Dimension(dim) => {
                    let xs = [dim.start.x, dim.end.x];
                    let ys = [dim.start.y, dim.end.y];
                    for (&x, &y) in xs.iter().zip(ys.iter()) {
                        min_x = min_x.min(x);
                        max_x = max_x.max(x);
                        min_y = min_y.min(y);
                        max_y = max_y.max(y);
                    }
                }
            }
        }

        Some((Point2D::new(min_x, min_y), Point2D::new(max_x, max_y)))
    }

    pub fn total_rectangular_area(&self) -> f64 {
        self.elements
            .iter()
            .filter_map(|element| match element {
                Element2D::Rectangle(rect) if rect.filled || rect.layer == "rooms" => {
                    Some(rect.area())
                }
                _ => None,
            })
            .sum()
    }

    pub fn add_room(
        &mut self,
        name: impl Into<String>,
        origin: Point2D,
        width: f64,
        height: f64,
    ) -> Result<Uuid> {
        if !width.is_finite() || !height.is_finite() {
            return Err(AppError::InvalidInput(
                "Room dimensions must be finite values".to_string(),
            ));
        }

        if width <= 0.0 || height <= 0.0 {
            return Err(AppError::InvalidInput(
                "Room dimensions must be greater than zero".to_string(),
            ));
        }

        self.ensure_layer("rooms");
        self.ensure_layer("annotations");

        let mut room_rect = Rectangle::new(origin, width, height);
        room_rect.layer = "rooms".to_string();
        room_rect.thickness = 0.35;
        let room_id = room_rect.id;

        self.add_element(Element2D::Rectangle(room_rect));

        let label_position = Point2D::new(origin.x + width / 2.0, origin.y + height / 2.0);
        let name = name.into();
        let mut label = Text::new(label_position, name.clone());
        label.layer = "annotations".to_string();
        label.font_size = 14.0;
        label.color = Color::rgb(80, 80, 80);
        self.add_element(Element2D::Text(label));

        Ok(room_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_creation() {
        let line = Line::new(Point2D::new(0.0, 0.0), Point2D::new(10.0, 0.0));
        assert_eq!(line.length(), 10.0);
    }

    #[test]
    fn test_rectangle_area() {
        let rect = Rectangle::new(Point2D::new(0.0, 0.0), 10.0, 5.0);
        assert_eq!(rect.area(), 50.0);
    }

    #[test]
    fn test_circle_area() {
        let circle = Circle::new(Point2D::new(0.0, 0.0), 10.0);
        assert!((circle.area() - 314.159).abs() < 0.01);
    }

    #[test]
    fn test_drawing_creation() {
        let mut drawing = Drawing2D::new("Test Drawing");
        assert_eq!(drawing.name, "Test Drawing");
        assert_eq!(drawing.elements.len(), 0);

        let line = Line::new(Point2D::new(0.0, 0.0), Point2D::new(10.0, 10.0));
        drawing.add_element(Element2D::Line(line));
        assert_eq!(drawing.elements.len(), 1);
    }

    #[test]
    fn test_layer_management() {
        let mut drawing = Drawing2D::new("Test");
        assert!(drawing.add_layer("walls").is_ok());
        assert!(drawing.add_layer("walls").is_err());
    }

    #[test]
    fn test_add_room_and_bounding_box() {
        let mut drawing = Drawing2D::new("Rooms");
        let room_id = drawing
            .add_room("Office", Point2D::new(0.0, 0.0), 5000.0, 4000.0)
            .expect("room added");

        assert_eq!(drawing.element_count(), 2);
        assert!(drawing.layers.contains(&"rooms".to_string()));

        let bbox = drawing.bounding_box();
        assert!(bbox.is_some());

        drawing.remove_element(room_id).expect("room removed");
    }

    #[test]
    fn test_add_room_rejects_invalid_dimensions() {
        let mut drawing = Drawing2D::new("Rooms");
        assert!(drawing
            .add_room("Zero Width", Point2D::new(0.0, 0.0), 0.0, 100.0)
            .is_err());
        assert!(drawing
            .add_room("NaN Height", Point2D::new(0.0, 0.0), 100.0, f64::NAN)
            .is_err());
        assert_eq!(drawing.element_count(), 0);
    }

    #[test]
    fn test_polygon_validation() {
        assert!(Polygon::new(vec![Point2D::new(0.0, 0.0), Point2D::new(1.0, 0.0)]).is_err());

        let polygon = Polygon::new(vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(1.0, 0.0),
            Point2D::new(0.0, 1.0),
        ])
        .expect("valid polygon");

        assert_eq!(polygon.points.len(), 3);
    }
}
