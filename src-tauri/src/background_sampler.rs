use std::sync::Arc;
use std::time::Duration;

use system_monitor::{AppDirectory, MonitorError, SystemSampler};

use crate::app_state::AppState;

const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);
/// Short enough to finish while the window is still loading.
const FIRST_SAMPLE_DELAY: Duration = Duration::from_millis(150);

/// Samples on its own thread, and sleeps while nobody needs the data.
pub fn start(state: Arc<AppState>) {
    std::thread::spawn(move || {
        if let Err(error) = run(&state) {
            eprintln!("Sampling stopped: {error}");
        }
    });
}

fn run(state: &AppState) -> Result<(), MonitorError> {
    let mut sampler = SystemSampler::new()?;
    let mut directory = AppDirectory::default();
    if !state.is_sampling_needed() {
        SystemSampler::preload_app_names(&mut directory)?;
    }
    loop {
        state.wait_until_sampling_is_needed();
        sampler.resume()?;
        sample_while_needed(state, &mut sampler, &mut directory);
        sampler.pause();
    }
}

fn sample_while_needed(
    state: &AppState,
    sampler: &mut SystemSampler,
    directory: &mut AppDirectory,
) {
    state.wait_for_next_sample(FIRST_SAMPLE_DELAY);
    while state.is_sampling_needed() {
        match sampler.sample(directory) {
            Ok(sample) => state.publish(sample),
            Err(error) => eprintln!("Skipped a sample: {error}"),
        }
        state.wait_for_next_sample(SAMPLE_INTERVAL);
    }
}
