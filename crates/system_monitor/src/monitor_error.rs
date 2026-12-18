use thiserror::Error;

#[derive(Debug, Error)]
pub enum MonitorError {
    #[error("Windows refused the request: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("Windows needs this process to run, so it can't be ended.")]
    CriticalProcess,
    #[error("This process has already closed.")]
    ProcessAlreadyClosed,
    #[error("This app has no icon.")]
    IconUnavailable,
}
