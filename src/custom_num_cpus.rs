use std::thread;

/// Get the number of logical CPUs available.
///
/// This is a best-effort approximation using `std::thread::available_parallelism`.
/// Falls back to 1 if unavailable.
pub fn get() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}
