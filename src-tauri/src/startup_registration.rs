use windows_registry::CURRENT_USER;

use crate::launch_options::BACKGROUND_ARGUMENT;

const RUN_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "SimpleTaskManager";

pub fn is_registered() -> bool {
    CURRENT_USER
        .open(RUN_PATH)
        .and_then(|run_key| run_key.get_string(VALUE_NAME))
        .is_ok()
}

pub fn set_registered(should_start: bool) -> Result<(), Box<dyn std::error::Error>> {
    let run_key = CURRENT_USER.create(RUN_PATH)?;
    if should_start {
        let executable = std::env::current_exe()?;
        let command = format!("\"{}\" {BACKGROUND_ARGUMENT}", executable.display());
        run_key.set_string(VALUE_NAME, command)?;
    } else if is_registered() {
        run_key.remove_value(VALUE_NAME)?;
    }
    Ok(())
}
