use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::windows_api::executable_description::read_description;
use crate::windows_api::executable_path::read_executable_path;
use crate::windows_api::process_control::ProcessIdentity;

const NAME_LOADING_BUDGET: Duration = Duration::from_millis(60);

/// Remembers where each process lives and what its app is called.
#[derive(Default)]
pub struct AppDirectory {
    path_by_process: HashMap<ProcessIdentity, Option<String>>,
    name_by_path: HashMap<String, Option<String>>,
    time_spent_loading: Duration,
}

impl AppDirectory {
    /// Names load from disk, so each sample only loads as many as fit in the budget.
    pub fn renew_name_loading_budget(&mut self) {
        self.time_spent_loading = Duration::ZERO;
    }

    pub fn executable_path(&mut self, process: ProcessIdentity) -> Option<String> {
        self.path_by_process
            .entry(process)
            .or_insert_with(|| read_executable_path(process.process_id))
            .clone()
    }

    /// The friendly name of an executable, such as "Google Chrome" for chrome.exe.
    pub fn app_name(&mut self, executable_path: &str) -> Option<String> {
        if let Some(known_name) = self.name_by_path.get(executable_path) {
            return known_name.clone();
        }
        if self.time_spent_loading >= NAME_LOADING_BUDGET {
            return None;
        }
        self.load_app_name(executable_path)
    }

    fn load_app_name(&mut self, executable_path: &str) -> Option<String> {
        let started = Instant::now();
        let name = read_description(executable_path);
        self.time_spent_loading += started.elapsed();
        self.name_by_path
            .insert(executable_path.to_owned(), name.clone());
        name
    }

    pub fn forget_closed_processes(&mut self, running: &HashSet<ProcessIdentity>) {
        self.path_by_process
            .retain(|process, _| running.contains(process));
    }
}
