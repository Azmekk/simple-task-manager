use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_ESCAPE, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, MSG, SetWindowsHookExW,
    WH_KEYBOARD_LL, WM_KEYDOWN,
};

const KEY_WAS_HANDLED: LRESULT = LRESULT(1);

static IS_ENABLED: AtomicBool = AtomicBool::new(true);
static SHORTCUT_PRESSED: OnceLock<Sender<()>> = OnceLock::new();

pub fn set_enabled(is_enabled: bool) {
    IS_ENABLED.store(is_enabled, Ordering::Relaxed);
}

/// Takes over Ctrl+Shift+Esc before Windows sees it.
pub fn listen(on_pressed: impl Fn() + Send + 'static) {
    let (sender, receiver) = channel();
    if SHORTCUT_PRESSED.set(sender).is_err() {
        return;
    }
    std::thread::spawn(move || receiver.iter().for_each(|()| on_pressed()));
    std::thread::spawn(run_hook);
}

/// Every key press on the PC passes through this thread, so it does nothing else.
fn run_hook() {
    // SAFETY: the hook procedure is static, and this thread pumps messages for as long as it lives.
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let module = GetModuleHandleW(None).ok().map(Into::into);
        if let Err(error) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(handle_key), module, 0) {
            eprintln!("Could not take over Ctrl+Shift+Esc: {error}");
            return;
        }
        let mut message = MSG::default();
        while GetMessageW(&raw mut message, None, 0, 0).as_bool() {}
    }
}

unsafe extern "system" fn handle_key(code: i32, event: WPARAM, details: LPARAM) -> LRESULT {
    // SAFETY: for HC_ACTION Windows passes a valid KBDLLHOOKSTRUCT.
    unsafe {
        let is_key_press = code == HC_ACTION as i32 && event.0 == WM_KEYDOWN as usize;
        if is_key_press && IS_ENABLED.load(Ordering::Relaxed) {
            let pressed_key = (*(details.0 as *const KBDLLHOOKSTRUCT)).vkCode;
            if pressed_key == u32::from(VK_ESCAPE.0) && are_only_ctrl_and_shift_held() {
                if let Some(sender) = SHORTCUT_PRESSED.get() {
                    let _ = sender.send(());
                }
                return KEY_WAS_HANDLED;
            }
        }
        CallNextHookEx(None, code, event, details)
    }
}

fn are_only_ctrl_and_shift_held() -> bool {
    is_held(VK_CONTROL) && is_held(VK_SHIFT) && !is_held(VK_MENU)
}

fn is_held(key: VIRTUAL_KEY) -> bool {
    // SAFETY: takes no pointers. The sign bit means the key is down.
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}
