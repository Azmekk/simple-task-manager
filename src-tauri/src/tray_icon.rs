use std::sync::Arc;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::app_state::AppState;
use crate::main_window;

const OPEN_ID: &str = "open";
const QUIT_ID: &str = "quit";

/// Shows that STM is running. A click opens the window, and the menu can quit STM.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN_ID, "Open", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    let mut tray_icon = TrayIconBuilder::new()
        .tooltip("Simple Task Manager")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN_ID => main_window::open(app),
            QUIT_ID => app.state::<Arc<AppState>>().quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray_icon, event| {
            if is_left_click(&event) {
                main_window::open(tray_icon.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray_icon = tray_icon.icon(icon.clone());
    }
    tray_icon.build(app)?;
    Ok(())
}

fn is_left_click(event: &TrayIconEvent) -> bool {
    matches!(
        event,
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
    )
}
