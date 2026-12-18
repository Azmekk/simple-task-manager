use std::collections::HashMap;

use crate::sample::{AppUsage, ProcessUsage};

/// A process with the details needed to place it under its app.
pub struct IdentifiedProcess {
    pub app_name: String,
    pub executable_path: Option<String>,
    pub has_window: bool,
    pub usage: ProcessUsage,
}

pub fn group_by_app(processes: Vec<IdentifiedProcess>) -> Vec<AppUsage> {
    let mut apps: HashMap<String, AppUsage> = HashMap::new();
    for process in processes {
        let app_id = app_id(&process);
        let app = apps
            .entry(app_id.clone())
            .or_insert_with(|| empty_app(app_id, &process));
        add_process(app, process);
    }
    apps.into_values().collect()
}

fn app_id(process: &IdentifiedProcess) -> String {
    process
        .executable_path
        .as_ref()
        .unwrap_or(&process.usage.executable_name)
        .to_lowercase()
}

fn empty_app(id: String, first_process: &IdentifiedProcess) -> AppUsage {
    AppUsage {
        id,
        name: first_process.app_name.clone(),
        executable_path: first_process.executable_path.clone(),
        has_window: false,
        processor_percent: 0.0,
        memory_bytes: 0,
        disk_bytes_per_second: 0.0,
        network_bits_per_second: 0.0,
        processes: Vec::new(),
    }
}

fn add_process(app: &mut AppUsage, process: IdentifiedProcess) {
    app.has_window |= process.has_window;
    app.processor_percent += process.usage.processor_percent;
    app.memory_bytes += process.usage.memory_bytes;
    app.disk_bytes_per_second += process.usage.disk_bytes_per_second;
    app.network_bits_per_second += process.usage.network_bits_per_second;
    app.processes.push(process.usage);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(process_id: u32, path: &str, has_window: bool) -> IdentifiedProcess {
        IdentifiedProcess {
            app_name: "Browser".into(),
            executable_path: Some(path.into()),
            has_window,
            usage: ProcessUsage {
                process_id,
                started_at: "1".into(),
                executable_name: "browser.exe".into(),
                thread_count: 4,
                processor_percent: 1.5,
                memory_bytes: 100,
                disk_bytes_per_second: 10.0,
                network_bits_per_second: 20.0,
            },
        }
    }

    #[test]
    fn adds_up_processes_of_the_same_app() {
        let apps = group_by_app(vec![
            process(1, r"C:\Apps\browser.exe", false),
            process(2, r"C:\apps\Browser.exe", true),
        ]);

        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].processes.len(), 2);
        assert_eq!(apps[0].memory_bytes, 200);
        assert!((apps[0].processor_percent - 3.0).abs() < f64::EPSILON);
        assert!(apps[0].has_window);
    }

    #[test]
    fn keeps_different_executables_apart() {
        let apps = group_by_app(vec![
            process(1, r"C:\One\browser.exe", false),
            process(2, r"C:\Two\browser.exe", false),
        ]);

        assert_eq!(apps.len(), 2);
    }
}
