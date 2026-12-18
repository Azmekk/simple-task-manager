#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod administrator_task;
mod app_state;
mod background_sampler;
mod commands;
mod launch_options;
mod main_window;
mod opening_priority;
mod recording;
mod settings;
mod shortcut_hook;
mod startup_registration;
mod tray_icon;
mod windows_shell;

use std::sync::Arc;

use tauri::{AppHandle, Manager, RunEvent};

use crate::app_state::AppState;
use crate::launch_options::LaunchOptions;

fn main() {
    let launch_options = LaunchOptions::from_arguments(std::env::args());
    if let Some(process_id) = launch_options.replaces_process {
        windows_shell::wait_until_closed(process_id);
    }
    if windows_shell::is_administrator() {
        windows_shell::ignore_webview_overrides();
        if launch_options.registers_administrator_task {
            register_administrator_task();
        }
    } else if was_handed_to_administrator_task(&launch_options) {
        return;
    }

    if let Err(error) = system_monitor::raise_priority(std::process::id()) {
        eprintln!("Running at normal priority: {error}");
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            |app, _arguments, _folder| main_window::open(app),
        ))
        .setup(move |app| {
            start_background_work(app.handle())?;
            if !launch_options.starts_in_background {
                main_window::open(app.handle());
            }
            Ok(())
        })
        .invoke_handler(commands::handler())
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(handle_run_event),
        Err(error) => windows_shell::show_error(&format!("STM could not start: {error}")),
    }
}

fn register_administrator_task() {
    if let Err(error) = administrator_task::register() {
        windows_shell::show_error(&format!(
            "STM could not be set to always run as administrator: {error}"
        ));
    }
}

/// Continues at normal rights when the task is missing or can't start.
fn was_handed_to_administrator_task(launch_options: &LaunchOptions) -> bool {
    !launch_options.was_started_by_task
        && administrator_task::is_available()
        && administrator_task::is_registered()
        && administrator_task::start(launch_options.starts_in_background).is_ok()
}

fn start_background_work(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(AppState::load(app)?);
    app.manage(Arc::clone(&state));

    shortcut_hook::set_enabled(state.settings().is_shortcut_enabled);
    let app_for_shortcut = app.clone();
    shortcut_hook::listen(move || main_window::open(&app_for_shortcut));
    background_sampler::start(state);
    tray_icon::show(app)?;
    Ok(())
}

/// Closing the window keeps STM in the background while it still has something to do.
fn handle_run_event(app: &AppHandle, event: RunEvent) {
    if let RunEvent::ExitRequested {
        code: None, api, ..
    } = event
    {
        let state = app.state::<Arc<AppState>>();
        if state.settings().is_shortcut_enabled || state.is_recording() {
            api.prevent_exit();
        }
    }
}
