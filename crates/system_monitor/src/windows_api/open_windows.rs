use std::collections::HashSet;

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GetWindow, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsWindowVisible,
};
use windows::core::BOOL;

/// Ids of processes that show a titled window.
pub fn processes_with_windows() -> HashSet<u32> {
    let mut process_ids = HashSet::new();
    // SAFETY: the callback only runs during this call, while the set is alive.
    let _ = unsafe {
        EnumWindows(
            Some(add_window_owner),
            LPARAM(&raw mut process_ids as isize),
        )
    };
    process_ids
}

unsafe extern "system" fn add_window_owner(window: HWND, process_ids: LPARAM) -> BOOL {
    // SAFETY: the pointer comes from `processes_with_windows`, and the window handle from Windows.
    unsafe {
        if is_app_window(window) {
            let mut process_id = 0;
            GetWindowThreadProcessId(window, Some(&raw mut process_id));
            let process_ids = &mut *(process_ids.0 as *mut HashSet<u32>);
            process_ids.insert(process_id);
        }
    }
    true.into()
}

unsafe fn is_app_window(window: HWND) -> bool {
    // SAFETY: these calls accept any window handle, even a closed one.
    unsafe {
        IsWindowVisible(window).as_bool()
            && GetWindowTextLengthW(window) > 0
            && GetWindow(window, GW_OWNER).is_err()
    }
}
