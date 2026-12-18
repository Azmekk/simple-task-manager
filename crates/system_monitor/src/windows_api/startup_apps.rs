use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

const RUN_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_PATH_32_BIT: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
const STARTUP_FOLDER: &str = r"Microsoft\Windows\Start Menu\Programs\Startup";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupApp {
    pub name: String,
    pub command: String,
    pub is_enabled: bool,
    pub runs_for_all_users: bool,
}

struct StartupScope {
    registry_root: &'static Key,
    folder_variable: &'static str,
    runs_for_all_users: bool,
}

pub fn list_startup_apps() -> Vec<StartupApp> {
    let current_user = StartupScope {
        registry_root: CURRENT_USER,
        folder_variable: "APPDATA",
        runs_for_all_users: false,
    };
    let all_users = StartupScope {
        registry_root: LOCAL_MACHINE,
        folder_variable: "PROGRAMDATA",
        runs_for_all_users: true,
    };
    let mut startup_apps: Vec<StartupApp> = [current_user, all_users]
        .iter()
        .flat_map(startup_apps_in_scope)
        .collect();
    startup_apps.sort_by_key(|startup_app| startup_app.name.to_lowercase());
    startup_apps
}

fn startup_apps_in_scope(scope: &StartupScope) -> Vec<StartupApp> {
    let mut startup_apps = registry_entries(scope, RUN_PATH, "Run");
    if scope.runs_for_all_users {
        startup_apps.extend(registry_entries(scope, RUN_PATH_32_BIT, "Run32"));
    }
    startup_apps.extend(folder_entries(scope));
    startup_apps
}

fn registry_entries(scope: &StartupScope, run_path: &str, approved_name: &str) -> Vec<StartupApp> {
    let Ok(run_key) = scope.registry_root.open(run_path) else {
        return Vec::new();
    };
    let Ok(values) = run_key.values() else {
        return Vec::new();
    };
    let enabled_by_name = read_enabled_choices(scope, approved_name);
    values
        .filter_map(|(name, value)| {
            Some(StartupApp {
                command: String::try_from(value).ok()?,
                is_enabled: enabled_by_name.get(&name).copied().unwrap_or(true),
                runs_for_all_users: scope.runs_for_all_users,
                name,
            })
        })
        .collect()
}

fn folder_entries(scope: &StartupScope) -> Vec<StartupApp> {
    let Some(base_folder) = std::env::var_os(scope.folder_variable) else {
        return Vec::new();
    };
    let Ok(files) = std::fs::read_dir(PathBuf::from(base_folder).join(STARTUP_FOLDER)) else {
        return Vec::new();
    };
    let enabled_by_name = read_enabled_choices(scope, "StartupFolder");
    files
        .flatten()
        .map(|file| (file.file_name().to_string_lossy().into_owned(), file.path()))
        .filter(|(file_name, _)| !file_name.eq_ignore_ascii_case("desktop.ini"))
        .map(|(file_name, path)| StartupApp {
            name: path.file_stem().map_or_else(
                || file_name.clone(),
                |stem| stem.to_string_lossy().into_owned(),
            ),
            command: path.to_string_lossy().into_owned(),
            is_enabled: enabled_by_name.get(&file_name).copied().unwrap_or(true),
            runs_for_all_users: scope.runs_for_all_users,
        })
        .collect()
}

/// Windows stores the on/off switch apart from the entry itself.
fn read_enabled_choices(scope: &StartupScope, approved_name: &str) -> HashMap<String, bool> {
    let approved_path = format!(r"{APPROVED_PATH}\{approved_name}");
    let Ok(approved_key) = scope.registry_root.open(approved_path) else {
        return HashMap::new();
    };
    let Ok(values) = approved_key.values() else {
        return HashMap::new();
    };
    values
        .filter_map(|(name, value)| Some((name, is_enabled(*value.first()?))))
        .collect()
}

/// An odd first byte means the user turned the app off.
fn is_enabled(first_byte: u8) -> bool {
    first_byte.is_multiple_of(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_windows_startup_switch() {
        assert!(is_enabled(0x02));
        assert!(is_enabled(0x06));
        assert!(!is_enabled(0x03));
    }
}
