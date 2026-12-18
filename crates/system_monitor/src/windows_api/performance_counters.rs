use std::collections::HashMap;

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
    PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
    PdhGetFormattedCounterArrayW, PdhGetFormattedCounterValue, PdhOpenQueryW,
};
use windows::core::{Error, HRESULT, PCWSTR, w};

use crate::monitor_error::MonitorError;
use crate::windows_api::wide_text::text_from_pointer;

#[derive(Clone, Copy, Default)]
pub struct CounterValues {
    pub disk_bytes_per_second: f64,
    pub graphics_percent: f64,
}

/// Disk and GPU usage, which Windows only offers as performance counters.
pub struct PerformanceCounters {
    query: PDH_HQUERY,
    disk_bytes: Option<PDH_HCOUNTER>,
    graphics_engines: Option<PDH_HCOUNTER>,
}

impl PerformanceCounters {
    pub fn open() -> Result<Self, MonitorError> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: the output is a live local.
        let status = unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &raw mut query) };
        if status != ERROR_SUCCESS.0 {
            return Err(Error::from_hresult(HRESULT(status as i32)).into());
        }
        let counters = Self {
            query,
            disk_bytes: add_counter(query, w!("\\PhysicalDisk(_Total)\\Disk Bytes/sec")),
            graphics_engines: add_counter(query, w!("\\GPU Engine(*)\\Utilization Percentage")),
        };
        // Rates need an earlier reading to compare with.
        // SAFETY: the query is open.
        unsafe { PdhCollectQueryData(query) };
        Ok(counters)
    }

    pub fn collect(&mut self) -> CounterValues {
        // SAFETY: the query is open.
        unsafe { PdhCollectQueryData(self.query) };
        CounterValues {
            disk_bytes_per_second: self.disk_bytes.and_then(read_value).unwrap_or(0.0),
            graphics_percent: self
                .graphics_engines
                .map(read_named_values)
                .map_or(0.0, |engines| busiest_engine_percent(&engines)),
        }
    }
}

impl Drop for PerformanceCounters {
    fn drop(&mut self) {
        // SAFETY: this type owns the query.
        unsafe { PdhCloseQuery(self.query) };
    }
}

/// Adds up each engine across processes and returns the busiest, as Task Manager does.
fn busiest_engine_percent(values: &[(String, f64)]) -> f64 {
    let mut percent_by_engine: HashMap<&str, f64> = HashMap::new();
    for (instance_name, percent) in values {
        // Names look like "pid_1234_luid_0x0_0x1234_phys_0_eng_0_engtype_3D".
        if let Some((_process, engine)) = instance_name.split_once("_luid_") {
            *percent_by_engine.entry(engine).or_default() += percent;
        }
    }
    percent_by_engine
        .into_values()
        .fold(0.0, f64::max)
        .min(100.0)
}

fn add_counter(query: PDH_HQUERY, path: PCWSTR) -> Option<PDH_HCOUNTER> {
    let mut counter = PDH_HCOUNTER::default();
    // SAFETY: the query is open and the output is a live local.
    let status = unsafe { PdhAddEnglishCounterW(query, path, 0, &raw mut counter) };
    (status == ERROR_SUCCESS.0).then_some(counter)
}

fn read_value(counter: PDH_HCOUNTER) -> Option<f64> {
    let mut value = PDH_FMT_COUNTERVALUE::default();
    // SAFETY: the counter belongs to an open query, and the double format fills doubleValue.
    unsafe {
        let status = PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &raw mut value);
        (status == ERROR_SUCCESS.0).then_some(value.Anonymous.doubleValue)
    }
}

fn read_named_values(counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
    let mut buffer_bytes = 0;
    let mut item_count = 0;
    // SAFETY: the first call asks for the size, the second gets a buffer of at least that size.
    // The names point into the buffer, which outlives the loop.
    unsafe {
        let status = PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_DOUBLE,
            &raw mut buffer_bytes,
            &raw mut item_count,
            None,
        );
        if status != PDH_MORE_DATA {
            return Vec::new();
        }
        let item_bytes = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        let mut items = vec![
            PDH_FMT_COUNTERVALUE_ITEM_W::default();
            (buffer_bytes as usize).div_ceil(item_bytes)
        ];
        let status = PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_DOUBLE,
            &raw mut buffer_bytes,
            &raw mut item_count,
            Some(items.as_mut_ptr()),
        );
        if status != ERROR_SUCCESS.0 {
            return Vec::new();
        }
        items
            .iter()
            .take(item_count as usize)
            .map(|item| {
                (
                    text_from_pointer(item.szName),
                    item.FmtValue.Anonymous.doubleValue,
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_busiest_engine_across_processes() {
        let values = [
            (
                "pid_1_luid_0x0_0x1_phys_0_eng_0_engtype_3D".to_owned(),
                30.0,
            ),
            (
                "pid_2_luid_0x0_0x1_phys_0_eng_0_engtype_3D".to_owned(),
                25.0,
            ),
            (
                "pid_1_luid_0x0_0x1_phys_0_eng_1_engtype_Copy".to_owned(),
                40.0,
            ),
        ];

        assert!((busiest_engine_percent(&values) - 55.0).abs() < f64::EPSILON);
    }
}
