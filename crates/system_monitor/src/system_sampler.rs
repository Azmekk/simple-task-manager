use std::collections::{HashMap, HashSet};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::app_directory::AppDirectory;
use crate::app_grouping::{IdentifiedProcess, group_by_app};
use crate::monitor_error::MonitorError;
use crate::sample::{ProcessUsage, SystemSample, SystemUsage};
use crate::webview_owner::WebviewOwners;
use crate::windows_api::app_network_trace::AppNetworkTrace;
use crate::windows_api::memory_status::read_memory_usage;
use crate::windows_api::network_totals::read_network_bytes;
use crate::windows_api::open_windows::processes_with_windows;
use crate::windows_api::performance_counters::{CounterValues, PerformanceCounters};
use crate::windows_api::process_control::ProcessIdentity;
use crate::windows_api::process_snapshot::{ProcessSnapshot, read_processes};
use crate::windows_api::processor_times::{ProcessorTimes, read_processor_times, read_uptime};

const HUNDRED_NANOSECONDS_PER_SECOND: f64 = 10_000_000.0;
const BITS_PER_BYTE: f64 = 8.0;

/// Turns the running totals kept by Windows into usage since the previous sample.
pub struct SystemSampler {
    counters: PerformanceCounters,
    app_network_trace: Option<AppNetworkTrace>,
    processor_count: f64,
    previous: Totals,
}

struct Totals {
    taken_at: Instant,
    processor: ProcessorTimes,
    network_bytes: u64,
    processes: HashMap<ProcessIdentity, ProcessTotals>,
}

#[derive(Clone, Copy)]
struct ProcessTotals {
    processor_time: i64,
    disk_bytes: i64,
}

impl SystemSampler {
    pub fn new() -> Result<Self, MonitorError> {
        Ok(Self {
            counters: PerformanceCounters::open()?,
            app_network_trace: None,
            processor_count: std::thread::available_parallelism()
                .map_or(1.0, |count| count.get() as f64),
            previous: Totals::read(&read_processes()?)?,
        })
    }

    /// Takes a fresh starting point, so the next sample doesn't cover the paused time.
    pub fn resume(&mut self) -> Result<(), MonitorError> {
        self.app_network_trace = AppNetworkTrace::start().ok();
        self.counters.collect();
        self.previous = Totals::read(&read_processes()?)?;
        Ok(())
    }

    /// Stops the network trace, the only part that costs anything while idle.
    pub fn pause(&mut self) {
        self.app_network_trace = None;
    }

    /// Loads the names of all running apps, so opening the window later doesn't have to.
    pub fn preload_app_names(directory: &mut AppDirectory) -> Result<(), MonitorError> {
        for process in read_processes()? {
            if let Some(path) = directory.executable_path(process.identity) {
                directory.renew_name_loading_budget();
                directory.app_name(&path);
            }
        }
        Ok(())
    }

    pub fn sample(&mut self, directory: &mut AppDirectory) -> Result<SystemSample, MonitorError> {
        directory.renew_name_loading_budget();
        let processes = read_processes()?;
        let current = Totals::read(&processes)?;
        let elapsed_seconds = current
            .taken_at
            .duration_since(self.previous.taken_at)
            .as_secs_f64()
            .max(0.001);

        let counters = self.counters.collect();
        let system = self.system_usage(&current, &counters, elapsed_seconds)?;
        let identified = self.identify_processes(&processes, &current, elapsed_seconds, directory);
        directory.forget_closed_processes(&running_processes(&processes));
        self.previous = current;

        Ok(SystemSample {
            taken_at_milliseconds: now_in_milliseconds(),
            system,
            apps: group_by_app(identified, &counters.graphics),
            has_app_network_usage: self.app_network_trace.is_some(),
        })
    }

    fn system_usage(
        &self,
        current: &Totals,
        counters: &CounterValues,
        elapsed_seconds: f64,
    ) -> Result<SystemUsage, MonitorError> {
        let network_bytes = current
            .network_bytes
            .saturating_sub(self.previous.network_bytes);
        Ok(SystemUsage {
            processor_percent: current
                .processor
                .busy_percent_since(self.previous.processor),
            graphics_percent: counters.graphics.system_percent(),
            memory: read_memory_usage()?,
            disk_bytes_per_second: counters.disk_bytes_per_second,
            network_bits_per_second: network_bytes as f64 * BITS_PER_BYTE / elapsed_seconds,
            uptime_seconds: read_uptime().as_secs(),
        })
    }

    fn identify_processes(
        &self,
        processes: &[ProcessSnapshot],
        current: &Totals,
        elapsed_seconds: f64,
        directory: &mut AppDirectory,
    ) -> Vec<IdentifiedProcess> {
        let windowed_processes = processes_with_windows();
        let network_bytes = self
            .app_network_trace
            .as_ref()
            .map(AppNetworkTrace::take_bytes_by_process)
            .unwrap_or_default();

        let webview_owners = WebviewOwners::new(processes);

        processes
            .iter()
            .map(|process| {
                let owner = webview_owners.owner(process);
                let identity = process.identity;
                let executable_path = directory.executable_path(owner.identity);
                let app_name = executable_path
                    .as_deref()
                    .and_then(|path| directory.app_name(path))
                    .unwrap_or_else(|| name_without_extension(&owner.executable_name));
                let received_and_sent = network_bytes
                    .get(&identity.process_id)
                    .copied()
                    .unwrap_or_default();
                let change = current.process_change(&self.previous, identity);
                IdentifiedProcess {
                    app_name,
                    executable_path,
                    has_window: windowed_processes.contains(&identity.process_id),
                    usage: ProcessUsage {
                        process_id: identity.process_id,
                        started_at: identity.started_at.to_string(),
                        executable_name: process.executable_name.clone(),
                        thread_count: process.thread_count,
                        processor_percent: change.processor_time as f64
                            / HUNDRED_NANOSECONDS_PER_SECOND
                            / elapsed_seconds
                            / self.processor_count
                            * 100.0,
                        memory_bytes: process.private_memory_bytes,
                        disk_bytes_per_second: change.disk_bytes as f64 / elapsed_seconds,
                        network_bits_per_second: received_and_sent as f64 * BITS_PER_BYTE
                            / elapsed_seconds,
                    },
                }
            })
            .collect()
    }
}

impl Totals {
    fn read(processes: &[ProcessSnapshot]) -> Result<Self, MonitorError> {
        Ok(Self {
            taken_at: Instant::now(),
            processor: read_processor_times()?,
            network_bytes: read_network_bytes(),
            processes: processes
                .iter()
                .map(|process| (process.identity, ProcessTotals::from(process)))
                .collect(),
        })
    }

    /// New processes report no change, so their whole history isn't counted as one burst.
    fn process_change(&self, previous: &Self, identity: ProcessIdentity) -> ProcessTotals {
        match (
            self.processes.get(&identity),
            previous.processes.get(&identity),
        ) {
            (Some(now), Some(before)) => ProcessTotals {
                processor_time: (now.processor_time - before.processor_time).max(0),
                disk_bytes: (now.disk_bytes - before.disk_bytes).max(0),
            },
            _ => ProcessTotals {
                processor_time: 0,
                disk_bytes: 0,
            },
        }
    }
}

impl From<&ProcessSnapshot> for ProcessTotals {
    fn from(process: &ProcessSnapshot) -> Self {
        Self {
            processor_time: process.processor_time,
            disk_bytes: process.transferred_bytes,
        }
    }
}

fn name_without_extension(executable_name: &str) -> String {
    executable_name
        .strip_suffix(".exe")
        .unwrap_or(executable_name)
        .to_owned()
}

fn running_processes(processes: &[ProcessSnapshot]) -> HashSet<ProcessIdentity> {
    processes.iter().map(|process| process.identity).collect()
}

fn now_in_milliseconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}
