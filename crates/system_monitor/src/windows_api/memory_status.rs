use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::SystemInformation::GetPhysicallyInstalledSystemMemory;

use crate::monitor_error::MonitorError;
use crate::sample::MemoryUsage;

pub fn read_memory_usage() -> Result<MemoryUsage, MonitorError> {
    let mut information = PERFORMANCE_INFORMATION::default();
    let information_bytes = size_of::<PERFORMANCE_INFORMATION>() as u32;
    // SAFETY: the pointer and size describe the same live struct.
    unsafe { GetPerformanceInfo(&raw mut information, information_bytes)? };

    let to_bytes = |pages: usize| (pages * information.PageSize) as u64;
    let total_bytes = to_bytes(information.PhysicalTotal);
    Ok(MemoryUsage {
        used_bytes: total_bytes - to_bytes(information.PhysicalAvailable),
        total_bytes,
        installed_bytes: read_installed_bytes().unwrap_or(total_bytes),
        committed_bytes: to_bytes(information.CommitTotal),
        commit_limit_bytes: to_bytes(information.CommitLimit),
        cached_bytes: to_bytes(information.SystemCache),
        paged_pool_bytes: to_bytes(information.KernelPaged),
        non_paged_pool_bytes: to_bytes(information.KernelNonpaged),
    })
}

fn read_installed_bytes() -> Option<u64> {
    let mut installed_kilobytes = 0;
    // SAFETY: the output is a live local.
    unsafe { GetPhysicallyInstalledSystemMemory(&raw mut installed_kilobytes).ok()? };
    Some(installed_kilobytes * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_in_use_fits_in_the_total() {
        let memory = read_memory_usage().unwrap();

        assert!(memory.used_bytes > 0);
        assert!(memory.used_bytes <= memory.total_bytes);
        assert!(memory.total_bytes <= memory.installed_bytes);
    }
}
