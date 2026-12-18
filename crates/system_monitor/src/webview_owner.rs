use std::collections::HashMap;

use crate::process_family::is_child;
use crate::windows_api::process_snapshot::ProcessSnapshot;

const WEBVIEW_EXECUTABLE: &str = "msedgewebview2.exe";

/// Finds the app that a WebView2 process works for. Other processes belong to themselves.
pub struct WebviewOwners<'processes> {
    process_by_id: HashMap<u32, &'processes ProcessSnapshot>,
}

impl<'processes> WebviewOwners<'processes> {
    pub fn new(processes: &'processes [ProcessSnapshot]) -> Self {
        Self {
            process_by_id: processes
                .iter()
                .map(|process| (process.identity.process_id, process))
                .collect(),
        }
    }

    pub fn owner(&self, process: &'processes ProcessSnapshot) -> &'processes ProcessSnapshot {
        let mut ancestor = process;
        while is_webview(ancestor) {
            match self.process_by_id.get(&ancestor.parent_process_id) {
                Some(&parent) if is_child(ancestor, parent) => ancestor = parent,
                _ => return process,
            }
        }
        ancestor
    }
}

fn is_webview(process: &ProcessSnapshot) -> bool {
    process
        .executable_name
        .eq_ignore_ascii_case(WEBVIEW_EXECUTABLE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_api::process_control::ProcessIdentity;

    fn process(process_id: u32, parent_process_id: u32, executable_name: &str) -> ProcessSnapshot {
        ProcessSnapshot {
            identity: ProcessIdentity {
                process_id,
                started_at: i64::from(process_id),
            },
            parent_process_id,
            executable_name: executable_name.into(),
            thread_count: 1,
            processor_time: 0,
            private_memory_bytes: 0,
            transferred_bytes: 0,
        }
    }

    fn owner_id(processes: &[ProcessSnapshot], index: usize) -> u32 {
        let owners = WebviewOwners::new(processes);
        owners.owner(&processes[index]).identity.process_id
    }

    #[test]
    fn webviews_belong_to_the_app_that_started_them() {
        let processes = [
            process(10, 1, "Chat.exe"),
            process(20, 10, "msedgewebview2.exe"),
            process(30, 20, "msedgewebview2.exe"),
        ];

        assert_eq!(owner_id(&processes, 1), 10);
        assert_eq!(owner_id(&processes, 2), 10);
    }

    #[test]
    fn other_processes_belong_to_themselves() {
        let processes = [process(10, 1, "Chat.exe"), process(20, 10, "Helper.exe")];

        assert_eq!(owner_id(&processes, 1), 20);
    }

    #[test]
    fn a_webview_stands_alone_when_its_app_has_closed() {
        let processes = [process(20, 10, "msedgewebview2.exe")];

        assert_eq!(owner_id(&processes, 0), 20);
    }
}
