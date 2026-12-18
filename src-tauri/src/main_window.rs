use std::sync::Arc;

use serde::Serialize;
use tauri::window::Color;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::app_state::AppState;
use crate::settings::{Settings, Theme};
use crate::{administrator_task, opening_priority, startup_registration, windows_shell};

const LABEL: &str = "main";
const NIGHT_BACKGROUND: Color = Color(18, 26, 40, 255);
const DAY_BACKGROUND: Color = Color(200, 216, 234, 255);

/// Known before the page loads, so it never flashes the wrong theme.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartupData {
    settings: Settings,
    is_administrator: bool,
    starts_with_windows: bool,
    always_administrator: bool,
    can_always_be_administrator: bool,
}

/// Shows the window, creating it when it doesn't exist. Safe to call from any thread.
pub fn open(app: &AppHandle) {
    let app = app.clone();
    // Building a window blocks until the main thread has created it.
    std::thread::spawn(move || {
        let state = Arc::clone(&app.state::<Arc<AppState>>());
        state.set_window_open(true);
        let window = match app.get_webview_window(LABEL) {
            Some(window) => Ok(window),
            None => create(&app, &state),
        };
        match window {
            Ok(window) => bring_to_front(&window),
            Err(error) => {
                state.set_window_open(false);
                eprintln!("Could not open the window: {error}");
            }
        }
    });
}

fn create(app: &AppHandle, state: &Arc<AppState>) -> tauri::Result<WebviewWindow> {
    opening_priority::raise_until_page_is_ready(Arc::clone(state));
    let settings = state.settings();
    let startup_data = StartupData {
        settings,
        is_administrator: windows_shell::is_administrator(),
        starts_with_windows: startup_registration::is_registered(),
        always_administrator: administrator_task::is_registered(),
        can_always_be_administrator: administrator_task::is_available(),
    };
    let startup_script = format!(
        "window.startupData = {};",
        serde_json::to_string(&startup_data)?
    );
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Simple Task Manager")
        .inner_size(1180.0, 780.0)
        .min_inner_size(760.0, 520.0)
        .center()
        .theme(window_theme(settings.theme))
        .background_color(background_color(settings.theme))
        .initialization_script(startup_script)
        .build()?;

    let state = Arc::clone(state);
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            state.set_window_open(false);
        }
    });
    Ok(window)
}

fn bring_to_front(window: &WebviewWindow) {
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn apply_theme(app: &AppHandle, theme: Theme) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.set_theme(window_theme(theme));
    }
}

fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

fn background_color(theme: Theme) -> Color {
    let is_dark = match theme {
        Theme::System => windows_shell::is_windows_dark(),
        Theme::Light => false,
        Theme::Dark => true,
    };
    if is_dark {
        NIGHT_BACKGROUND
    } else {
        DAY_BACKGROUND
    }
}
