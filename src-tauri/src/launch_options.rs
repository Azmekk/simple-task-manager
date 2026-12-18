pub const BACKGROUND_ARGUMENT: &str = "--background";
pub const REPLACE_ARGUMENT: &str = "--replace";
pub const REGISTER_ARGUMENT: &str = "--always-administrator";
pub const TASK_ARGUMENT: &str = "--started-by-task";

#[derive(Debug, Default, PartialEq)]
pub struct LaunchOptions {
    pub starts_in_background: bool,
    pub registers_administrator_task: bool,
    pub was_started_by_task: bool,
    /// The running copy that must close before this one starts.
    pub replaces_process: Option<u32>,
}

impl LaunchOptions {
    pub fn from_arguments(arguments: impl Iterator<Item = String>) -> Self {
        let mut options = Self::default();
        let mut arguments = arguments.peekable();
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                BACKGROUND_ARGUMENT => options.starts_in_background = true,
                REGISTER_ARGUMENT => options.registers_administrator_task = true,
                TASK_ARGUMENT => options.was_started_by_task = true,
                REPLACE_ARGUMENT => {
                    options.replaces_process = arguments.peek().and_then(|id| id.parse().ok());
                }
                _ => {}
            }
        }
        options
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> LaunchOptions {
        LaunchOptions::from_arguments(arguments.iter().map(ToString::to_string))
    }

    #[test]
    fn opens_the_window_by_default() {
        assert_eq!(parse(&["stm.exe"]), LaunchOptions::default());
    }

    #[test]
    fn reads_every_argument() {
        let options = parse(&[
            "stm.exe",
            "--always-administrator",
            "--started-by-task",
            "--replace",
            "42",
            "--background",
        ]);

        assert!(options.registers_administrator_task);
        assert!(options.was_started_by_task);

        assert!(options.starts_in_background);
        assert_eq!(options.replaces_process, Some(42));
    }
}
