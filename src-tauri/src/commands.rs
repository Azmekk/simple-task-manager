use std::sync::Arc;

use serde::Deserialize;
use system_monitor::{MonitorError, ProcessIdentity, ServiceEntry, StartupApp};
use tauri::ipc::{Channel, Invoke, Response};
use tauri::{AppHandle, State};

use crate::app_state::{AppState, LiveUpdate};
use crate::launch_options::REGISTER_ARGUMENT;
use crate::recording::{MonitoredApp, RecordingReport, RecordingSummary};
use crate::settings::Settings;
use crate::{administrator_task, main_window, shortcut_hook, startup_registration, windows_shell};

const LATEST_RELEASE_ADDRESS: &str =
    "https://github.com/Azmekk/simple-task-manager/releases/latest";

type SharedState<'state> = State<'state, Arc<AppState>>;
type CommandResult<Output> = Result<Output, String>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessReference {
    process_id: u32,
    started_at: String,
}

pub fn handler() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        subscribe_to_live_updates,
        end_processes,
        load_app_icon,
        list_services,
        list_startup_apps,
        start_recording,
        monitor_app,
        stop_recording,
        load_active_recording,
        list_recordings,
        load_recording,
        delete_recording,
        save_settings,
        set_start_with_windows,
        open_windows_task_manager,
        open_latest_release,
        restart_as_administrator,
        set_always_administrator,
        quit,
    ]
}

#[tauri::command]
fn subscribe_to_live_updates(state: SharedState<'_>, channel: Channel<LiveUpdate>) {
    state.subscribe(channel);
}

/// Tries every process, then reports the first real failure.
#[tauri::command(async)]
fn end_processes(processes: Vec<ProcessReference>) -> CommandResult<()> {
    let failures: Vec<MonitorError> = processes
        .iter()
        .filter_map(|process| {
            let identity = ProcessIdentity {
                process_id: process.process_id,
                started_at: process.started_at.parse().ok()?,
            };
            system_monitor::end_process(identity).err()
        })
        .filter(|error| !matches!(error, MonitorError::ProcessAlreadyClosed))
        .collect();
    failures
        .first()
        .map_or(Ok(()), |error| Err(error.to_string()))
}

#[tauri::command(async)]
fn load_app_icon(executable_path: String) -> CommandResult<Response> {
    system_monitor::load_icon_png(&executable_path)
        .map(Response::new)
        .map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn list_services() -> CommandResult<Vec<ServiceEntry>> {
    system_monitor::list_services().map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn list_startup_apps() -> Vec<StartupApp> {
    system_monitor::list_startup_apps()
}

#[tauri::command(async)]
fn start_recording(state: SharedState<'_>) {
    state.with_recorder(|recorder| recorder.start());
}

#[tauri::command(async)]
fn monitor_app(state: SharedState<'_>, app: MonitoredApp) {
    state.with_recorder(|recorder| recorder.monitor_app(app));
}

#[tauri::command(async)]
fn stop_recording(state: SharedState<'_>) -> CommandResult<Option<u64>> {
    state
        .with_recorder(|recorder| recorder.stop())
        .map_err(|error| format!("The recording could not be saved: {error}"))
}

#[tauri::command(async)]
fn load_active_recording(state: SharedState<'_>) -> Option<RecordingReport> {
    state.with_recorder(|recorder| recorder.active_report())
}

#[tauri::command(async)]
fn list_recordings(state: SharedState<'_>) -> Vec<RecordingSummary> {
    state.with_recorder(|recorder| recorder.store().list())
}

#[tauri::command(async)]
fn load_recording(state: SharedState<'_>, id: u64) -> CommandResult<RecordingReport> {
    state
        .with_recorder(|recorder| recorder.store().load_report(id))
        .map_err(|error| format!("The recording could not be opened: {error}"))
}

#[tauri::command(async)]
fn delete_recording(state: SharedState<'_>, id: u64) -> CommandResult<()> {
    state
        .with_recorder(|recorder| recorder.store().delete(id))
        .map_err(|error| format!("The recording could not be deleted: {error}"))
}

#[tauri::command(async)]
fn save_settings(app: AppHandle, state: SharedState<'_>, settings: Settings) -> CommandResult<()> {
    state
        .save_settings(settings)
        .map_err(|error| format!("The settings could not be saved: {error}"))?;
    shortcut_hook::set_enabled(settings.is_shortcut_enabled);
    main_window::apply_theme(&app, settings.theme);
    Ok(())
}

#[tauri::command(async)]
fn set_start_with_windows(should_start: bool) -> CommandResult<()> {
    startup_registration::set_registered(should_start).map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn open_latest_release() -> CommandResult<()> {
    windows_shell::open_in_browser(LATEST_RELEASE_ADDRESS)
}

#[tauri::command(async)]
fn open_windows_task_manager() -> CommandResult<()> {
    windows_shell::open_windows_task_manager()
}

#[tauri::command(async)]
fn restart_as_administrator(app: AppHandle, state: SharedState<'_>) -> CommandResult<()> {
    windows_shell::start_administrator_copy("")?;
    state.quit(&app);
    Ok(())
}

/// Turning this on asks Windows for permission once, unless STM already has it.
#[tauri::command(async)]
fn set_always_administrator(
    app: AppHandle,
    state: SharedState<'_>,
    is_enabled: bool,
) -> CommandResult<()> {
    if !is_enabled {
        return administrator_task::unregister().map_err(|error| error.to_string());
    }
    if !administrator_task::is_available() {
        return Err("Install STM for everyone to use this.".to_owned());
    }
    if windows_shell::is_administrator() {
        return administrator_task::register().map_err(|error| error.to_string());
    }
    windows_shell::start_administrator_copy(REGISTER_ARGUMENT)?;
    state.quit(&app);
    Ok(())
}

#[tauri::command(async)]
fn quit(app: AppHandle, state: SharedState<'_>) {
    state.quit(&app);
}
