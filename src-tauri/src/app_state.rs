use std::path::PathBuf;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use system_monitor::SystemSample;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};

use crate::recording::{ActiveRecording, Recorder, RecordingStore};
use crate::settings::Settings;

/// What the open window receives after every sample.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveUpdate {
    pub sample: SystemSample,
    pub active_recording: Option<ActiveRecording>,
}

#[derive(Default)]
struct SamplingDemand {
    is_window_open: bool,
    is_recording: bool,
}

impl SamplingDemand {
    fn is_needed(&self) -> bool {
        self.is_window_open || self.is_recording
    }
}

pub struct AppState {
    settings_path: PathBuf,
    settings: Mutex<Settings>,
    sampling_demand: Mutex<SamplingDemand>,
    sampling_demand_changed: Condvar,
    latest_sample: Mutex<Option<SystemSample>>,
    subscriber: Mutex<Option<Channel<LiveUpdate>>>,
    recorder: Mutex<Recorder>,
}

impl AppState {
    pub fn load(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let settings_path = app.path().app_config_dir()?.join("settings.json");
        let recordings_folder = app.path().app_local_data_dir()?.join("recordings");
        Ok(Self {
            settings: Mutex::new(Settings::load(&settings_path)),
            settings_path,
            sampling_demand: Mutex::default(),
            sampling_demand_changed: Condvar::new(),
            latest_sample: Mutex::default(),
            subscriber: Mutex::default(),
            recorder: Mutex::new(Recorder::new(RecordingStore::new(recordings_folder))),
        })
    }

    pub fn settings(&self) -> Settings {
        *lock(&self.settings)
    }

    pub fn save_settings(&self, settings: Settings) -> std::io::Result<()> {
        settings.save(&self.settings_path)?;
        *lock(&self.settings) = settings;
        Ok(())
    }

    pub fn set_window_open(&self, is_window_open: bool) {
        if !is_window_open {
            *lock(&self.subscriber) = None;
            *lock(&self.latest_sample) = None;
        }
        lock(&self.sampling_demand).is_window_open = is_window_open;
        self.sampling_demand_changed.notify_all();
    }

    /// The page subscribes as soon as it has loaded.
    pub fn is_page_ready(&self) -> bool {
        lock(&self.subscriber).is_some()
    }

    pub fn is_recording(&self) -> bool {
        lock(&self.sampling_demand).is_recording
    }

    /// Sampling follows along when the action starts or stops a recording.
    pub fn with_recorder<Output>(&self, action: impl FnOnce(&mut Recorder) -> Output) -> Output {
        let mut recorder = lock(&self.recorder);
        let output = action(&mut recorder);
        lock(&self.sampling_demand).is_recording = recorder.is_recording();
        self.sampling_demand_changed.notify_all();
        output
    }

    /// Keeps a running recording before closing STM.
    pub fn quit(&self, app: &AppHandle) {
        if let Err(error) = self.with_recorder(Recorder::stop) {
            eprintln!("The recording could not be saved: {error}");
        }
        app.exit(0);
    }

    pub fn is_sampling_needed(&self) -> bool {
        lock(&self.sampling_demand).is_needed()
    }

    pub fn wait_until_sampling_is_needed(&self) {
        let demand = lock(&self.sampling_demand);
        drop(
            self.sampling_demand_changed
                .wait_while(demand, |demand| !demand.is_needed()),
        );
    }

    /// Waits for the next sample, or returns early when sampling is no longer needed.
    pub fn wait_for_next_sample(&self, interval: Duration) {
        let demand = lock(&self.sampling_demand);
        drop(
            self.sampling_demand_changed
                .wait_timeout_while(demand, interval, |demand| demand.is_needed()),
        );
    }

    pub fn publish(&self, sample: SystemSample) {
        let active_recording = self.with_recorder(|recorder| {
            recorder.add_sample(&sample);
            recorder.active_recording()
        });
        *lock(&self.latest_sample) = Some(sample.clone());
        if let Some(subscriber) = lock(&self.subscriber).as_ref() {
            // Sending fails only while the window is closing.
            let _ = subscriber.send(LiveUpdate {
                sample,
                active_recording,
            });
        }
    }

    /// Sends the latest sample right away, so the window opens with real data.
    pub fn subscribe(&self, channel: Channel<LiveUpdate>) {
        let active_recording = lock(&self.recorder).active_recording();
        if let Some(sample) = lock(&self.latest_sample).clone() {
            let _ = channel.send(LiveUpdate {
                sample,
                active_recording,
            });
        }
        *lock(&self.subscriber) = Some(channel);
    }
}

fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
