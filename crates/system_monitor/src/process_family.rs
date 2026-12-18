use std::collections::HashSet;

use crate::monitor_error::MonitorError;
use crate::windows_api::process_control::raise_priority;
use crate::windows_api::process_snapshot::{ProcessSnapshot, read_processes};

/// Raises every process started by the given one, directly or through another.
/// Adds the raised processes to `already_raised`, so repeated calls only handle new ones.
pub fn raise_started_processes(
    process_id: u32,
    already_raised: &mut HashSet<u32>,
) -> Result<(), MonitorError> {
    for started_id in started_process_ids(&read_processes()?, process_id) {
        if !already_raised.contains(&started_id) && raise_priority(started_id).is_ok() {
            already_raised.insert(started_id);
        }
    }
    Ok(())
}

fn started_process_ids(processes: &[ProcessSnapshot], root_id: u32) -> Vec<u32> {
    let mut family: Vec<&ProcessSnapshot> = processes
        .iter()
        .filter(|process| process.identity.process_id == root_id)
        .collect();
    let mut next = 0;
    while let Some(&parent) = family.get(next) {
        family.extend(processes.iter().filter(|process| is_child(process, parent)));
        next += 1;
    }
    family
        .iter()
        .skip(1)
        .map(|process| process.identity.process_id)
        .collect()
}

/// A process older than its "parent" belongs to an earlier process that had the same id.
pub fn is_child(process: &ProcessSnapshot, parent: &ProcessSnapshot) -> bool {
    process.parent_process_id == parent.identity.process_id
        && process.identity.started_at > parent.identity.started_at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_api::process_control::ProcessIdentity;

    fn process(process_id: u32, parent_process_id: u32, started_at: i64) -> ProcessSnapshot {
        ProcessSnapshot {
            identity: ProcessIdentity {
                process_id,
                started_at,
            },
            parent_process_id,
            executable_name: "app.exe".into(),
            thread_count: 1,
            processor_time: 0,
            private_memory_bytes: 0,
            transferred_bytes: 0,
        }
    }

    #[test]
    fn finds_children_and_grandchildren_only() {
        let processes = [
            process(10, 1, 100),
            process(20, 10, 200),
            process(30, 20, 300),
            process(40, 1, 400),
        ];

        assert_eq!(started_process_ids(&processes, 10), vec![20, 30]);
    }

    #[test]
    fn ignores_older_processes_whose_parent_id_was_reused() {
        let processes = [process(10, 1, 100), process(20, 10, 50)];

        assert!(started_process_ids(&processes, 10).is_empty());
    }
}
