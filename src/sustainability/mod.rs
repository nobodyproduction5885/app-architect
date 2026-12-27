// Sustainability Metrics Module
// Tracks environmental impact and sustainability ratings

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Sustainability metrics for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SustainabilityMetrics {
    pub id: Uuid,
    pub project_id: Uuid,
    pub energy_efficiency: EnergyEfficiency,
    pub water_conservation: WaterConservation,
    pub material_sustainability: MaterialSustainability,
    pub carbon_footprint: CarbonFootprint,
    pub certifications: Vec<GreenCertification>,
    pub overall_score: f64,
}

/// Energy efficiency metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyEfficiency {
    pub annual_energy_consumption: f64, // kWh
    pub renewable_energy_percentage: f64,
    pub insulation_rating: f64,
    pub hvac_efficiency: f64,
    pub lighting_efficiency: f64,
    pub score: f64,
}

impl EnergyEfficiency {
    pub fn calculate_score(&mut self) {
        let renewable_score = self.renewable_energy_percentage / 100.0;
        let insulation_score = self.insulation_rating / 10.0;
        let hvac_score = self.hvac_efficiency / 100.0;
        let lighting_score = self.lighting_efficiency / 100.0;

        self.score = (renewable_score * 0.3
            + insulation_score * 0.25
            + hvac_score * 0.25
            + lighting_score * 0.2)
            * 100.0;
    }
}

/// Water conservation metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterConservation {
    pub annual_water_usage: f64, // liters
    pub rainwater_harvesting: bool,
    pub greywater_recycling: bool,
    pub low_flow_fixtures: bool,
    pub irrigation_efficiency: f64,
    pub score: f64,
}

impl WaterConservation {
    pub fn calculate_score(&mut self) {
        let mut score = 0.0;

        if self.rainwater_harvesting {
            score += 25.0;
        }
        if self.greywater_recycling {
            score += 25.0;
        }
        if self.low_flow_fixtures {
            score += 25.0;
        }
        score += self.irrigation_efficiency * 0.25;

        self.score = score;
    }
}

/// Material sustainability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialSustainability {
    pub recycled_content_percentage: f64,
    pub local_materials_percentage: f64,
    pub certified_wood_percentage: f64,
    pub low_voc_materials: bool,
    pub recyclable_materials_percentage: f64,
    pub score: f64,
}

impl MaterialSustainability {
    pub fn calculate_score(&mut self) {
        let recycled_score = self.recycled_content_percentage / 100.0 * 20.0;
        let local_score = self.local_materials_percentage / 100.0 * 20.0;
        let wood_score = self.certified_wood_percentage / 100.0 * 20.0;
        let voc_score = if self.low_voc_materials { 20.0 } else { 0.0 };
        let recyclable_score = self.recyclable_materials_percentage / 100.0 * 20.0;

        self.score = recycled_score + local_score + wood_score + voc_score + recyclable_score;
    }
}

/// Carbon footprint tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarbonFootprint {
    pub embodied_carbon: f64,           // kg CO2e
    pub operational_carbon_annual: f64, // kg CO2e per year
    pub carbon_sequestration: f64,      // kg CO2e
    pub net_carbon: f64,
    pub score: f64,
}

impl CarbonFootprint {
    pub fn calculate_net(&mut self, project_lifespan: u32) {
        let total_operational = self.operational_carbon_annual * project_lifespan as f64;
        self.net_carbon = self.embodied_carbon + total_operational - self.carbon_sequestration;
    }

    pub fn calculate_score(&mut self, baseline: f64) {
        if baseline > 0.0 {
            let reduction = (baseline - self.net_carbon) / baseline;
            self.score = (reduction * 100.0).clamp(0.0, 100.0);
        } else {
            self.score = 50.0;
        }
    }
}

/// Green building certifications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreenCertification {
    pub name: String,
    pub level: String,
    pub issuing_body: String,
    pub points: u32,
}

impl SustainabilityMetrics {
    pub fn new(project_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            project_id,
            energy_efficiency: EnergyEfficiency {
                annual_energy_consumption: 0.0,
                renewable_energy_percentage: 0.0,
                insulation_rating: 0.0,
                hvac_efficiency: 0.0,
                lighting_efficiency: 0.0,
                score: 0.0,
            },
            water_conservation: WaterConservation {
                annual_water_usage: 0.0,
                rainwater_harvesting: false,
                greywater_recycling: false,
                low_flow_fixtures: false,
                irrigation_efficiency: 0.0,
                score: 0.0,
            },
            material_sustainability: MaterialSustainability {
                recycled_content_percentage: 0.0,
                local_materials_percentage: 0.0,
                certified_wood_percentage: 0.0,
                low_voc_materials: false,
                recyclable_materials_percentage: 0.0,
                score: 0.0,
            },
            carbon_footprint: CarbonFootprint {
                embodied_carbon: 0.0,
                operational_carbon_annual: 0.0,
                carbon_sequestration: 0.0,
                net_carbon: 0.0,
                score: 0.0,
            },
            certifications: Vec::new(),
            overall_score: 0.0,
        }
    }

    pub fn calculate_all_scores(&mut self, project_lifespan: u32, baseline_carbon: f64) {
        self.energy_efficiency.calculate_score();
        self.water_conservation.calculate_score();
        self.material_sustainability.calculate_score();
        self.carbon_footprint.calculate_net(project_lifespan);
        self.carbon_footprint.calculate_score(baseline_carbon);

        self.overall_score = self.energy_efficiency.score * 0.3
            + self.water_conservation.score * 0.25
            + self.material_sustainability.score * 0.25
            + self.carbon_footprint.score * 0.2;
    }

    pub fn add_certification(&mut self, cert: GreenCertification) {
        self.certifications.push(cert);
    }

    pub fn get_rating(&self) -> SustainabilityRating {
        match self.overall_score {
            s if s >= 90.0 => SustainabilityRating::Platinum,
            s if s >= 80.0 => SustainabilityRating::Gold,
            s if s >= 70.0 => SustainabilityRating::Silver,
            s if s >= 60.0 => SustainabilityRating::Bronze,
            _ => SustainabilityRating::Certified,
        }
    }
}

/// Sustainability rating levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SustainabilityRating {
    Platinum,
    Gold,
    Silver,
    Bronze,
    Certified,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_energy_efficiency_score() {
        let mut energy = EnergyEfficiency {
            annual_energy_consumption: 10000.0,
            renewable_energy_percentage: 50.0,
            insulation_rating: 8.0,
            hvac_efficiency: 85.0,
            lighting_efficiency: 90.0,
            score: 0.0,
        };

        energy.calculate_score();
        assert!(energy.score > 0.0 && energy.score <= 100.0);
    }

    #[test]
    fn test_water_conservation_score() {
        let mut water = WaterConservation {
            annual_water_usage: 50000.0,
            rainwater_harvesting: true,
            greywater_recycling: true,
            low_flow_fixtures: true,
            irrigation_efficiency: 80.0,
            score: 0.0,
        };

        water.calculate_score();
        assert!(water.score > 75.0);
    }

    #[test]
    fn test_material_sustainability_score() {
        let mut material = MaterialSustainability {
            recycled_content_percentage: 30.0,
            local_materials_percentage: 50.0,
            certified_wood_percentage: 80.0,
            low_voc_materials: true,
            recyclable_materials_percentage: 60.0,
            score: 0.0,
        };

        material.calculate_score();
        assert!(material.score > 0.0 && material.score <= 100.0);
    }

    #[test]
    fn test_carbon_footprint() {
        let mut carbon = CarbonFootprint {
            embodied_carbon: 50000.0,
            operational_carbon_annual: 5000.0,
            carbon_sequestration: 10000.0,
            net_carbon: 0.0,
            score: 0.0,
        };

        carbon.calculate_net(30);
        assert!(carbon.net_carbon > 0.0);

        carbon.calculate_score(200000.0);
        assert!(carbon.score >= 0.0 && carbon.score <= 100.0);
    }

    #[test]
    fn test_sustainability_metrics() {
        let project_id = Uuid::new_v4();
        let mut metrics = SustainabilityMetrics::new(project_id);

        metrics.energy_efficiency.renewable_energy_percentage = 50.0;
        metrics.water_conservation.rainwater_harvesting = true;

        metrics.calculate_all_scores(30, 200000.0);
        assert!(metrics.overall_score >= 0.0 && metrics.overall_score <= 100.0);
    }

    #[test]
    fn test_get_rating() {
        let project_id = Uuid::new_v4();
        let mut metrics = SustainabilityMetrics::new(project_id);

        metrics.overall_score = 92.0;
        assert_eq!(metrics.get_rating(), SustainabilityRating::Platinum);

        metrics.overall_score = 75.0;
        assert_eq!(metrics.get_rating(), SustainabilityRating::Silver);
    }
}
