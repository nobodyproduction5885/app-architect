// Cost Estimation Module
// Provides accurate cost estimation for construction projects

use crate::core::{AppError, Result};
use crate::materials::{Material, MaterialLibrary};
use crate::observability::metrics;
use serde::{Deserialize, Serialize};
use tracing::{instrument, warn};
use uuid::Uuid;

/// Cost item in the estimate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostItem {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub quantity: f64,
    pub unit: String,
    pub unit_cost: f64,
    pub total_cost: f64,
    pub category: CostCategory,
}

/// Cost categories
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum CostCategory {
    Materials,
    Labor,
    Equipment,
    Permits,
    Overhead,
    Contingency,
}

impl CostItem {
    pub fn new(
        name: impl Into<String>,
        quantity: f64,
        unit_cost: f64,
        category: CostCategory,
    ) -> Self {
        let total = quantity * unit_cost;
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            description: String::new(),
            quantity,
            unit: "unit".to_string(),
            unit_cost,
            total_cost: total,
            category,
        }
    }

    pub fn recalculate(&mut self) {
        self.total_cost = self.quantity * self.unit_cost;
    }
}

/// Labor rate information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborRate {
    pub trade: String,
    pub hourly_rate: f64,
    pub productivity_factor: f64,
}

/// Cost estimate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostEstimate {
    pub id: Uuid,
    pub project_name: String,
    pub items: Vec<CostItem>,
    pub labor_rates: Vec<LaborRate>,
    pub contingency_percentage: f64,
    pub overhead_percentage: f64,
    pub tax_rate: f64,
}

impl CostEstimate {
    pub fn new(project_name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            project_name: project_name.into(),
            items: Vec::new(),
            labor_rates: Self::default_labor_rates(),
            contingency_percentage: 10.0,
            overhead_percentage: 15.0,
            tax_rate: 0.0,
        }
    }

    fn default_labor_rates() -> Vec<LaborRate> {
        vec![
            LaborRate {
                trade: "Carpenter".to_string(),
                hourly_rate: 45.0,
                productivity_factor: 1.0,
            },
            LaborRate {
                trade: "Welder".to_string(),
                hourly_rate: 55.0,
                productivity_factor: 1.0,
            },
            LaborRate {
                trade: "Mason".to_string(),
                hourly_rate: 50.0,
                productivity_factor: 1.0,
            },
            LaborRate {
                trade: "Electrician".to_string(),
                hourly_rate: 60.0,
                productivity_factor: 1.0,
            },
            LaborRate {
                trade: "Plumber".to_string(),
                hourly_rate: 58.0,
                productivity_factor: 1.0,
            },
        ]
    }

    #[instrument(skip(self, item))]
    pub fn add_item(&mut self, item: CostItem) {
        self.items.push(item);
    }

    #[instrument(skip(self, material))]
    pub fn add_material(&mut self, material: &Material, quantity: f64) {
        let item = CostItem::new(
            &material.name,
            quantity,
            material.unit_cost,
            CostCategory::Materials,
        );
        self.items.push(item);
        let metrics_handle = metrics();
        metrics_handle.increment_counter("estimate_material_items_total", 1);
        metrics_handle.observe_histogram("estimate_material_quantity", quantity);
    }

    #[instrument(skip(self), fields(trade = %trade, hours))]
    pub fn add_labor(&mut self, trade: &str, hours: f64) -> Result<()> {
        let rate = self
            .labor_rates
            .iter()
            .find(|r| r.trade.eq_ignore_ascii_case(trade))
            .ok_or_else(|| {
                AppError::NotFound(format!("Labor rate for trade '{}' not found", trade))
            })?;

        let item = CostItem::new(
            format!("{} Labor", trade),
            hours,
            rate.hourly_rate * rate.productivity_factor,
            CostCategory::Labor,
        );
        self.items.push(item);
        let metrics_handle = metrics();
        metrics_handle.increment_counter("estimate_labor_items_total", 1);
        metrics_handle.observe_histogram("estimate_labor_hours", hours);
        Ok(())
    }

    pub fn subtotal(&self) -> f64 {
        self.items.iter().map(|i| i.total_cost).sum()
    }

    pub fn materials_cost(&self) -> f64 {
        self.items
            .iter()
            .filter(|i| matches!(i.category, CostCategory::Materials))
            .map(|i| i.total_cost)
            .sum()
    }

    pub fn labor_cost(&self) -> f64 {
        self.items
            .iter()
            .filter(|i| matches!(i.category, CostCategory::Labor))
            .map(|i| i.total_cost)
            .sum()
    }

    pub fn contingency(&self) -> f64 {
        self.subtotal() * (self.contingency_percentage / 100.0)
    }

    pub fn overhead(&self) -> f64 {
        self.subtotal() * (self.overhead_percentage / 100.0)
    }

    pub fn total_before_tax(&self) -> f64 {
        self.subtotal() + self.contingency() + self.overhead()
    }

    pub fn tax(&self) -> f64 {
        self.total_before_tax() * self.tax_rate
    }

    pub fn total(&self) -> f64 {
        self.total_before_tax() + self.tax()
    }

    pub fn summary(&self) -> CostSummary {
        CostSummary {
            materials: self.materials_cost(),
            labor: self.labor_cost(),
            subtotal: self.subtotal(),
            contingency: self.contingency(),
            overhead: self.overhead(),
            tax: self.tax(),
            total: self.total(),
        }
    }
}

/// Cost summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostSummary {
    pub materials: f64,
    pub labor: f64,
    pub subtotal: f64,
    pub contingency: f64,
    pub overhead: f64,
    pub tax: f64,
    pub total: f64,
}

/// Cost estimator
pub struct CostEstimator {
    pub material_library: MaterialLibrary,
}

impl CostEstimator {
    pub fn new(material_library: MaterialLibrary) -> Self {
        Self { material_library }
    }

    pub fn create_estimate(&self, project_name: impl Into<String>) -> CostEstimate {
        CostEstimate::new(project_name)
    }

    #[instrument(skip(self, material_quantities))]
    pub fn estimate_from_materials(
        &self,
        project_name: impl Into<String> + std::fmt::Debug,
        material_quantities: Vec<(String, f64)>,
    ) -> Result<CostEstimate> {
        let mut estimate = self.create_estimate(project_name);

        for (material_name, quantity) in material_quantities {
            if let Some(material) = self.material_library.find_by_name(&material_name) {
                estimate.add_material(material, quantity);
            } else {
                warn!(material = %material_name, "material not found during estimation");
                return Err(AppError::NotFound(format!(
                    "Material '{}' not found",
                    material_name
                )));
            }
        }

        Ok(estimate)
    }
}

impl Default for CostEstimator {
    fn default() -> Self {
        Self::new(MaterialLibrary::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cost_item_creation() {
        let item = CostItem::new("Test Item", 10.0, 50.0, CostCategory::Materials);
        assert_eq!(item.total_cost, 500.0);
    }

    #[test]
    fn test_cost_item_recalculate() {
        let mut item = CostItem::new("Test Item", 10.0, 50.0, CostCategory::Materials);
        item.quantity = 20.0;
        item.recalculate();
        assert_eq!(item.total_cost, 1000.0);
    }

    #[test]
    fn test_estimate_creation() {
        let estimate = CostEstimate::new("Test Project");
        assert_eq!(estimate.project_name, "Test Project");
        assert!(!estimate.labor_rates.is_empty());
    }

    #[test]
    fn test_estimate_calculations() {
        let mut estimate = CostEstimate::new("Test");
        estimate.add_item(CostItem::new(
            "Material A",
            10.0,
            100.0,
            CostCategory::Materials,
        ));
        estimate.add_item(CostItem::new(
            "Material B",
            5.0,
            50.0,
            CostCategory::Materials,
        ));

        assert_eq!(estimate.materials_cost(), 1250.0);
        assert_eq!(estimate.subtotal(), 1250.0);
        assert!((estimate.contingency() - 125.0).abs() < 0.01);
    }

    #[test]
    fn test_add_labor() {
        let mut estimate = CostEstimate::new("Test");
        assert!(estimate.add_labor("Carpenter", 40.0).is_ok());
        assert!(estimate.labor_cost() > 0.0);
    }

    #[test]
    fn test_cost_summary() {
        let mut estimate = CostEstimate::new("Test");
        estimate.add_item(CostItem::new(
            "Material",
            10.0,
            100.0,
            CostCategory::Materials,
        ));

        let summary = estimate.summary();
        assert_eq!(summary.materials, 1000.0);
        assert!(summary.total > summary.subtotal);
    }
}
