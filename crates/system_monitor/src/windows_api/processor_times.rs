use std::time::Duration;

use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::GetSystemTimes;

use crate::monitor_error::MonitorError;

#[derive(Clone, Copy)]
pub struct ProcessorTimes {
    idle: u64,
    total: u64,
}

impl ProcessorTimes {
    pub fn busy_percent_since(self, earlier: Self) -> f64 {
        let total = self.total.saturating_sub(earlier.total);
        if total == 0 {
            return 0.0;
        }
        let idle = self.idle.saturating_sub(earlier.idle).min(total);
        (total - idle) as f64 / total as f64 * 100.0
    }
}

pub fn read_processor_times() -> Result<ProcessorTimes, MonitorError> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: every output is a live local.
    unsafe {
        GetSystemTimes(
            Some(&raw mut idle),
            Some(&raw mut kernel),
            Some(&raw mut user),
        )?;
    }
    // Kernel time already includes idle time.
    Ok(ProcessorTimes {
        idle: ticks(idle),
        total: ticks(kernel) + ticks(user),
    })
}

pub fn read_uptime() -> Duration {
    // SAFETY: takes no arguments.
    Duration::from_millis(unsafe { GetTickCount64() })
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_the_busy_share_of_elapsed_time() {
        let earlier = ProcessorTimes {
            idle: 100,
            total: 200,
        };
        let later = ProcessorTimes {
            idle: 175,
            total: 300,
        };

        assert!((later.busy_percent_since(earlier) - 25.0).abs() < f64::EPSILON);
    }

    #[test]
    fn reports_zero_when_no_time_passed() {
        let now = ProcessorTimes {
            idle: 100,
            total: 200,
        };

        assert!(now.busy_percent_since(now).abs() < f64::EPSILON);
    }
}
