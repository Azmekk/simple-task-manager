use std::ffi::c_void;

use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::UNICODE_STRING;
use windows::Win32::Storage::FileSystem::QueryDosDeviceW;
use windows::core::{HSTRING, PWSTR};

use crate::windows_api::wide_text::text_from_buffer;

const SYSTEM_PROCESS_ID_INFORMATION_CLASS: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(88);
const LONGEST_PATH: usize = 1024;

#[repr(C)]
struct ProcessIdInformation {
    process_id: usize,
    image_name: UNICODE_STRING,
}

/// Reads the path of any process, also ones this user may not open.
pub fn read_executable_path(process_id: u32) -> Option<String> {
    let mut buffer = [0_u16; LONGEST_PATH];
    let mut information = ProcessIdInformation {
        process_id: process_id as usize,
        image_name: UNICODE_STRING {
            Length: 0,
            MaximumLength: size_of_val(&buffer) as u16,
            Buffer: PWSTR(buffer.as_mut_ptr()),
        },
    };
    // SAFETY: the struct and the buffer it points to are live, and their sizes are correct.
    let status = unsafe {
        NtQuerySystemInformation(
            SYSTEM_PROCESS_ID_INFORMATION_CLASS,
            (&raw mut information).cast::<c_void>(),
            size_of::<ProcessIdInformation>() as u32,
            std::ptr::null_mut(),
        )
    };
    if status.is_err() {
        return None;
    }
    let character_count = usize::from(information.image_name.Length) / size_of::<u16>();
    let device_path = String::from_utf16_lossy(&buffer[..character_count]);
    use_drive_letter(&device_path)
}

/// Turns `\Device\HarddiskVolume3\App\app.exe` into `C:\App\app.exe`.
fn use_drive_letter(device_path: &str) -> Option<String> {
    ('A'..='Z').find_map(|letter| {
        let drive = format!("{letter}:");
        let path_on_drive = device_path.strip_prefix(&device_name(&drive)?)?;
        path_on_drive
            .starts_with('\\')
            .then(|| format!("{drive}{path_on_drive}"))
    })
}

fn device_name(drive: &str) -> Option<String> {
    let mut buffer = [0_u16; LONGEST_PATH];
    // SAFETY: the buffer is passed with its own length.
    let length = unsafe { QueryDosDeviceW(&HSTRING::from(drive), Some(&mut buffer)) };
    (length > 0).then(|| text_from_buffer(&buffer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_path_of_this_test() {
        let path = read_executable_path(std::process::id()).unwrap();
        let expected = std::env::current_exe().unwrap();

        assert!(path.eq_ignore_ascii_case(&expected.to_string_lossy()));
    }

    #[test]
    fn returns_nothing_for_the_system_process() {
        assert!(read_executable_path(4).is_none());
    }
}
