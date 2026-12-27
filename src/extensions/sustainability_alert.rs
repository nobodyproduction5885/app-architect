//! Reference plugin that inspects sustainability metrics and emits proactive actions.

use tracing::info;

use crate::core::{AppError, Result};
use crate::extensions::{
    ArchitecturePlugin, PluginCapability, PluginContext, PluginMetadata, PluginReport,
};
use crate::observability::{metrics, HealthStatus};

#[derive(Debug, Default)]
pub struct SustainabilityAlertPlugin;

impl SustainabilityAlertPlugin {
    fn summarize_metrics(&self, context: &PluginContext<'_>) -> Result<PluginReport> {
        let project = context.project;
        let sustainability = project.sustainability.as_ref().ok_or_else(|| {
            AppError::NotFound("project missing sustainability metrics".to_string())
        })?;

        let mut actions = Vec::new();
        if sustainability.overall_score < 70.0 {
            actions.push(
                "Review renewable energy allocation to lift overall score above 70".to_string(),
            );
        }
        if sustainability.energy_efficiency.renewable_energy_percentage < 50.0 {
            actions.push(
                "Increase solar or wind procurement to exceed 50% renewable usage".to_string(),
            );
        }
        if sustainability
            .material_sustainability
            .recycled_content_percentage
            < 35.0
        {
            actions.push("Specify higher recycled-content finishes for public spaces".to_string());
        }

        if actions.is_empty() {
            actions.push(
                "Sustainability metrics within target thresholds. Continue monitoring quarterly."
                    .to_string(),
            );
        }

        Ok(PluginReport::new(
            self.metadata().name,
            format!(
                "Overall sustainability score {:.1}; energy {:.1}, water {:.1}, materials {:.1}",
                sustainability.overall_score,
                sustainability.energy_efficiency.score,
                sustainability.water_conservation.score,
                sustainability.material_sustainability.score
            ),
            actions,
        ))
    }
}

impl ArchitecturePlugin for SustainabilityAlertPlugin {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata::describes(
            "sustainability-alert",
            "1.0.0",
            "Raises remediation actions when sustainability metrics drift",
        )
        .with_capabilities(vec![
            PluginCapability::Sustainability,
            PluginCapability::Automation,
        ])
    }

    fn execute(&self, context: &PluginContext<'_>) -> Result<PluginReport> {
        let metrics_handle = metrics();
        metrics_handle.increment_counter("sustainability_plugin_runs_total", 1);
        let report = self.summarize_metrics(context);

        match &report {
            Ok(_) => {
                info!(project = %context.project.name, "sustainability plugin succeeded");
                metrics_handle.mark_component_health(
                    "plugin:sustainability-alert",
                    HealthStatus::Healthy,
                    Some("last execution successful".to_string()),
                );
            }
            Err(err) => {
                metrics_handle.mark_component_health(
                    "plugin:sustainability-alert",
                    HealthStatus::Degraded,
                    Some(format!("execution error: {err}")),
                );
            }
        }

        report
    }
}
