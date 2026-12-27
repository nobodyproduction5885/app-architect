//! Lightweight observability primitives for the App Architect demo.
//! Provides tracing initialization, a Prometheus-compatible metrics endpoint,
//! and utilities for component health tracking so future services can plug in
//! without rewriting instrumentation from scratch.

use once_cell::sync::OnceCell;
use serde::Serialize;
use std::collections::HashMap;
use std::net::ToSocketAddrs;
use std::sync::{Arc, Mutex};
use std::thread;
use tiny_http::{Header, Response, Server, StatusCode};
use tracing::{debug, error, info};

use crate::core::{AppError, Result};

static TELEMETRY_RUNTIME: OnceCell<TelemetryRuntime> = OnceCell::new();
static NOOP_HANDLE: OnceCell<MetricsHandle> = OnceCell::new();

/// Configuration options for telemetry initialization.
#[derive(Clone, Debug)]
pub struct TelemetryConfig {
    /// Host interface to bind.
    pub host: String,
    /// TCP port for the HTTP endpoint.
    pub port: u16,
    /// Logical service name used in tracing and health output.
    pub service_name: String,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 9000,
            service_name: "app-architect".to_string(),
        }
    }
}

/// Initializes tracing subscribers and starts the telemetry HTTP endpoint.
/// The returned metrics handle can be used to emit counters and gauges.
pub fn init(config: TelemetryConfig) -> Result<&'static MetricsHandle> {
    init_tracing(&config.service_name)?;

    TELEMETRY_RUNTIME
        .get_or_try_init(|| TelemetryRuntime::launch(config.clone()))
        .map(|runtime| runtime.metrics())
}

/// Returns the globally initialized metrics handle.
///
/// # Panics
///
/// Panics if telemetry has not been initialized via [`init`].
pub fn metrics() -> &'static MetricsHandle {
    TELEMETRY_RUNTIME
        .get()
        .map(|runtime| runtime.metrics())
        .unwrap_or_else(|| NOOP_HANDLE.get_or_init(|| MetricsHandle::new("noop".to_string())))
}

/// Initialize tracing with a default env filter.
fn init_tracing(service_name: &str) -> Result<()> {
    let filter = std::env::var("APP_ARCHITECT_LOG").unwrap_or_else(|_| "info".to_string());

    if let Err(err) = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .try_init()
    {
        let err_msg = err.to_string();
        if !err_msg.contains("global default subscriber") {
            return Err(AppError::OperationFailed(format!(
                "failed to initialize tracing for {service_name}: {err}"
            )));
        }
    }

    info!(service = %service_name, "tracing initialized");
    Ok(())
}

struct TelemetryRuntime {
    metrics: MetricsHandle,
}

impl TelemetryRuntime {
    fn launch(config: TelemetryConfig) -> Result<Self> {
        let metrics = MetricsHandle::new(config.service_name.clone());
        metrics.mark_component_health(
            "telemetry",
            HealthStatus::Healthy,
            Some("telemetry runtime online".to_string()),
        );

        let metrics_clone = metrics.clone();
        let addr = format!("{}:{}", config.host, config.port);

        let socket_addr = addr
            .to_socket_addrs()
            .map_err(|err| AppError::OperationFailed(err.to_string()))?
            .next()
            .ok_or_else(|| AppError::OperationFailed("invalid telemetry address".to_string()))?;

        let server = Server::http(socket_addr)
            .map_err(|err| AppError::OperationFailed(format!("{addr} - {err}")))?;

        thread::spawn(move || {
            info!(?socket_addr, "telemetry HTTP endpoint listening");
            for request in server.incoming_requests() {
                let url = request.url().to_string();
                match url.as_str() {
                    "/healthz" => {
                        let report = metrics_clone.health_report();
                        let json = serde_json::to_string(&report).unwrap_or_else(|err| {
                            error!(%err, "failed to serialize health report");
                            "{\"status\":\"unknown\"}".to_string()
                        });
                        let mut response = Response::from_string(json);
                        response.add_header(
                            Header::from_bytes("Content-Type", "application/json").unwrap(),
                        );
                        let _ = request.respond(response);
                    }
                    "/metrics" => {
                        let payload = metrics_clone.prometheus_export();
                        let mut response = Response::from_string(payload);
                        response.add_header(
                            Header::from_bytes("Content-Type", "text/plain; version=0.0.4")
                                .unwrap(),
                        );
                        let _ = request.respond(response);
                    }
                    _ => {
                        let mut response = Response::empty(StatusCode(404));
                        response
                            .add_header(Header::from_bytes("Content-Type", "text/plain").unwrap());
                        let _ = request.respond(response);
                    }
                }
            }
            debug!("telemetry server loop exited");
        });

        Ok(Self { metrics })
    }

    fn metrics(&self) -> &MetricsHandle {
        &self.metrics
    }
}

#[derive(Clone)]
pub struct MetricsHandle {
    inner: Arc<Mutex<MetricsState>>,
}

impl MetricsHandle {
    fn new(service_name: String) -> Self {
        Self {
            inner: Arc::new(Mutex::new(MetricsState::new(service_name))),
        }
    }

    /// Increment a monotonic counter by the provided value.
    pub fn increment_counter(&self, name: &str, value: u64) {
        let mut state = self.inner.lock().expect("metrics mutex poisoned");
        let entry = state.counters.entry(name.to_string()).or_insert(0);
        *entry += value;
    }

    /// Record a gauge value (last-value wins semantics).
    pub fn record_gauge(&self, name: &str, value: f64) {
        let mut state = self.inner.lock().expect("metrics mutex poisoned");
        state.gauges.insert(name.to_string(), value);
    }

    /// Observe a histogram sample (stores summary statistics only).
    pub fn observe_histogram(&self, name: &str, value: f64) {
        let mut state = self.inner.lock().expect("metrics mutex poisoned");
        let histogram = state
            .histograms
            .entry(name.to_string())
            .or_insert_with(Histogram::default);
        histogram.observe(value);
    }

    /// Update component health with an explanatory message.
    pub fn mark_component_health(
        &self,
        component: &str,
        status: HealthStatus,
        message: Option<String>,
    ) {
        let mut state = self.inner.lock().expect("metrics mutex poisoned");
        state.health.insert(
            component.to_string(),
            HealthEntry {
                component: component.to_string(),
                status,
                message,
            },
        );
    }

    fn prometheus_export(&self) -> String {
        let state = self.inner.lock().expect("metrics mutex poisoned");
        state.render_prometheus()
    }

    fn health_report(&self) -> HealthReport {
        let state = self.inner.lock().expect("metrics mutex poisoned");
        state.build_health_report()
    }
}

#[derive(Default)]
struct Histogram {
    sum: f64,
    count: u64,
    min: f64,
    max: f64,
}

impl Histogram {
    fn observe(&mut self, value: f64) {
        if self.count == 0 {
            self.min = value;
            self.max = value;
        } else {
            self.min = self.min.min(value);
            self.max = self.max.max(value);
        }
        self.count += 1;
        self.sum += value;
    }
}

struct MetricsState {
    service_name: String,
    counters: HashMap<String, u64>,
    gauges: HashMap<String, f64>,
    histograms: HashMap<String, Histogram>,
    health: HashMap<String, HealthEntry>,
}

impl MetricsState {
    fn new(service_name: String) -> Self {
        let mut state = Self {
            service_name,
            counters: HashMap::new(),
            gauges: HashMap::new(),
            histograms: HashMap::new(),
            health: HashMap::new(),
        };
        state.health.insert(
            "service".to_string(),
            HealthEntry {
                component: "service".to_string(),
                status: HealthStatus::Healthy,
                message: Some("service bootstrapped".to_string()),
            },
        );
        state
    }

    fn render_prometheus(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!(
            "# HELP app_info Service metadata\n# TYPE app_info gauge\napp_info{{service=\"{}\"}} 1\n",
            self.service_name
        ));

        for (name, value) in &self.counters {
            output.push_str(&format!(
                "# TYPE {} counter\n{} {}\n",
                name.replace('-', "_"),
                name.replace('-', "_"),
                value
            ));
        }

        for (name, value) in &self.gauges {
            output.push_str(&format!(
                "# TYPE {} gauge\n{} {}\n",
                name.replace('-', "_"),
                name.replace('-', "_"),
                value
            ));
        }

        for (name, histogram) in &self.histograms {
            let metric_name = name.replace('-', "_");
            let avg = if histogram.count == 0 {
                0.0
            } else {
                histogram.sum / histogram.count as f64
            };
            output.push_str(&format!(
                "# TYPE {} summary\n{}_count {}\n{}_sum {}\n{}_avg {}\n{}_min {}\n{}_max {}\n",
                metric_name,
                metric_name,
                histogram.count,
                metric_name,
                histogram.sum,
                metric_name,
                avg,
                metric_name,
                histogram.min,
                metric_name,
                histogram.max
            ));
        }

        output
    }

    fn build_health_report(&self) -> HealthReport {
        let mut overall = HealthStatus::Healthy;
        for entry in self.health.values() {
            if entry.status == HealthStatus::Unhealthy {
                overall = HealthStatus::Unhealthy;
                break;
            }
            if entry.status == HealthStatus::Degraded {
                overall = HealthStatus::Degraded;
            }
        }

        HealthReport {
            service: self.service_name.clone(),
            status: overall,
            components: self.health.values().cloned().collect(),
        }
    }
}

/// Report describing health for each tracked component.
#[derive(Debug, Clone, Serialize)]
pub struct HealthReport {
    pub service: String,
    pub status: HealthStatus,
    pub components: Vec<HealthEntry>,
}

/// Health entry for a component or subsystem.
#[derive(Debug, Clone, Serialize)]
pub struct HealthEntry {
    pub component: String,
    pub status: HealthStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Health status enumeration for subsystem reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}
