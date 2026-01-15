/// Timeout wrapper for Oxide native runtime
///
/// This provides a timeout mechanism compatible with Oxide's custom async runtime.
/// Returns Ok(T) if the future completes within the duration, Err(TimeoutError) otherwise.

/// Custom TimeoutError for Oxide native runtime
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeoutError;

impl std::fmt::Display for TimeoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "operation timed out")
    }
}

impl std::error::Error for TimeoutError {}

pub async fn timeout<T>(duration: std::time::Duration, future: T) -> Result<T::Output, TimeoutError>
where
    T: std::future::Future,
{
    // Use the custom tokio runtime's timeout implementation
    crate::custom_tokio::time::timeout(duration, future)
        .await
        .map_err(|_| TimeoutError)
}
