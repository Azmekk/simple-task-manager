use std::ffi::c_void;

use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::{STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING};

use crate::monitor_error::MonitorError;
use crate::windows_api::process_control::ProcessIdentity;

const SYSTEM_PROCESS_INFORMATION_CLASS: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(5);
const IDLE_PROCESS_ID: u32 = 0;
const INITIAL_BUFFER_WORDS: usize = 256 * 1024;

pub struct ProcessSnapshot {
    pub identity: ProcessIdentity,
    pub parent_process_id: u32,
    pub executable_name: String,
    pub thread_count: u32,
    /// Total processor time in 100 nanosecond units.
    pub processor_time: i64,
    pub private_memory_bytes: u64,
    pub transferred_bytes: i64,
}

/// The documented struct hides most of these fields as reserved.
#[repr(C)]
struct ProcessRecord {
    next_entry_offset: u32,
    thread_count: u32,
    private_working_set_bytes: i64,
    hard_fault_count: u32,
    thread_count_high_watermark: u32,
    cycle_time: u64,
    created_at: i64,
    user_time: i64,
    kernel_time: i64,
    image_name: UNICODE_STRING,
    base_priority: i32,
    process_id: usize,
    parent_process_id: usize,
    handle_count: u32,
    session_id: u32,
    unique_process_key: usize,
    memory_counters: [usize; 12],
    operation_counts: [i64; 3],
    read_bytes: i64,
    written_bytes: i64,
    other_bytes: i64,
}

/// Reads every process with a single system call.
pub fn read_processes() -> Result<Vec<ProcessSnapshot>, MonitorError> {
    let buffer = query_process_buffer()?;
    let mut processes = Vec::new();
    let mut offset = 0;
    loop {
        // SAFETY: Windows filled the buffer with a chain of records, and each offset stays inside it.
        let record = unsafe { &*buffer.as_ptr().byte_add(offset).cast::<ProcessRecord>() };
        if record.process_id as u32 != IDLE_PROCESS_ID {
            processes.push(snapshot_from_record(record));
        }
        if record.next_entry_offset == 0 {
            return Ok(processes);
        }
        offset += record.next_entry_offset as usize;
    }
}

/// Uses u64 words so the records are aligned.
fn query_process_buffer() -> Result<Vec<u64>, MonitorError> {
    let mut buffer = vec![0_u64; INITIAL_BUFFER_WORDS];
    loop {
        let buffer_bytes = size_of_val(buffer.as_slice());
        let mut needed_bytes = 0;
        // SAFETY: the pointer and length describe the same live buffer.
        let status = unsafe {
            NtQuerySystemInformation(
                SYSTEM_PROCESS_INFORMATION_CLASS,
                buffer.as_mut_ptr().cast::<c_void>(),
                buffer_bytes as u32,
                &raw mut needed_bytes,
            )
        };
        if status != STATUS_INFO_LENGTH_MISMATCH {
            status.ok()?;
            return Ok(buffer);
        }
        buffer.resize(buffer.len() * 2, 0);
    }
}

fn snapshot_from_record(record: &ProcessRecord) -> ProcessSnapshot {
    ProcessSnapshot {
        identity: ProcessIdentity {
            process_id: record.process_id as u32,
            started_at: record.created_at,
        },
        parent_process_id: record.parent_process_id as u32,
        executable_name: image_name(record),
        thread_count: record.thread_count,
        processor_time: record.user_time + record.kernel_time,
        private_memory_bytes: record.private_working_set_bytes.max(0) as u64,
        transferred_bytes: record.read_bytes + record.written_bytes,
    }
}

fn image_name(record: &ProcessRecord) -> String {
    let name = &record.image_name;
    if name.Buffer.is_null() {
        return "System".to_owned();
    }
    let character_count = usize::from(name.Length) / 2;
    // SAFETY: the name points into the same buffer as the record and Length is in bytes.
    let characters = unsafe { std::slice::from_raw_parts(name.Buffer.0, character_count) };
    String::from_utf16_lossy(characters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_this_test_process() {
        let processes = read_processes().unwrap();
        let own_process = processes
            .iter()
            .find(|process| process.identity.process_id == std::process::id())
            .unwrap();

        assert!(own_process.executable_name.ends_with(".exe"));
        assert!(own_process.private_memory_bytes > 0);
        assert!(own_process.thread_count > 0);
    }
}
