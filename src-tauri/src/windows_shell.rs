use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW, SW_SHOWNORMAL};
use windows::core::{HSTRING, w};
use windows_registry::CURRENT_USER;

use crate::launch_options::REPLACE_ARGUMENT;

const CLOSE_TIMEOUT_MILLISECONDS: u32 = 5_000;
/// ShellExecute reports failure with values up to 32.
const LARGEST_SHELL_ERROR: isize = 32;
const THEME_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

pub fn open_windows_task_manager() -> Result<(), String> {
    start_program("open", "taskmgr.exe", "")
        .then_some(())
        .ok_or_else(|| "Windows Task Manager did not open.".to_owned())
}

/// Goes through Explorer, so the browser doesn't start as administrator.
pub fn open_in_browser(address: &str) -> Result<(), String> {
    start_program("open", "explorer.exe", address)
        .then_some(())
        .ok_or_else(|| "Your browser did not open.".to_owned())
}

/// Starts an administrator copy that takes over once this one closes.
pub fn start_administrator_copy(extra_argument: &str) -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let arguments = format!("{extra_argument} {REPLACE_ARGUMENT} {}", std::process::id());
    start_program("runas", &executable.to_string_lossy(), &arguments)
        .then_some(())
        .ok_or_else(|| "Windows did not grant administrator rights.".to_owned())
}

fn start_program(action: &str, program: &str, arguments: &str) -> bool {
    // SAFETY: every string outlives the call.
    let result = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from(action),
            &HSTRING::from(program),
            &HSTRING::from(arguments),
            None,
            SW_SHOWNORMAL,
        )
    };
    result.0 as isize > LARGEST_SHELL_ERROR
}

pub fn wait_until_closed(process_id: u32) {
    // SAFETY: the handle is closed right after the wait.
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, process_id) {
            WaitForSingleObject(process, CLOSE_TIMEOUT_MILLISECONDS);
            let _ = CloseHandle(process);
        }
    }
}

pub fn is_administrator() -> bool {
    let mut token = HANDLE::default();
    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned_bytes = 0;
    // SAFETY: the pointer and size describe the same live struct, and the token is closed.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token).is_err() {
            return false;
        }
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &raw mut returned_bytes,
        );
        let _ = CloseHandle(token);
        result.is_ok() && elevation.TokenIsElevated != 0
    }
}

/// These variables can point WebView2 at another program, and any app can set them.
/// Call this before starting other threads.
pub fn ignore_webview_overrides() {
    let overrides: Vec<_> = std::env::vars_os()
        .map(|(name, _)| name)
        .filter(|name| {
            name.to_string_lossy()
                .to_uppercase()
                .starts_with("WEBVIEW2_")
        })
        .collect();
    for name in overrides {
        // SAFETY: no other thread is running yet.
        unsafe { std::env::remove_var(name) };
    }
}

pub fn is_windows_dark() -> bool {
    CURRENT_USER
        .open(THEME_PATH)
        .and_then(|theme_key| theme_key.get_u32("AppsUseLightTheme"))
        .is_ok_and(|uses_light_theme| uses_light_theme == 0)
}

pub fn show_error(message: &str) {
    // SAFETY: both strings outlive the call.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(message),
            w!("Simple Task Manager"),
            MB_ICONERROR,
        );
    }
}
