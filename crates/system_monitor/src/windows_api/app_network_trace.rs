use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::thread::JoinHandle;

use windows::Win32::System::Diagnostics::Etw::{
    CONTROLTRACE_HANDLE, CloseTrace, ControlTraceW, EVENT_CONTROL_CODE_ENABLE_PROVIDER,
    EVENT_RECORD, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES,
    EVENT_TRACE_REAL_TIME_MODE, EnableTraceEx2, OpenTraceW, PROCESS_TRACE_MODE_EVENT_RECORD,
    PROCESS_TRACE_MODE_REAL_TIME, ProcessTrace, StartTraceW, TRACE_LEVEL_INFORMATION,
    WNODE_FLAG_TRACED_GUID,
};
use windows::core::{GUID, PCWSTR, PWSTR, w};

use crate::monitor_error::MonitorError;

const SESSION_NAME: PCWSTR = w!("SimpleTaskManagerNetwork");
const SESSION_NAME_CAPACITY: usize = 64;
const KERNEL_NETWORK_PROVIDER: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
const IPV4_AND_IPV6_KEYWORDS: u64 = 0x10 | 0x20;
/// TCP and UDP, sent and received, over IPv4 and IPv6.
const TRANSFER_EVENT_IDS: [u16; 8] = [10, 11, 26, 27, 42, 43, 58, 59];

type BytesByProcess = Mutex<HashMap<u32, u64>>;

/// Counts network bytes per process with a Windows event trace. Needs administrator rights.
pub struct AppNetworkTrace {
    session: CONTROLTRACE_HANDLE,
    bytes_by_process: Box<BytesByProcess>,
    reader: Option<JoinHandle<()>>,
}

/// Windows writes the session name right after the properties.
#[repr(C)]
struct SessionProperties {
    properties: EVENT_TRACE_PROPERTIES,
    name: [u16; SESSION_NAME_CAPACITY],
}

impl SessionProperties {
    fn new() -> Self {
        let mut properties = EVENT_TRACE_PROPERTIES::default();
        properties.Wnode.BufferSize = size_of::<Self>() as u32;
        properties.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        properties.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        properties.FlushTimer = 1;
        properties.LoggerNameOffset = size_of::<EVENT_TRACE_PROPERTIES>() as u32;
        Self {
            properties,
            name: [0; SESSION_NAME_CAPACITY],
        }
    }
}

impl AppNetworkTrace {
    pub fn start() -> Result<Self, MonitorError> {
        // A session outlives a crash, so an old one may still be running.
        stop_session(CONTROLTRACE_HANDLE::default());

        let mut trace = Self {
            session: start_session()?,
            bytes_by_process: Box::default(),
            reader: None,
        };
        enable_network_events(trace.session)?;
        let context = &raw const *trace.bytes_by_process as usize;
        trace.reader = Some(std::thread::spawn(move || {
            read_events(context as *mut c_void);
        }));
        Ok(trace)
    }

    /// Returns the bytes counted since the last call.
    pub fn take_bytes_by_process(&self) -> HashMap<u32, u64> {
        self.bytes_by_process
            .lock()
            .map(|mut bytes_by_process| std::mem::take(&mut *bytes_by_process))
            .unwrap_or_default()
    }
}

impl Drop for AppNetworkTrace {
    fn drop(&mut self) {
        // The reader uses the byte counts, so it must finish before they are freed.
        stop_session(self.session);
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

fn start_session() -> Result<CONTROLTRACE_HANDLE, MonitorError> {
    let mut session = CONTROLTRACE_HANDLE::default();
    let mut properties = SessionProperties::new();
    // SAFETY: the properties are followed by room for the name, as their offsets state.
    unsafe {
        StartTraceW(
            &raw mut session,
            SESSION_NAME,
            (&raw mut properties).cast::<EVENT_TRACE_PROPERTIES>(),
        )
        .ok()?;
    }
    Ok(session)
}

fn stop_session(session: CONTROLTRACE_HANDLE) {
    let mut properties = SessionProperties::new();
    // SAFETY: as in `start_session`. The name is used when the handle is empty.
    unsafe {
        let _ = ControlTraceW(
            session,
            SESSION_NAME,
            (&raw mut properties).cast::<EVENT_TRACE_PROPERTIES>(),
            EVENT_TRACE_CONTROL_STOP,
        );
    }
}

fn enable_network_events(session: CONTROLTRACE_HANDLE) -> Result<(), MonitorError> {
    // SAFETY: the session is running and the provider id is static.
    unsafe {
        EnableTraceEx2(
            session,
            &KERNEL_NETWORK_PROVIDER,
            EVENT_CONTROL_CODE_ENABLE_PROVIDER.0,
            TRACE_LEVEL_INFORMATION as u8,
            IPV4_AND_IPV6_KEYWORDS,
            0,
            0,
            None,
        )
        .ok()?;
    }
    Ok(())
}

/// Blocks until the session stops.
fn read_events(context: *mut c_void) {
    let mut log_file = EVENT_TRACE_LOGFILEW {
        LoggerName: PWSTR(SESSION_NAME.0.cast_mut()),
        Context: context,
        ..Default::default()
    };
    log_file.Anonymous1.ProcessTraceMode =
        PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
    log_file.Anonymous2.EventRecordCallback = Some(count_transfer);
    // SAFETY: the context stays alive until this thread is joined.
    unsafe {
        let trace = OpenTraceW(&raw mut log_file);
        let _ = ProcessTrace(&[trace], None, None);
        let _ = CloseTrace(trace);
    }
}

unsafe extern "system" fn count_transfer(event: *mut EVENT_RECORD) {
    // SAFETY: Windows passes a valid event, and the context set in `read_events`.
    unsafe {
        let event = &*event;
        if !TRANSFER_EVENT_IDS.contains(&event.EventHeader.EventDescriptor.Id)
            || usize::from(event.UserDataLength) < size_of::<[u32; 2]>()
        {
            return;
        }
        let [process_id, byte_count] = event.UserData.cast::<[u32; 2]>().read_unaligned();
        let bytes_by_process = &*event.UserContext.cast::<BytesByProcess>();
        if let Ok(mut bytes_by_process) = bytes_by_process.lock() {
            *bytes_by_process.entry(process_id).or_default() += u64::from(byte_count);
        }
    }
}
