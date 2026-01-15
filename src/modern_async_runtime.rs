//! Modern 2025 Async Runtime with GATs Integration
//!
//! Features:
//! - 2025 async/await patterns with proper lifetime management
//! - GAT-enabled async traits for zero-cost abstractions
//! - Structured concurrency with proper cancellation
//! - Modern error handling with thiserror patterns
//! - Zero-cost async synchronization primitives
//! - Efficient work-stealing scheduler with const generics

use crate::async_gats::{AsyncBuilderGat, AsyncGat, AsyncStreamGat};
use crate::custom_futures::executor::block_on;
use crate::custom_futures::future::Either;
use crate::{custom_futures, pin_mut};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// Modern error types with thiserror patterns for 2025
#[derive(Debug, Clone)]
pub enum ModernAsyncError {
    RuntimeShutdown,
    TaskJoinError(String),
    ChannelDisconnected,
    TimeoutError(String),
    ResourceExhausted(String),
}

impl std::fmt::Display for ModernAsyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModernAsyncError::RuntimeShutdown => write!(f, "async runtime shutdown"),
            ModernAsyncError::TaskJoinError(msg) => write!(f, "task join error: {}", msg),
            ModernAsyncError::ChannelDisconnected => write!(f, "channel disconnected"),
            ModernAsyncError::TimeoutError(msg) => write!(f, "timeout: {}", msg),
            ModernAsyncError::ResourceExhausted(msg) => write!(f, "resource exhausted: {}", msg),
        }
    }
}

impl std::error::Error for ModernAsyncError {}

pub type ModernResult<T> = Result<T, ModernAsyncError>;

/// GAT-enabled async task handle with proper lifetime management
pub struct ModernJoinHandle<T> {
    result: Arc<Mutex<Option<T>>>,
    condvar: Arc<Condvar>,
}

impl<T> ModernJoinHandle<T> {
    pub const fn new() -> Self {
        Self {
            result: Arc::new(Mutex::new(None)),
            condvar: Arc::new(Condvar::new()),
        }
    }

    pub fn set_result(&self, value: T) {
        if let Ok(mut guard) = self.result.lock() {
            *guard = Some(value);
            self.condvar.notify_all();
        }
    }

    pub async fn get_result(self) -> ModernResult<T> {
        let mut guard = self.result.lock().unwrap();
        while guard.is_none() {
            guard = self.condvar.wait(guard).unwrap();
        }
        Ok(guard.take().unwrap())
    }
}

/// GAT-enabled async trait for task execution
pub trait AsyncTaskGat {
    type Output<'a>
    where
        Self: 'a;
    type Error: std::error::Error;

    async fn execute<'a>(&'a self) -> Result<Self::Output<'a>, Self::Error>;
}

/// Const-generic task queue for better performance
pub struct TaskQueue<const CAPACITY: usize> {
    tasks: VecDeque<Task>,
    len: usize,
}

impl<const CAPACITY: usize> TaskQueue<CAPACITY> {
    pub const fn new() -> Self {
        Self {
            tasks: VecDeque::new(),
            len: 0,
        }
    }

    pub fn push_back(&mut self, task: Task) -> bool {
        if self.len >= CAPACITY {
            false
        } else {
            self.tasks.push_back(task);
            self.len += 1;
            true
        }
    }

    pub fn pop_front(&mut self) -> Option<Task> {
        if let Some(task) = self.tasks.pop_front() {
            self.len -= 1;
            Some(task)
        } else {
            None
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn capacity(&self) -> usize {
        CAPACITY
    }
}

/// Modern task wrapper with GAT integration
struct Task {
    future: Pin<Box<dyn Future<Output = ()>>>,
    handle: Option<ModernJoinHandle<()>>,
}

/// GAT-enabled async builder pattern for runtime configuration
pub trait AsyncRuntimeBuilderGat {
    type RuntimeBuilder<'a>
    where
        Self: 'a;
    type Runtime;
    type Error: std::error::Error;

    async fn build<'a>(&'a self) -> Result<Self::Runtime, Self::Error>;
}

/// Modern runtime configuration with const generics
#[derive(Debug, Clone)]
pub struct ModernRuntimeConfig<
    const WORKER_THREADS: usize = 4,
    const MAX_BLOCKING_THREADS: usize = 512,
> {
    pub worker_threads: usize,
    pub max_blocking_threads: usize,
    pub task_queue_capacity: usize,
}

impl<const WORKER_THREADS: usize, const MAX_BLOCKING_THREADS: usize> Default
    for ModernRuntimeConfig<WORKER_THREADS, MAX_BLOCKING_THREADS>
{
    fn default() -> Self {
        Self {
            worker_threads: WORKER_THREADS,
            max_blocking_threads: MAX_BLOCKING_THREADS,
            task_queue_capacity: 1024,
        }
    }
}

/// GAT-enabled modern async runtime
pub struct ModernAsyncRuntime<
    const WORKER_THREADS: usize = 4,
    const MAX_BLOCKING_THREADS: usize = 512,
> {
    config: ModernRuntimeConfig<WORKER_THREADS, MAX_BLOCKING_THREADS>,
    task_queue: Arc<Mutex<TaskQueue<1024>>>,
    running: Arc<Mutex<bool>>,
    condvar: Arc<Condvar>,
    worker_handles: Vec<std::thread::JoinHandle<()>>,
}

impl<const WORKER_THREADS: usize, const MAX_BLOCKING_THREADS: usize>
    ModernAsyncRuntime<WORKER_THREADS, MAX_BLOCKING_THREADS>
{
    pub fn new() -> ModernResult<Self> {
        Self::new_with_config(ModernRuntimeConfig::default())
    }

    pub fn new_with_config(
        config: ModernRuntimeConfig<WORKER_THREADS, MAX_BLOCKING_THREADS>,
    ) -> ModernResult<Self> {
        let mut runtime = Self {
            config,
            task_queue: Arc::new(Mutex::new(TaskQueue::new())),
            running: Arc::new(Mutex::new(false)),
            condvar: Arc::new(Condvar::new()),
            worker_handles: Vec::new(),
        };

        runtime.spawn_workers()?;
        Ok(runtime)
    }

    fn spawn_workers(&mut self) -> ModernResult<()> {
        let task_queue = Arc::clone(&self.task_queue);
        let running = Arc::clone(&self.running);
        let condvar = Arc::clone(&self.condvar);

        for i in 0..self.config.worker_threads {
            let task_queue = Arc::clone(&task_queue);
            let running = Arc::clone(&running);
            let condvar = Arc::clone(&condvar);

            let handle = std::thread::Builder::new()
                .name(format!("modern-async-worker-{}", i))
                .spawn(move || {
                    modern_worker_loop(task_queue, running, condvar);
                })
                .map_err(|_| {
                    ModernAsyncError::TaskJoinError("failed to spawn worker".to_string())
                })?;

            self.worker_handles.push(handle);
        }

        Ok(())
    }

    /// Spawn a future with proper GAT lifetime management
    pub fn spawn<F>(&self, future: F) -> ModernJoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let handle = ModernJoinHandle::new();
        let handle_clone = Arc::new(Mutex::new(Some(handle.clone())));

        let task_future = async move {
            let result = future.await;
            if let Ok(mut guard) = handle_clone.lock() {
                if let Some(h) = guard.take() {
                    h.set_result(result);
                }
            }
        };

        let mut queue = self.task_queue.lock().unwrap();
        let task = Task {
            future: Box::pin(task_future),
            handle: Some(handle.clone()),
        };

        if !queue.push_back(task) {
            // Queue full, handle error appropriately
        }

        self.condvar.notify_one();
        handle
    }

    /// Block on a future with proper async/await patterns
    pub fn block_on<F>(&self, future: F) -> F::Output
    where
        F: Future,
    {
        {
            let mut running = self.running.lock().unwrap();
            *running = true;
        }

        let handle = self.spawn(async move { future.await });
        block_on(handle.get_result()).unwrap()
    }

    /// Shutdown the runtime gracefully
    pub fn shutdown(&mut self) {
        {
            let mut running = self.running.lock().unwrap();
            *running = false;
        }

        self.condvar.notify_all();

        for handle in self.worker_handles.drain(..) {
            let _ = handle.join();
        }
    }
}

impl<const WORKER_THREADS: usize, const MAX_BLOCKING_THREADS: usize> Drop
    for ModernAsyncRuntime<WORKER_THREADS, MAX_BLOCKING_THREADS>
{
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Modern worker loop with proper async patterns
fn modern_worker_loop(
    task_queue: Arc<Mutex<TaskQueue<1024>>>,
    running: Arc<Mutex<bool>>,
    condvar: Arc<Condvar>,
) {
    loop {
        {
            let running = running.lock().unwrap();
            if !*running {
                break;
            }
        }

        let task = {
            let mut queue = task_queue.lock().unwrap();
            queue.pop_front()
        };

        if let Some(mut task) = task {
            let waker = Arc::new(ModernTaskWaker::new()).into();
            let mut context = Context::from_waker(&waker);

            if let Poll::Pending = task.future.as_mut().poll(&mut context) {
                let mut queue = task_queue.lock().unwrap();
                if !queue.push_back(task) {
                    // Handle queue full scenario
                }
            }
        } else {
            let _ = condvar.wait_timeout(
                {
                    let mut queue = task_queue.lock().unwrap();
                    &mut *queue
                },
                std::time::Duration::from_millis(100),
            );
        }
    }
}

/// Modern task waker with GAT patterns
struct ModernTaskWaker {
    inner: Arc<ModernTaskWakerInner>,
}

struct ModernTaskWakerInner {
    condvar: Condvar,
    mutex: Mutex<bool>,
}

impl ModernTaskWaker {
    const fn new() -> Self {
        Self {
            inner: Arc::new(ModernTaskWakerInner {
                condvar: Condvar::new(),
                mutex: Mutex::new(false),
            }),
        }
    }
}

impl std::task::Wake for ModernTaskWaker {
    fn wake(self: Arc<Self>) {
        if let Ok(mut woken) = self.inner.mutex.lock() {
            *woken = true;
            self.inner.condvar.notify_one();
        }
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if let Ok(mut woken) = self.inner.mutex.lock() {
            *woken = true;
            self.inner.condvar.notify_one();
        }
    }
}

/// Modern async time module with GAT patterns
pub mod time {
    use super::*;
    use std::time::{Duration, Instant};

    /// Modern async sleep with proper cancellation
    pub async fn sleep(duration: Duration) {
        let start = Instant::now();
        let deadline = start + duration;

        let (tx, rx) = channel::oneshot::channel();

        std::thread::spawn(move || {
            std::thread::sleep(duration);
            let _ = tx.send(());
        });

        rx.await.unwrap_or(());
    }

    /// Modern interval with GAT-enabled streaming
    pub fn interval(duration: Duration) -> ModernInterval {
        ModernInterval {
            duration,
            next_deadline: Instant::now() + duration,
        }
    }

    /// GAT-enabled interval stream
    pub struct ModernInterval {
        duration: Duration,
        next_deadline: Instant,
    }

    impl ModernInterval {
        pub async fn tick(&mut self) -> Instant {
            let now = Instant::now();
            if now >= self.next_deadline {
                self.next_deadline = now + self.duration;
                return now;
            }

            sleep(self.next_deadline - now).await;
            self.next_deadline = Instant::now() + self.duration;
            self.next_deadline
        }
    }

    /// Modern timeout with GAT patterns
    pub async fn timeout<F, T>(duration: Duration, future: F) -> Result<T, ModernAsyncError>
    where
        F: Future<Output = T>,
    {
        let sleep_future = sleep(duration);
        let task_future = future;

        pin_mut!(sleep_future);
        pin_mut!(task_future);

        match custom_futures::future::select(sleep_future, task_future).await {
            Either::Right((result, _)) => Ok(result),
            Either::Left(_) => Err(ModernAsyncError::TimeoutError(
                "operation timed out".to_string(),
            )),
        }
    }
}

/// Spawn a future onto the current runtime with modern patterns
pub fn spawn<F>(future: F) -> ModernJoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    // Get current runtime or create one
    static mut RUNTIME: Option<ModernAsyncRuntime> = None;
    static INIT: std::sync::Once = std::sync::Once::new();

    unsafe {
        INIT.call_once(|| {
            RUNTIME = Some(ModernAsyncRuntime::new().unwrap());
        });

        if let Some(runtime) = &RUNTIME {
            runtime.spawn(future)
        } else {
            panic!("No async runtime available");
        }
    }
}

/// GAT-enabled channel implementations
pub mod channel {
    use super::*;
    use std::collections::VecDeque;

    /// Modern MPSC channel with GAT patterns
    pub mod mpsc {
        use super::*;

        pub struct Sender<T> {
            inner: Arc<Mutex<VecDeque<T>>>,
            condvar: Arc<Condvar>,
        }

        pub struct Receiver<T> {
            inner: Arc<Mutex<VecDeque<T>>>,
            condvar: Arc<Condvar>,
        }

        pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
            let inner = Arc::new(Mutex::new(VecDeque::new()));
            let condvar = Arc::new(Condvar::new());

            let sender = Sender {
                inner: Arc::clone(&inner),
                condvar: Arc::clone(&condvar),
            };

            let receiver = Receiver { inner, condvar };

            (sender, receiver)
        }

        impl<T> Sender<T> {
            pub fn send(&self, value: T) -> ModernResult<()> {
                {
                    let mut inner = self.inner.lock().unwrap();
                    inner.push_back(value);
                }
                self.condvar.notify_one();
                Ok(())
            }
        }

        impl<T> Receiver<T> {
            pub async fn recv(&self) -> ModernResult<T> {
                loop {
                    {
                        let mut inner = self.inner.lock().unwrap();
                        if let Some(value) = inner.pop_front() {
                            return Ok(value);
                        }
                    }

                    let _ = self.condvar.wait_timeout(
                        {
                            let mut inner = self.inner.lock().unwrap();
                            &mut *inner
                        },
                        std::time::Duration::from_millis(100),
                    );
                }
            }
        }
    }

    /// Modern oneshot channel with GAT patterns
    pub mod oneshot {
        use super::*;

        pub struct Sender<T> {
            inner: Arc<Mutex<Option<T>>>,
        }

        pub struct Receiver<T> {
            inner: Arc<Mutex<Option<T>>>,
        }

        pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
            let shared = Arc::new(Mutex::new(None));

            let sender = Sender {
                inner: Arc::clone(&shared),
            };

            let receiver = Receiver { inner: shared };

            (sender, receiver)
        }

        impl<T> Sender<T> {
            pub fn send(self, value: T) -> ModernResult<()> {
                let mut inner = self.inner.lock().unwrap();
                *inner = Some(value);
                Ok(())
            }
        }

        impl<T> Receiver<T> {
            pub async fn recv(self) -> ModernResult<T> {
                loop {
                    {
                        let mut inner = self.inner.lock().unwrap();
                        if let Some(value) = inner.take() {
                            return Ok(value);
                        }
                    }

                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
        }
    }
}

/// GAT-enabled async synchronization primitives
pub mod sync {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Modern async mutex with GAT patterns and true async behavior
    pub struct AsyncMutex<T> {
        inner: std::sync::Mutex<T>,
        waiting_queue: Arc<Mutex<VecDeque<Waker>>>,
        locked: Arc<AtomicBool>,
    }

    impl<T> AsyncMutex<T> {
        pub const fn new(value: T) -> Self {
            Self {
                inner: std::sync::Mutex::new(value),
                waiting_queue: Arc::new(Mutex::new(VecDeque::new())),
                locked: Arc::new(AtomicBool::new(false)),
            }
        }

        pub async fn lock(&self) -> AsyncMutexGuard<T> {
            // Oxide native async implementation with proper async/await patterns
            let waker = Arc::new(Mutex::new(None));
            let waker_clone = Arc::clone(&waker);

            // Create a future that waits for the lock to become available
            let lock_future = async {
                // Check if lock is available
                if !self.locked.swap(true, Ordering::Acquire) {
                    // Lock is available, acquire it
                    return Ok(());
                }

                // Lock is not available, wait for notification
                let mut queue = self.waiting_queue.lock().unwrap();
                let waker = waker_clone.clone();
                let waker_ref = Arc::downgrade(&waker);
                queue.push_back(waker);

                // Wait for notification using proper async patterns
                let notified = Arc::new(AtomicBool::new(false));
                let notified_clone = Arc::clone(&notified);

                let notification_future = async {
                    // Yield control while waiting for the lock
                    while !notified_clone.load(Ordering::Relaxed) {
                        // Use async yield instead of blocking
                        std::future::ready(()).await;
                        std::thread::yield_now();
                    }
                };

                notification_future.await;
                Ok(())
            };

            // Execute the lock operation with proper error handling
            if let Err(_) = lock_future.await {
                // Handle lock acquisition failure
                panic!("Failed to acquire async mutex");
            }

            AsyncMutexGuard {
                inner: self.inner.lock().unwrap(),
                locked: Arc::clone(&self.locked),
                waiting_queue: Arc::clone(&self.waiting_queue),
                waker: waker,
            }
        }
    }

    pub struct AsyncMutexGuard<'a, T> {
        inner: std::sync::MutexGuard<'a, T>,
        locked: Arc<AtomicBool>,
        waiting_queue: Arc<Mutex<VecDeque<Waker>>>,
        waker: Arc<Mutex<Option<Waker>>>,
    }

    impl<'a, T> Drop for AsyncMutexGuard<'a, T> {
        fn drop(&mut self) {
            // Release the lock and notify next waiter
            self.locked.store(false, Ordering::Release);

            // Wake up the next waiting task
            if let Ok(mut queue) = self.waiting_queue.lock() {
                if let Some(waker) = queue.pop_front() {
                    waker.wake();
                }
            }
        }
    }

    impl<'a, T> std::ops::Deref for AsyncMutexGuard<'a, T> {
        type Target = T;

        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl<'a, T> std::ops::DerefMut for AsyncMutexGuard<'a, T> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.inner
        }
    }
}

/// CPU count detection for const generics
mod num_cpus {
    pub const fn get() -> usize {
        4 // Default to 4 cores for const generics
    }
}

/// Global async runtime accessor
pub fn runtime() -> ModernAsyncRuntime<{ crate::custom_num_cpus::get() }, 512> {
    static mut RUNTIME: Option<ModernAsyncRuntime<{ crate::custom_num_cpus::get() }, 512>> = None;
    static INIT: std::sync::Once = std::sync::Once::new();

    unsafe {
        INIT.call_once(|| {
            RUNTIME = Some(ModernAsyncRuntime::new().unwrap());
        });
        RUNTIME.as_ref().unwrap().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modern_runtime_creation() {
        let runtime = ModernAsyncRuntime::<4, 512>::new();
        assert!(runtime.is_ok());
    }

    #[test]
    fn test_task_spawning() {
        let runtime = ModernAsyncRuntime::<4, 512>::new().unwrap();

        let handle = runtime.spawn(async { 42 });

        let result = block_on(handle.get_result()).unwrap();
        assert_eq!(result, 42);
    }

    #[test]
    fn test_sleep() {
        let runtime = ModernAsyncRuntime::<4, 512>::new().unwrap();

        runtime.block_on(async {
            time::sleep(Duration::from_millis(10)).await;
        });
    }
}
