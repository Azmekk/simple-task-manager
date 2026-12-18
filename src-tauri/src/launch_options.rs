pub const BACKGROUND_ARGUMENT: &str = "--background";
pub const REPLACE_ARGUMENT: &str = "--replace";

#[derive(Debug, Default, PartialEq)]
pub struct LaunchOptions {
    pub starts_in_background: bool,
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
    fn reads_both_arguments() {
        let options = parse(&["stm.exe", "--replace", "42", "--background"]);

        assert!(options.starts_in_background);
        assert_eq!(options.replaces_process, Some(42));
    }
}
