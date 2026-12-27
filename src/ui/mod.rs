// UI Module
// Modern, touch-friendly user interface components

use crate::core::{Color, Point2D};
use serde::{Deserialize, Serialize};

/// UI Theme configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub primary_color: Color,
    pub secondary_color: Color,
    pub background_color: Color,
    pub text_color: Color,
    pub accent_color: Color,
    pub font_family: String,
    pub font_size_base: f64,
}

impl Theme {
    pub fn modern_light() -> Self {
        Self {
            name: "Modern Light".to_string(),
            primary_color: Color::rgb(41, 128, 185),
            secondary_color: Color::rgb(52, 152, 219),
            background_color: Color::rgb(255, 255, 255),
            text_color: Color::rgb(33, 33, 33),
            accent_color: Color::rgb(231, 76, 60),
            font_family: "Inter, system-ui, sans-serif".to_string(),
            font_size_base: 16.0,
        }
    }

    pub fn modern_dark() -> Self {
        Self {
            name: "Modern Dark".to_string(),
            primary_color: Color::rgb(52, 152, 219),
            secondary_color: Color::rgb(41, 128, 185),
            background_color: Color::rgb(30, 30, 30),
            text_color: Color::rgb(240, 240, 240),
            accent_color: Color::rgb(231, 76, 60),
            font_family: "Inter, system-ui, sans-serif".to_string(),
            font_size_base: 16.0,
        }
    }
}

/// Touch gesture types
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum TouchGesture {
    Tap,
    DoubleTap,
    LongPress,
    Swipe(SwipeDirection),
    Pinch(f64),   // Scale factor
    Rotate(f64),  // Angle in degrees
    Pan(Point2D), // Delta movement
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum SwipeDirection {
    Up,
    Down,
    Left,
    Right,
}

/// Tool for design operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DesignTool {
    Select,
    Line,
    Rectangle,
    Circle,
    Polygon,
    Text,
    Dimension,
    Pan,
    Zoom,
    Rotate,
    Extrude,
    Mirror,
    Array,
}

/// UI Canvas for drawing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Canvas {
    pub width: f64,
    pub height: f64,
    pub zoom: f64,
    pub pan_offset: Point2D,
    pub active_tool: DesignTool,
    pub grid_visible: bool,
    pub grid_size: f64,
    pub snap_to_grid: bool,
}

impl Canvas {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            zoom: 1.0,
            pan_offset: Point2D::new(0.0, 0.0),
            active_tool: DesignTool::Select,
            grid_visible: true,
            grid_size: 10.0,
            snap_to_grid: true,
        }
    }

    pub fn zoom_in(&mut self, factor: f64) {
        self.zoom *= factor;
        self.zoom = self.zoom.min(10.0);
    }

    pub fn zoom_out(&mut self, factor: f64) {
        self.zoom /= factor;
        self.zoom = self.zoom.max(0.1);
    }

    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan_offset = Point2D::new(0.0, 0.0);
    }

    pub fn screen_to_world(&self, screen_point: Point2D) -> Point2D {
        Point2D::new(
            (screen_point.x - self.pan_offset.x) / self.zoom,
            (screen_point.y - self.pan_offset.y) / self.zoom,
        )
    }

    pub fn world_to_screen(&self, world_point: Point2D) -> Point2D {
        Point2D::new(
            world_point.x * self.zoom + self.pan_offset.x,
            world_point.y * self.zoom + self.pan_offset.y,
        )
    }
}

/// Drag and drop handler
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DragDropHandler {
    pub dragging: bool,
    pub drag_start: Option<Point2D>,
    pub drag_current: Option<Point2D>,
    pub drop_target: Option<String>,
}

impl DragDropHandler {
    pub fn new() -> Self {
        Self {
            dragging: false,
            drag_start: None,
            drag_current: None,
            drop_target: None,
        }
    }

    pub fn start_drag(&mut self, point: Point2D) {
        self.dragging = true;
        self.drag_start = Some(point);
        self.drag_current = Some(point);
    }

    pub fn update_drag(&mut self, point: Point2D) {
        if self.dragging {
            self.drag_current = Some(point);
        }
    }

    pub fn end_drag(&mut self, target: Option<String>) {
        self.dragging = false;
        self.drop_target = target;
    }

    pub fn cancel_drag(&mut self) {
        self.dragging = false;
        self.drag_start = None;
        self.drag_current = None;
        self.drop_target = None;
    }
}

impl Default for DragDropHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Toolbar configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Toolbar {
    pub tools: Vec<DesignTool>,
    pub active_tool: DesignTool,
}

impl Toolbar {
    pub fn new() -> Self {
        Self {
            tools: vec![
                DesignTool::Select,
                DesignTool::Line,
                DesignTool::Rectangle,
                DesignTool::Circle,
                DesignTool::Polygon,
                DesignTool::Text,
                DesignTool::Dimension,
                DesignTool::Pan,
                DesignTool::Zoom,
            ],
            active_tool: DesignTool::Select,
        }
    }

    pub fn set_active_tool(&mut self, tool: DesignTool) {
        self.active_tool = tool;
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_creation() {
        let theme = Theme::modern_light();
        assert_eq!(theme.name, "Modern Light");
    }

    #[test]
    fn test_canvas_zoom() {
        let mut canvas = Canvas::new(800.0, 600.0);
        canvas.zoom_in(2.0);
        assert_eq!(canvas.zoom, 2.0);
        canvas.zoom_out(2.0);
        assert_eq!(canvas.zoom, 1.0);
    }

    #[test]
    fn test_canvas_coordinate_transform() {
        let canvas = Canvas::new(800.0, 600.0);
        let world = Point2D::new(100.0, 100.0);
        let screen = canvas.world_to_screen(world);
        let back = canvas.screen_to_world(screen);

        assert!((back.x - world.x).abs() < 0.001);
        assert!((back.y - world.y).abs() < 0.001);
    }

    #[test]
    fn test_drag_drop() {
        let mut handler = DragDropHandler::new();
        assert!(!handler.dragging);

        handler.start_drag(Point2D::new(10.0, 10.0));
        assert!(handler.dragging);

        handler.update_drag(Point2D::new(50.0, 50.0));
        assert_eq!(handler.drag_current, Some(Point2D::new(50.0, 50.0)));

        handler.end_drag(Some("target".to_string()));
        assert!(!handler.dragging);
        assert_eq!(handler.drop_target, Some("target".to_string()));
    }

    #[test]
    fn test_toolbar() {
        let mut toolbar = Toolbar::new();
        assert_eq!(toolbar.active_tool, DesignTool::Select);

        toolbar.set_active_tool(DesignTool::Line);
        assert_eq!(toolbar.active_tool, DesignTool::Line);
    }
}
