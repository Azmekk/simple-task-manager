use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use system_monitor::SystemSample;

use crate::recording::recording_data::{AppSeries, RecordingData, SystemSeries};
use crate::recording::recording_report::RecordingReport;
use crate::recording::recording_store::RecordingStore;

const SAMPLES_BETWEEN_SAVES: usize = 30;

/// The recording shown in the sidebar.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveRecording {
    pub duration_seconds: u64,
    pub app_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoredApp {
    pub id: String,
    pub name: String,
    pub executable_path: Option<String>,
}

pub struct Recorder {
    store: RecordingStore,
    active: Option<RecordingData>,
    samples_since_save: usize,
}

impl Recorder {
    pub fn new(store: RecordingStore) -> Self {
        Self {
            store,
            active: None,
            samples_since_save: 0,
        }
    }

    pub fn store(&self) -> &RecordingStore {
        &self.store
    }

    pub fn is_recording(&self) -> bool {
        self.active.is_some()
    }

    pub fn active_recording(&self) -> Option<ActiveRecording> {
        self.active.as_ref().map(|recording| ActiveRecording {
            duration_seconds: recording.duration_seconds,
            app_ids: recording
                .apps
                .iter()
                .map(|app| app.app_id.clone())
                .collect(),
        })
    }

    pub fn active_report(&self) -> Option<RecordingReport> {
        self.active.as_ref().map(RecordingReport::from)
    }

    /// Does nothing when a recording is already running.
    pub fn start(&mut self) {
        self.samples_since_save = 0;
        self.active.get_or_insert_with(|| RecordingData {
            started_at_milliseconds: now_in_milliseconds(),
            duration_seconds: 0,
            total_memory_bytes: 0,
            system: SystemSeries::default(),
            apps: Vec::new(),
        });
    }

    /// Follows an app in the running recording, or starts a new one for it.
    pub fn monitor_app(&mut self, app: MonitoredApp) {
        self.start();
        let Some(recording) = self.active.as_mut() else {
            return;
        };
        if recording.apps.iter().any(|known| known.app_id == app.id) {
            return;
        }
        recording.apps.push(AppSeries {
            app_id: app.id,
            name: app.name,
            executable_path: app.executable_path,
            joined_after_seconds: recording.duration_seconds,
            processor_percent: Default::default(),
            memory_bytes: Default::default(),
            graphics_percent: Default::default(),
            io_bytes_per_second: Default::default(),
            network_bits_per_second: Default::default(),
        });
    }

    pub fn add_sample(&mut self, sample: &SystemSample) {
        let Some(recording) = self.active.as_mut() else {
            return;
        };
        recording.add_sample(sample);
        self.samples_since_save += 1;
        if self.samples_since_save >= SAMPLES_BETWEEN_SAVES {
            self.save_progress();
        }
    }

    /// Saves and returns the id of the finished recording.
    pub fn stop(&mut self) -> io::Result<Option<u64>> {
        let Some(recording) = self.active.take() else {
            return Ok(None);
        };
        if let Err(error) = self.store.save(&recording) {
            self.active = Some(recording);
            return Err(error);
        }
        Ok(Some(recording.started_at_milliseconds))
    }

    /// Keeps most of the recording if the PC crashes halfway.
    fn save_progress(&mut self) {
        self.samples_since_save = 0;
        if let Some(recording) = &self.active
            && let Err(error) = self.store.save(recording)
        {
            eprintln!("Could not save recording progress: {error}");
        }
    }
}

fn now_in_milliseconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use system_monitor::{AppUsage, MemoryUsage, SystemUsage};

    use super::*;

    struct TemporaryFolder(PathBuf);

    impl TemporaryFolder {
        fn new(name: &str) -> Self {
            Self(std::env::temp_dir().join(format!("stm-test-{name}-{}", std::process::id())))
        }
    }

    impl Drop for TemporaryFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sample(processor_percent: f64, running_apps: &[&str]) -> SystemSample {
        SystemSample {
            taken_at_milliseconds: now_in_milliseconds(),
            system: SystemUsage {
                processor_percent,
                graphics_percent: 5.0,
                memory: MemoryUsage::default(),
                disk_bytes_per_second: 0.0,
                network_bits_per_second: 0.0,
                uptime_seconds: 1,
            },
            apps: running_apps
                .iter()
                .map(|id| AppUsage {
                    id: (*id).to_owned(),
                    name: (*id).to_owned(),
                    executable_path: None,
                    has_window: true,
                    processor_percent: 40.0,
                    graphics_percent: 60.0,
                    memory_bytes: 100,
                    disk_bytes_per_second: 500.0,
                    network_bits_per_second: 800.0,
                    processes: Vec::new(),
                })
                .collect(),
            has_app_network_usage: false,
        }
    }

    fn game() -> MonitoredApp {
        MonitoredApp {
            id: "game".into(),
            name: "Game".into(),
            executable_path: None,
        }
    }

    #[test]
    fn saves_peaks_of_the_system_and_the_monitored_app() {
        let folder = TemporaryFolder::new("peaks");
        let mut recorder = Recorder::new(RecordingStore::new(folder.0.clone()));

        recorder.monitor_app(game());
        recorder.add_sample(&sample(20.0, &["game"]));
        recorder.add_sample(&sample(90.0, &[]));
        let id = recorder.stop().unwrap().unwrap();

        let report = recorder.store().load_report(id).unwrap();
        assert!((report.processor_percent.peak - 90.0).abs() < f64::EPSILON);
        assert!((report.apps[0].processor_percent.peak - 40.0).abs() < f64::EPSILON);
        assert_eq!(report.apps[0].processor_percent.points, vec![40.0, 0.0]);
        assert!(!recorder.is_recording());
    }

    #[test]
    fn saves_graphics_io_and_network_of_the_monitored_app() {
        let folder = TemporaryFolder::new("app-metrics");
        let mut recorder = Recorder::new(RecordingStore::new(folder.0.clone()));

        recorder.monitor_app(game());
        recorder.add_sample(&SystemSample {
            has_app_network_usage: true,
            ..sample(20.0, &["game"])
        });
        let id = recorder.stop().unwrap().unwrap();

        let report = recorder.store().load_report(id).unwrap();
        let app = &report.apps[0];
        assert_eq!(app.graphics_percent.as_ref().unwrap().points, vec![60.0]);
        assert_eq!(
            app.io_bytes_per_second.as_ref().unwrap().points,
            vec![500.0]
        );
        assert_eq!(
            app.network_bits_per_second.as_ref().unwrap().points,
            vec![800.0]
        );
    }

    #[test]
    fn leaves_out_network_usage_that_windows_denied() {
        let folder = TemporaryFolder::new("no-network");
        let mut recorder = Recorder::new(RecordingStore::new(folder.0.clone()));

        recorder.monitor_app(game());
        recorder.add_sample(&sample(20.0, &["game"]));

        let report = recorder.active_report().unwrap();
        assert!(report.apps[0].network_bits_per_second.is_none());
    }

    #[test]
    fn opens_recordings_without_the_newer_app_metrics() {
        let app: AppSeries = serde_json::from_str(
            r#"{
                "app_id": "game",
                "name": "Game",
                "executable_path": null,
                "joined_after_seconds": 0,
                "processor_percent": [40.0],
                "memory_bytes": [100.0]
            }"#,
        )
        .unwrap();

        assert!(app.graphics_percent.report_if_recorded().is_none());
        assert!(app.io_bytes_per_second.report_if_recorded().is_none());
    }

    #[test]
    fn monitoring_twice_keeps_one_recording_and_one_app() {
        let folder = TemporaryFolder::new("twice");
        let mut recorder = Recorder::new(RecordingStore::new(folder.0.clone()));

        recorder.start();
        recorder.monitor_app(game());
        recorder.monitor_app(game());

        assert_eq!(recorder.active_recording().unwrap().app_ids, vec!["game"]);
    }

    #[test]
    fn lists_and_deletes_recordings() {
        let folder = TemporaryFolder::new("list");
        let mut recorder = Recorder::new(RecordingStore::new(folder.0.clone()));
        recorder.start();
        recorder.add_sample(&sample(10.0, &[]));
        let id = recorder.stop().unwrap().unwrap();

        assert_eq!(recorder.store().list().len(), 1);
        recorder.store().delete(id).unwrap();
        assert!(recorder.store().list().is_empty());
    }
}
