use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
};

const HARDWARE_INTERFACE_FLAG: u8 = 1;
const FILTER_INTERFACE_FLAG: u8 = 1 << 1;

/// Bytes sent and received by physical adapters since Windows started.
pub fn read_network_bytes() -> u64 {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: on success Windows allocates the table, which is freed below.
    unsafe {
        if GetIfTable2(&raw mut table).is_err() || table.is_null() {
            return 0;
        }
        let first_adapter = (&raw const (*table).Table).cast::<MIB_IF_ROW2>();
        let adapters = std::slice::from_raw_parts(first_adapter, (*table).NumEntries as usize);
        let total_bytes = adapters
            .iter()
            .filter(|adapter| is_physical(adapter))
            .map(|adapter| adapter.InOctets + adapter.OutOctets)
            .sum();
        FreeMibTable(table.cast());
        total_bytes
    }
}

/// Filter interfaces repeat the traffic of the adapter below them.
fn is_physical(adapter: &MIB_IF_ROW2) -> bool {
    let flags = adapter.InterfaceAndOperStatusFlags._bitfield;
    flags & HARDWARE_INTERFACE_FLAG != 0 && flags & FILTER_INTERFACE_FLAG == 0
}
