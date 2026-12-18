use serde::Serialize;
use windows::Win32::Foundation::ERROR_MORE_DATA;
use windows::Win32::System::Services::{
    CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW, OpenSCManagerW,
    SC_ENUM_PROCESS_INFO, SC_HANDLE, SC_MANAGER_ENUMERATE_SERVICE, SERVICE_RUNNING,
    SERVICE_STATE_ALL, SERVICE_WIN32,
};
use windows::core::PCWSTR;

use crate::monitor_error::MonitorError;
use crate::windows_api::wide_text::text_from_pointer;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceEntry {
    pub name: String,
    pub display_name: String,
    pub process_id: Option<u32>,
    pub is_running: bool,
}

struct ServiceManager(SC_HANDLE);

impl Drop for ServiceManager {
    fn drop(&mut self) {
        // SAFETY: this type owns the handle.
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

pub fn list_services() -> Result<Vec<ServiceEntry>, MonitorError> {
    // SAFETY: null names select this computer and its active database.
    let manager = ServiceManager(unsafe {
        OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ENUMERATE_SERVICE)?
    });
    let mut buffer: Vec<u64> = Vec::new();
    loop {
        let mut missing_bytes = 0;
        let mut service_count = 0;
        // SAFETY: the byte view covers exactly the live buffer.
        let result = unsafe {
            let buffer_bytes = std::slice::from_raw_parts_mut(
                buffer.as_mut_ptr().cast::<u8>(),
                size_of_val(buffer.as_slice()),
            );
            EnumServicesStatusExW(
                manager.0,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                Some(buffer_bytes),
                &raw mut missing_bytes,
                &raw mut service_count,
                None,
                PCWSTR::null(),
            )
        };
        match result {
            Ok(()) => return Ok(read_entries(&buffer, service_count as usize)),
            Err(error) if error.code() == ERROR_MORE_DATA.to_hresult() => {
                let missing_words = (missing_bytes as usize).div_ceil(size_of::<u64>());
                buffer = vec![0; buffer.len() + missing_words];
            }
            Err(error) => return Err(error.into()),
        }
    }
}

fn read_entries(buffer: &[u64], service_count: usize) -> Vec<ServiceEntry> {
    let first_entry = buffer.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>();
    // SAFETY: Windows wrote this many entries, and their text lives in the same buffer.
    let entries = unsafe { std::slice::from_raw_parts(first_entry, service_count) };
    entries
        .iter()
        .map(|entry| {
            let status = &entry.ServiceStatusProcess;
            ServiceEntry {
                // SAFETY: both names are null-terminated text inside the buffer.
                name: unsafe { text_from_pointer(entry.lpServiceName) },
                // SAFETY: as above.
                display_name: unsafe { text_from_pointer(entry.lpDisplayName) },
                process_id: (status.dwProcessId != 0).then_some(status.dwProcessId),
                is_running: status.dwCurrentState == SERVICE_RUNNING,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_a_service_every_windows_pc_runs() {
        let services = list_services().unwrap();

        assert!(
            services
                .iter()
                .any(|service| service.name.eq_ignore_ascii_case("EventLog") && service.is_running)
        );
    }
}
