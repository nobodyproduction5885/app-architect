// Main library file for app-architect
// Cross-platform architecture design application

pub mod ai;
pub mod blueprints;
pub mod brief;
pub mod core;
pub mod contract;
pub mod drafting;
pub mod estimation;
pub mod extensions;
pub mod materials;
pub mod modeling;
pub mod observability;
pub mod project;
pub mod structural;
pub mod sustainability;
pub mod ui;
pub mod utils;

// Re-export commonly used types
pub use core::{AppError, Result};
pub use contract::{generate_contract, ArchitectureContract, DesignIntent};
pub use estimation::CostEstimator;
pub use materials::MaterialLibrary;
pub use project::Project;
pub use structural::StructuralAnalyzer;
pub use sustainability::SustainabilityMetrics;

/// Application version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Application name
pub const APP_NAME: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_constants() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
        assert_eq!(APP_NAME, "app-architect");
    }
}
