use serde::{Deserialize, Serialize};
use system_monitor::{AppUsage, SystemSample, SystemUsage};

use crate::recording::metric_series::MetricSeries;

/// The format of a saved recording.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RecordingData {
    pub started_at_milliseconds: u64,
    pub duration_seconds: u64,
    pub total_memory_bytes: u64,
    pub system: SystemSeries,
    pub apps: Vec<AppSeries>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct SystemSeries {
    pub processor_percent: MetricSeries,
    pub graphics_percent: MetricSeries,
    pub memory_bytes: MetricSeries,
    pub disk_bytes_per_second: MetricSeries,
    pub network_bits_per_second: MetricSeries,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AppSeries {
    pub app_id: String,
    pub name: String,
    pub executable_path: Option<String>,
    /// Apps can join a recording that is already running.
    pub joined_after_seconds: u64,
    pub processor_percent: MetricSeries,
    pub memory_bytes: MetricSeries,
    // Older recordings don't have the series below.
    #[serde(default)]
    pub graphics_percent: MetricSeries,
    #[serde(default)]
    pub io_bytes_per_second: MetricSeries,
    /// Stays empty when Windows denies per-app network data.
    #[serde(default)]
    pub network_bits_per_second: MetricSeries,
}

impl RecordingData {
    pub fn add_sample(&mut self, sample: &SystemSample) {
        self.duration_seconds = sample
            .taken_at_milliseconds
            .saturating_sub(self.started_at_milliseconds)
            / 1000;
        self.total_memory_bytes = sample.system.memory.total_bytes;
        self.system.add(&sample.system);
        for series in &mut self.apps {
            let usage = sample.apps.iter().find(|app| app.id == series.app_id);
            series.add(usage, sample.has_app_network_usage);
        }
    }
}

impl SystemSeries {
    fn add(&mut self, usage: &SystemUsage) {
        self.processor_percent.add(usage.processor_percent);
        self.graphics_percent.add(usage.graphics_percent);
        self.memory_bytes.add(usage.memory.used_bytes as f64);
        self.disk_bytes_per_second.add(usage.disk_bytes_per_second);
        self.network_bits_per_second
            .add(usage.network_bits_per_second);
    }
}

impl AppSeries {
    /// A closed app counts as using nothing.
    fn add(&mut self, usage: Option<&AppUsage>, has_network_usage: bool) {
        self.processor_percent
            .add(usage.map_or(0.0, |app| app.processor_percent));
        self.memory_bytes
            .add(usage.map_or(0.0, |app| app.memory_bytes as f64));
        self.graphics_percent
            .add(usage.map_or(0.0, |app| app.graphics_percent));
        self.io_bytes_per_second
            .add(usage.map_or(0.0, |app| app.disk_bytes_per_second));
        if has_network_usage {
            self.network_bits_per_second
                .add(usage.map_or(0.0, |app| app.network_bits_per_second));
        }
    }
}
