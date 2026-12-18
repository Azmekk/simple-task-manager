use serde::Serialize;

/// Everything the interface needs for one refresh.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSample {
    pub taken_at_milliseconds: u64,
    pub system: SystemUsage,
    pub apps: Vec<AppUsage>,
    /// False when Windows denies per-app network data, which needs administrator rights.
    pub has_app_network_usage: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemUsage {
    pub processor_percent: f64,
    pub graphics_percent: f64,
    pub memory: MemoryUsage,
    pub disk_bytes_per_second: f64,
    pub network_bits_per_second: f64,
    pub uptime_seconds: u64,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryUsage {
    pub used_bytes: u64,
    /// Memory Windows can use, after hardware reservations.
    pub total_bytes: u64,
    pub installed_bytes: u64,
    pub committed_bytes: u64,
    pub commit_limit_bytes: u64,
    pub cached_bytes: u64,
    pub paged_pool_bytes: u64,
    pub non_paged_pool_bytes: u64,
}

/// One app and all of its processes.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUsage {
    pub id: String,
    pub name: String,
    pub executable_path: Option<String>,
    pub has_window: bool,
    pub processor_percent: f64,
    pub graphics_percent: f64,
    pub memory_bytes: u64,
    pub disk_bytes_per_second: f64,
    pub network_bits_per_second: f64,
    pub processes: Vec<ProcessUsage>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessUsage {
    pub process_id: u32,
    /// Sent as text because it does not fit in a JavaScript number.
    pub started_at: String,
    pub executable_name: String,
    pub thread_count: u32,
    pub processor_percent: f64,
    pub memory_bytes: u64,
    pub disk_bytes_per_second: f64,
    pub network_bits_per_second: f64,
}
