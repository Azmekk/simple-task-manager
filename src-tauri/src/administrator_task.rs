use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::System::TaskScheduler::{
    ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE, TASK_CREATION, TASK_LOGON_INTERACTIVE_TOKEN,
    TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::core::{BSTR, Error, Result};

use crate::launch_options::{BACKGROUND_ARGUMENT, TASK_ARGUMENT};

/// The uninstaller deletes the task by this name.
const TASK_NAME: &str = "Simple Task Manager";

/// Other programs can't replace files in Program Files, so only a copy there may start as
/// administrator without asking.
pub fn is_available() -> bool {
    match (std::env::current_exe(), program_files_folder()) {
        (Ok(executable), Ok(program_files)) => executable.starts_with(program_files),
        _ => false,
    }
}

/// True when the task starts this copy of STM.
pub fn is_registered() -> bool {
    let Ok(executable) = std::env::current_exe() else {
        return false;
    };
    with_task_folder(move |folder| {
        // SAFETY: plain COM calls on a live interface.
        let definition = unsafe { folder.GetTask(&BSTR::from(TASK_NAME))?.Xml()? };
        Ok(String::from_utf16_lossy(&definition).contains(&executable_element(&executable)))
    })
    .unwrap_or(false)
}

/// Needs administrator rights.
pub fn register() -> Result<()> {
    let executable = std::env::current_exe()?;
    with_task_folder(move |folder| save_task(folder, &executable, TASK_CREATE_OR_UPDATE))
}

/// Needs administrator rights.
pub fn unregister() -> Result<()> {
    with_task_folder(|folder| {
        // SAFETY: plain COM call on a live interface.
        unsafe { folder.DeleteTask(&BSTR::from(TASK_NAME), 0) }
    })
}

/// Starts STM as administrator without a prompt.
pub fn start(starts_in_background: bool) -> Result<()> {
    with_task_folder(move |folder| {
        let argument = if starts_in_background {
            BACKGROUND_ARGUMENT
        } else {
            ""
        };
        // SAFETY: plain COM calls on a live interface.
        unsafe {
            folder
                .GetTask(&BSTR::from(TASK_NAME))?
                .Run(&VARIANT::from(BSTR::from(argument)))?;
        }
        Ok(())
    })
}

fn save_task(folder: &ITaskFolder, executable: &Path, mode: TASK_CREATION) -> Result<()> {
    let nobody = VARIANT::default();
    // SAFETY: every argument outlives the call. Empty values select the current user.
    unsafe {
        folder.RegisterTask(
            &BSTR::from(TASK_NAME),
            &BSTR::from(task_definition(executable)),
            mode.0,
            &nobody,
            &nobody,
            TASK_LOGON_INTERACTIVE_TOKEN,
            &nobody,
        )?;
    }
    Ok(())
}

/// `$(Arg0)` is replaced by the argument given when the task starts.
fn task_definition(executable: &Path) -> String {
    let command = executable_element(executable);
    format!(
        r#"<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Starts Simple Task Manager as administrator.</Description>
  </RegistrationInfo>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      {command}
      <Arguments>{TASK_ARGUMENT} $(Arg0)</Arguments>
    </Exec>
  </Actions>
</Task>"#
    )
}

fn executable_element(executable: &Path) -> String {
    let path = executable
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;");
    format!("<Command>{path}</Command>")
}

fn program_files_folder() -> Result<PathBuf> {
    // SAFETY: Windows allocates the path, which is copied before it is freed.
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, None)?;
        let folder = String::from_utf16_lossy(path.as_wide());
        CoTaskMemFree(Some(path.0.cast_const().cast()));
        Ok(PathBuf::from(folder))
    }
}

/// Uses its own thread, because the main thread needs another COM mode for the window.
fn with_task_folder<Output: Send + 'static>(
    action: impl FnOnce(&ITaskFolder) -> Result<Output> + Send + 'static,
) -> Result<Output> {
    std::thread::spawn(move || {
        // SAFETY: COM is started on this thread and stopped after the last interface is released.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            let output = open_task_folder().and_then(|folder| action(&folder));
            CoUninitialize();
            output
        }
    })
    .join()
    .unwrap_or_else(|_| Err(Error::empty()))
}

fn open_task_folder() -> Result<ITaskFolder> {
    let current = VARIANT::default();
    // SAFETY: COM runs on this thread. Empty values select this PC and the current user.
    unsafe {
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&current, &current, &current, &current)?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::System::TaskScheduler::TASK_VALIDATE_ONLY;

    use super::*;

    #[test]
    fn windows_accepts_the_task_definition() {
        let executable = Path::new(r"C:\Program Files\Cats & Dogs\SimpleTaskManager.exe");

        // Checking without saving returns no task, which arrives as an error with a success code.
        let error = with_task_folder(|folder| save_task(folder, executable, TASK_VALIDATE_ONLY))
            .unwrap_err();

        assert!(error.code().is_ok(), "{error}");
    }

    #[test]
    fn is_not_available_outside_program_files() {
        assert!(!is_available());
    }
}
