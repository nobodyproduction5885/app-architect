//! Extension framework for App Architect.
//! Plugins can analyze projects, enrich telemetry, and provide automation hooks.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use tracing::{info, instrument};

use crate::core::Result;
use crate::observability::{metrics, HealthStatus};
use crate::project::{PluginRunRecord, Project};

pub mod sustainability_alert;

/// Capability tags allow routing of plugins to relevant workflows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PluginCapability {
    LayoutIntelligence,
    CostAnalysis,
    Sustainability,
    Automation,
    Custom,
}

/// Metadata describing a plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
    pub capabilities: Vec<PluginCapability>,
}

impl PluginMetadata {
    pub fn describes(
        name: impl Into<String>,
        version: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            description: description.into(),
            capabilities: Vec::new(),
        }
    }

    pub fn with_capabilities(mut self, capabilities: Vec<PluginCapability>) -> Self {
        self.capabilities = capabilities;
        self
    }
}

/// Context provided to plugin executions.
pub struct PluginContext<'a> {
    pub project: &'a Project,
    pub triggered_at: DateTime<Utc>,
}

impl<'a> PluginContext<'a> {
    pub fn new(project: &'a Project) -> Self {
        Self {
            project,
            triggered_at: Utc::now(),
        }
    }
}

/// Outcome from plugin execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginReport {
    pub plugin_name: String,
    pub summary: String,
    pub recommended_actions: Vec<String>,
    pub generated_at: DateTime<Utc>,
}

impl PluginReport {
    pub fn new(
        plugin_name: impl Into<String>,
        summary: impl Into<String>,
        recommended_actions: Vec<String>,
    ) -> Self {
        Self {
            plugin_name: plugin_name.into(),
            summary: summary.into(),
            recommended_actions,
            generated_at: Utc::now(),
        }
    }
}

impl From<PluginReport> for PluginRunRecord {
    fn from(value: PluginReport) -> Self {
        PluginRunRecord::new(
            value.plugin_name,
            value.summary,
            value.recommended_actions,
            value.generated_at,
        )
    }
}

/// Trait implemented by all App Architect plugins.
pub trait ArchitecturePlugin: Send + Sync + Debug {
    fn metadata(&self) -> PluginMetadata;
    fn execute(&self, context: &PluginContext<'_>) -> Result<PluginReport>;
}

/// Registry that coordinates plugin execution and telemetry.
#[derive(Default)]
pub struct PluginRegistry {
    plugins: Vec<Box<dyn ArchitecturePlugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    pub fn register<P>(&mut self, plugin: P)
    where
        P: ArchitecturePlugin + 'static,
    {
        info!(plugin = ?plugin.metadata().name, "registering plugin");
        self.plugins.push(Box::new(plugin));
    }

    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }

    #[instrument(skip(self, project))]
    pub fn evaluate_all(&self, project: &Project) -> Vec<Result<PluginReport>> {
        let context = PluginContext::new(project);
        let metrics_handle = metrics();
        metrics_handle.increment_counter("plugin_evaluations_total", self.plugins.len() as u64);

        self.plugins
            .iter()
            .map(|plugin| {
                let meta = plugin.metadata();
                let metric_suffix = meta.name.replace(['-', ' '], "_");
                let start = std::time::Instant::now();
                let report = plugin.execute(&context);
                let duration = start.elapsed().as_millis() as f64;
                metrics_handle
                    .observe_histogram(&format!("plugin_duration_ms_{}", metric_suffix), duration);

                match &report {
                    Ok(_) => metrics_handle
                        .increment_counter(&format!("plugin_success_total_{}", metric_suffix), 1),
                    Err(err) => {
                        metrics_handle.increment_counter(
                            &format!("plugin_failures_total_{}", metric_suffix),
                            1,
                        );
                        metrics_handle.mark_component_health(
                            &format!("plugin:{}", meta.name),
                            HealthStatus::Degraded,
                            Some(format!("latest execution failed: {err}")),
                        );
                    }
                }
                report
            })
            .collect()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Box<dyn ArchitecturePlugin>> {
        self.plugins.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extensions::sustainability_alert::SustainabilityAlertPlugin;
    use crate::project::Project;

    #[test]
    fn registry_executes_plugin() {
        let mut registry = PluginRegistry::new();
        registry.register(SustainabilityAlertPlugin::default());
        let mut project = Project::new("Test", "Client");
        if let Some(metrics) = project.sustainability.as_mut() {
            metrics.energy_efficiency.renewable_energy_percentage = 30.0;
            metrics.energy_efficiency.score = 55.0;
            metrics.water_conservation.score = 60.0;
            metrics.material_sustainability.recycled_content_percentage = 10.0;
            metrics.material_sustainability.score = 45.0;
            metrics.calculate_all_scores(20, 1000.0);
        }

        let results = registry.evaluate_all(&project);
        assert_eq!(results.len(), 1);
        let report = results[0].as_ref().expect("plugin should succeed");
        assert!(report.summary.contains("Overall sustainability"));
        assert!(!report.recommended_actions.is_empty());
    }
}
