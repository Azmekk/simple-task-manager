use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app_state::AppState;

const CHECK_INTERVAL: Duration = Duration::from_millis(20);
const LONGEST_OPENING: Duration = Duration::from_secs(15);

/// Keeps WebView2 from waiting behind other apps while it starts on a busy PC.
pub fn raise_until_page_is_ready(state: Arc<AppState>) {
    std::thread::spawn(move || {
        let started = Instant::now();
        let mut raised_processes = HashSet::new();
        while !state.is_page_ready() && started.elapsed() < LONGEST_OPENING {
            let result =
                system_monitor::raise_started_processes(std::process::id(), &mut raised_processes);
            if let Err(error) = result {
                eprintln!("Could not raise WebView2 priority: {error}");
                return;
            }
            std::thread::sleep(CHECK_INTERVAL);
        }
    });
}
