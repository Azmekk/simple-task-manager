use serde::Serialize;

use crate::recording::metric_series::MetricReport;
use crate::recording::recording_data::{AppSeries, RecordingData};

/// One line in the list of recordings.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingSummary {
    pub id: u64,
    pub duration_seconds: u64,
    pub app_names: Vec<String>,
    pub peak_processor_percent: f64,
    pub peak_graphics_percent: f64,
    pub peak_memory_bytes: f64,
    pub total_memory_bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingReport {
    pub id: u64,
    pub duration_seconds: u64,
    pub total_memory_bytes: u64,
    pub processor_percent: MetricReport,
    pub graphics_percent: MetricReport,
    pub memory_bytes: MetricReport,
    pub disk_bytes_per_second: MetricReport,
    pub network_bits_per_second: MetricReport,
    pub apps: Vec<AppReport>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppReport {
    pub app_id: String,
    pub name: String,
    pub executable_path: Option<String>,
    pub joined_after_seconds: u64,
    pub processor_percent: MetricReport,
    pub memory_bytes: MetricReport,
    pub graphics_percent: Option<MetricReport>,
    pub io_bytes_per_second: Option<MetricReport>,
    pub network_bits_per_second: Option<MetricReport>,
}

impl From<&RecordingData> for RecordingSummary {
    fn from(recording: &RecordingData) -> Self {
        Self {
            id: recording.started_at_milliseconds,
            duration_seconds: recording.duration_seconds,
            app_names: recording.apps.iter().map(|app| app.name.clone()).collect(),
            peak_processor_percent: recording.system.processor_percent.peak(),
            peak_graphics_percent: recording.system.graphics_percent.peak(),
            peak_memory_bytes: recording.system.memory_bytes.peak(),
            total_memory_bytes: recording.total_memory_bytes,
        }
    }
}

impl From<&RecordingData> for RecordingReport {
    fn from(recording: &RecordingData) -> Self {
        let system = &recording.system;
        Self {
            id: recording.started_at_milliseconds,
            duration_seconds: recording.duration_seconds,
            total_memory_bytes: recording.total_memory_bytes,
            processor_percent: system.processor_percent.report(),
            graphics_percent: system.graphics_percent.report(),
            memory_bytes: system.memory_bytes.report(),
            disk_bytes_per_second: system.disk_bytes_per_second.report(),
            network_bits_per_second: system.network_bits_per_second.report(),
            apps: recording.apps.iter().map(AppReport::from).collect(),
        }
    }
}

impl From<&AppSeries> for AppReport {
    fn from(app: &AppSeries) -> Self {
        Self {
            app_id: app.app_id.clone(),
            name: app.name.clone(),
            executable_path: app.executable_path.clone(),
            joined_after_seconds: app.joined_after_seconds,
            processor_percent: app.processor_percent.report(),
            memory_bytes: app.memory_bytes.report(),
            graphics_percent: app.graphics_percent.report_if_recorded(),
            io_bytes_per_second: app.io_bytes_per_second.report_if_recorded(),
            network_bits_per_second: app.network_bits_per_second.report_if_recorded(),
        }
    }
}
