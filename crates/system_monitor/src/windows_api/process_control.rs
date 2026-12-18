use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows::Win32::System::Threading::{
    GetProcessTimes, HIGH_PRIORITY_CLASS, IsProcessCritical, OpenProcess, PROCESS_ACCESS_RIGHTS,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION, PROCESS_TERMINATE,
    SetPriorityClass, TerminateProcess,
};
use windows::core::BOOL;

use crate::monitor_error::MonitorError;

const SYSTEM_PROCESS_ID: u32 = 4;
const EXIT_CODE: u32 = 1;

/// Windows reuses process ids, so the start time is needed to tell processes apart.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ProcessIdentity {
    pub process_id: u32,
    pub started_at: i64,
}

struct ProcessHandle(HANDLE);

impl ProcessHandle {
    fn open(process_id: u32, access: PROCESS_ACCESS_RIGHTS) -> windows::core::Result<Self> {
        // SAFETY: no pointers are passed.
        unsafe { OpenProcess(access, false, process_id) }.map(Self)
    }

    fn started_at(&self) -> windows::core::Result<i64> {
        let mut created = FILETIME::default();
        let mut exited = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        // SAFETY: the handle is open and every output is a live local.
        unsafe {
            GetProcessTimes(
                self.0,
                &raw mut created,
                &raw mut exited,
                &raw mut kernel,
                &raw mut user,
            )?;
        }
        Ok(i64::from(created.dwHighDateTime) << 32 | i64::from(created.dwLowDateTime))
    }

    fn is_critical(&self) -> windows::core::Result<bool> {
        let mut critical = BOOL::default();
        // SAFETY: the handle is open and the output is a live local.
        unsafe { IsProcessCritical(self.0, &raw mut critical)? };
        Ok(critical.as_bool())
    }
}

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        // SAFETY: this type owns the handle.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Uses the same priority as Windows Task Manager.
pub fn raise_priority(process_id: u32) -> Result<(), MonitorError> {
    let handle = ProcessHandle::open(process_id, PROCESS_SET_INFORMATION)?;
    // SAFETY: the handle is open with permission to change the priority.
    unsafe { SetPriorityClass(handle.0, HIGH_PRIORITY_CLASS)? };
    Ok(())
}

pub fn end_process(process: ProcessIdentity) -> Result<(), MonitorError> {
    if process.process_id <= SYSTEM_PROCESS_ID {
        return Err(MonitorError::CriticalProcess);
    }
    let handle = ProcessHandle::open(
        process.process_id,
        PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
    )?;
    if handle.started_at()? != process.started_at {
        return Err(MonitorError::ProcessAlreadyClosed);
    }
    if handle.is_critical()? {
        return Err(MonitorError::CriticalProcess);
    }
    // SAFETY: the handle is open with permission to terminate.
    unsafe { TerminateProcess(handle.0, EXIT_CODE)? };
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::process::{Child, Command};

    use super::*;

    fn start_waiting_process() -> Child {
        Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap()
    }

    fn identity_of(child: &Child) -> ProcessIdentity {
        let handle = ProcessHandle::open(child.id(), PROCESS_QUERY_LIMITED_INFORMATION).unwrap();
        ProcessIdentity {
            process_id: child.id(),
            started_at: handle.started_at().unwrap(),
        }
    }

    #[test]
    fn ends_a_process_started_by_the_test() {
        let mut child = start_waiting_process();

        end_process(identity_of(&child)).unwrap();

        assert_eq!(child.wait().unwrap().code(), Some(EXIT_CODE as i32));
    }

    #[test]
    fn leaves_a_process_alone_when_its_start_time_differs() {
        let mut child = start_waiting_process();
        let mut reused_id = identity_of(&child);
        reused_id.started_at += 1;

        let result = end_process(reused_id);

        assert!(matches!(result, Err(MonitorError::ProcessAlreadyClosed)));
        assert!(child.try_wait().unwrap().is_none());
        child.kill().unwrap();
        child.wait().unwrap();
    }

    #[test]
    fn refuses_the_system_process() {
        let system = ProcessIdentity {
            process_id: SYSTEM_PROCESS_ID,
            started_at: 0,
        };

        assert!(matches!(
            end_process(system),
            Err(MonitorError::CriticalProcess)
        ));
    }
}
