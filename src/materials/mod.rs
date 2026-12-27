// Materials Library Module
// Specializes in welding, carpentry, masonry, and other building materials

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Material categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialCategory {
    Welding,
    Carpentry,
    Masonry,
    Concrete,
    Steel,
    Wood,
    Glass,
    Insulation,
    Roofing,
    Plumbing,
    Electrical,
    Finishing,
}

/// Material properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    pub id: Uuid,
    pub name: String,
    pub category: MaterialCategory,
    pub description: String,
    pub unit: String,
    pub unit_cost: f64,
    pub density: f64,
    pub strength: Option<f64>,
    pub thermal_conductivity: Option<f64>,
    pub fire_rating: Option<String>,
    pub sustainability_rating: f64,
    pub supplier: String,
    pub specifications: Vec<Specification>,
}

/// Material specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Specification {
    pub key: String,
    pub value: String,
    pub unit: Option<String>,
}

impl Material {
    pub fn new(name: impl Into<String>, category: MaterialCategory, unit_cost: f64) -> Self {
        let density = match category {
            MaterialCategory::Steel => 7850.0,    // kg/m³
            MaterialCategory::Concrete => 2400.0, // kg/m³
            MaterialCategory::Wood => 600.0,      // kg/m³ (average)
            MaterialCategory::Glass => 2500.0,    // kg/m³
            MaterialCategory::Insulation => 50.0, // kg/m³ (average)
            _ => 1000.0,                          // default density
        };

        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            category,
            description: String::new(),
            unit: "unit".to_string(),
            unit_cost,
            density,
            strength: None,
            thermal_conductivity: None,
            fire_rating: None,
            sustainability_rating: 0.5,
            supplier: String::new(),
            specifications: Vec::new(),
        }
    }
}

/// Welding materials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeldingMaterial {
    pub base: Material,
    pub electrode_type: String,
    pub welding_process: WeldingProcess,
    pub joint_type: Vec<JointType>,
    pub recommended_current: (f64, f64),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WeldingProcess {
    SMAW, // Shielded Metal Arc Welding
    GMAW, // Gas Metal Arc Welding
    GTAW, // Gas Tungsten Arc Welding
    FCAW, // Flux-Cored Arc Welding
    SAW,  // Submerged Arc Welding
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JointType {
    ButtJoint,
    CornerJoint,
    TJoint,
    LapJoint,
    EdgeJoint,
}

/// Carpentry materials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarpentryMaterial {
    pub base: Material,
    pub wood_type: WoodType,
    pub grade: String,
    pub moisture_content: f64,
    pub treatment: Option<String>,
    pub dimensions: Option<(f64, f64, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WoodType {
    Hardwood(String),
    Softwood(String),
    Engineered(String),
    Composite,
}

/// Masonry materials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasonryMaterial {
    pub base: Material,
    pub masonry_type: MasonryType,
    pub compressive_strength: f64,
    pub water_absorption: f64,
    pub dimensions: (f64, f64, f64),
    pub mortar_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MasonryType {
    Brick,
    ConcreteBlock,
    Stone(String),
    AAC, // Autoclaved Aerated Concrete
}

/// Material library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialLibrary {
    pub materials: Vec<Material>,
    pub welding_materials: Vec<WeldingMaterial>,
    pub carpentry_materials: Vec<CarpentryMaterial>,
    pub masonry_materials: Vec<MasonryMaterial>,
}

impl MaterialLibrary {
    pub fn new() -> Self {
        let mut library = Self {
            materials: Vec::new(),
            welding_materials: Vec::new(),
            carpentry_materials: Vec::new(),
            masonry_materials: Vec::new(),
        };

        // Initialize with default materials
        library.initialize_defaults();
        library
    }

    fn initialize_defaults(&mut self) {
        // Welding materials
        self.welding_materials.push(WeldingMaterial {
            base: Material::new("E7018 Electrode", MaterialCategory::Welding, 2.50),
            electrode_type: "E7018".to_string(),
            welding_process: WeldingProcess::SMAW,
            joint_type: vec![JointType::ButtJoint, JointType::CornerJoint],
            recommended_current: (90.0, 165.0),
        });

        // Carpentry materials
        self.carpentry_materials.push(CarpentryMaterial {
            base: Material::new("Oak Lumber", MaterialCategory::Carpentry, 8.50),
            wood_type: WoodType::Hardwood("Red Oak".to_string()),
            grade: "Select".to_string(),
            moisture_content: 8.0,
            treatment: None,
            dimensions: Some((2400.0, 100.0, 50.0)),
        });

        // Masonry materials
        self.masonry_materials.push(MasonryMaterial {
            base: Material::new("Clay Brick", MaterialCategory::Masonry, 0.85),
            masonry_type: MasonryType::Brick,
            compressive_strength: 20.0,
            water_absorption: 8.0,
            dimensions: (230.0, 110.0, 76.0),
            mortar_type: Some("Type N".to_string()),
        });

        // General materials
        self.materials.push(Material::new(
            "Structural Steel",
            MaterialCategory::Steel,
            1200.0,
        ));
        self.materials.push(Material::new(
            "Concrete Mix",
            MaterialCategory::Concrete,
            120.0,
        ));
        self.materials.push(Material::new(
            "Tempered Glass",
            MaterialCategory::Glass,
            95.0,
        ));
    }

    pub fn add_material(&mut self, material: Material) {
        self.materials.push(material);
    }

    pub fn find_by_category(&self, category: MaterialCategory) -> Vec<&Material> {
        self.materials
            .iter()
            .filter(|m| m.category == category)
            .collect()
    }

    pub fn find_by_name(&self, name: &str) -> Option<&Material> {
        self.materials
            .iter()
            .find(|m| m.name.to_lowercase().contains(&name.to_lowercase()))
    }

    pub fn get_welding_materials(&self) -> &[WeldingMaterial] {
        &self.welding_materials
    }

    pub fn get_carpentry_materials(&self) -> &[CarpentryMaterial] {
        &self.carpentry_materials
    }

    pub fn get_masonry_materials(&self) -> &[MasonryMaterial] {
        &self.masonry_materials
    }
}

impl Default for MaterialLibrary {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_material_creation() {
        let material = Material::new("Test Material", MaterialCategory::Steel, 100.0);
        assert_eq!(material.name, "Test Material");
        assert_eq!(material.unit_cost, 100.0);
    }

    #[test]
    fn test_library_initialization() {
        let library = MaterialLibrary::new();
        assert!(!library.materials.is_empty());
        assert!(!library.welding_materials.is_empty());
        assert!(!library.carpentry_materials.is_empty());
        assert!(!library.masonry_materials.is_empty());
    }

    #[test]
    fn test_find_by_category() {
        let library = MaterialLibrary::new();
        let steel_materials = library.find_by_category(MaterialCategory::Steel);
        assert!(!steel_materials.is_empty());
    }

    #[test]
    fn test_find_by_name() {
        let library = MaterialLibrary::new();
        let result = library.find_by_name("steel");
        assert!(result.is_some());
    }
}
