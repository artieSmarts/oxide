//! Custom Tokio Implementation
//! Zero-dependency async runtime replacement

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc as StdArc, Mutex as StdMutex};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::time::{Duration, Instant};

// Re-export key types for easier importing
pub use std::sync::Arc;
pub use std::sync::{Mutex as TokioMutex, RwLock as TokioRwLock};

pub use crate::custom_serde::{Deserializer, Serializer};

// ============================================================================
// Task Scheduling
// ============================================================================

thread_local! {
    static TASK_QUEUE: RefCell<VecDeque<Box<dyn FnOnce() + Send>>> = RefCell::new(VecDeque::new());
    static CURRENT_WAKER: RefCell<Option<Waker>> = RefCell::new(None);
}

fn schedule_task(task: Box<dyn FnOnce() + Send>) {
    TASK_QUEUE.with(|queue| {
        queue.borrow_mut().push_back(task);
    });
}

fn run_tasks() {
    TASK_QUEUE.with(|queue| {
        let mut queue = queue.borrow_mut();
        while let Some(task) = queue.pop_front() {
            task();
        }
    });
}

// ============================================================================
// Spawn
// ============================================================================

pub fn spawn<F>(future: F)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let waker = create_null_waker();
    let mut context = Context::from_waker(&waker);

    let mut future = Box::pin(future);

    schedule_task(Box::new(move || {
        let poll = Pin::new(&mut future).poll(&mut context);
        if let Poll::Ready(_) = poll {
            // Task completed
        } else {
            // Re-schedule for later
            schedule_task(Box::new(move || {
                let waker = create_null_waker();
                let mut context = Context::from_waker(&waker);
                let _ = Pin::new(&mut future).poll(&mut context);
            }));
        }
    }));
}

fn create_null_waker() -> Waker {
    const VTABLE: RawWakerVTable = RawWakerVTable::new(
        |_| RawWaker::new(std::ptr::null(), &VTABLE), // clone
        |_| {},                                       // wake
        |_| {},                                       // wake_by_ref
        |_| {},                                       // drop
    );
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

// ============================================================================
// MPSC Channel
// ============================================================================

pub struct Sender<T> {
    inner: Arc<StdMutex<Option<VecDeque<T>>>>,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Sender {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T> Sender<T> {
    pub fn send(&self, value: T) -> Result<(), T> {
        let mut guard = self.inner.lock().unwrap();
        if let Some(queue) = guard.as_mut() {
            queue.push_back(value);
            Ok(())
        } else {
            Err(value)
        }
    }

    pub fn unbounded_send(&self, value: T) -> Result<(), T> {
        self.send(value)
    }
}

pub struct Receiver<T> {
    inner: Arc<StdMutex<Option<VecDeque<T>>>>,
}

impl<T> Receiver<T> {
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
        let mut guard = self.inner.lock().unwrap();
        if let Some(queue) = guard.as_mut() {
            if let Some(value) = queue.pop_front() {
                Ok(value)
            } else {
                Err(TryRecvError::Empty)
            }
        } else {
            Err(TryRecvError::Disconnected)
        }
    }

    pub async fn recv(&mut self) -> Option<T> {
        loop {
            if let Ok(value) = self.try_recv() {
                return Some(value);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum TryRecvError {
    Empty,
    Disconnected,
}

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let inner = Arc::new(StdMutex::new(Some(VecDeque::new())));
    let sender = Sender {
        inner: Arc::clone(&inner),
    };
    let receiver = Receiver { inner };
    (sender, receiver)
}

pub fn unbounded_channel<T>() -> (UnboundedSender<T>, UnboundedReceiver<T>) {
    let inner = Arc::new(StdMutex::new(Some(VecDeque::new())));
    let sender = UnboundedSender {
        inner: Arc::clone(&inner),
    };
    let receiver = UnboundedReceiver { inner };
    (sender, receiver)
}

#[derive(Debug)]
pub struct UnboundedSender<T> {
    inner: Arc<StdMutex<Option<VecDeque<T>>>>,
}

impl<T> Clone for UnboundedSender<T> {
    fn clone(&self) -> Self {
        UnboundedSender {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T> UnboundedSender<T> {
    pub fn send(&self, value: T) -> Result<(), TrySendError<T>> {
        let mut guard = self.inner.lock().unwrap();
        if let Some(queue) = guard.as_mut() {
            queue.push_back(value);
            Ok(())
        } else {
            Err(TrySendError::Closed(value))
        }
    }
}

#[derive(Debug)]
pub struct UnboundedReceiver<T> {
    inner: Arc<StdMutex<Option<VecDeque<T>>>>,
}

impl<T> UnboundedReceiver<T> {
    pub async fn recv(&mut self) -> Option<T> {
        loop {
            let mut guard = self.inner.lock().unwrap();
            if let Some(queue) = guard.as_mut() {
                if let Some(value) = queue.pop_front() {
                    return Some(value);
                }
            }
            drop(guard);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
        let mut guard = self.inner.lock().unwrap();
        if let Some(queue) = guard.as_mut() {
            if let Some(value) = queue.pop_front() {
                return Ok(value);
            }
        }
        Err(TryRecvError::Empty)
    }
}

#[derive(Debug)]
pub struct TrySendError<T> {
    value: T,
    _phantom: std::marker::PhantomData<()>,
}

impl<T> TrySendError<T> {
    pub fn into_inner(self) -> T {
        self.value
    }
}

impl<T> std::fmt::Display for TrySendError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "channel closed")
    }
}

impl<T> std::error::Error for TrySendError<T> {}

impl std::fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "receiving from empty channel")
    }
}

impl std::error::Error for TryRecvError {}

// ============================================================================
// Mutex
// ============================================================================

pub struct Mutex<T: Sized> {
    inner: Arc<StdMutex<T>>,
}

impl<T> Mutex<T> {
    pub fn new(value: T) -> Self {
        Mutex {
            inner: Arc::new(StdMutex::new(value)),
        }
    }

    pub async fn lock(&self) -> MutexGuard<T> {
        loop {
            if let Ok(guard) = self.inner.try_lock() {
                return MutexGuard { guard };
            }
            std::thread::sleep(Duration::from_micros(100));
        }
    }

    pub fn try_lock(&self) -> Result<MutexGuard<T>, std::sync::TryLockError<MutexGuard<T>>> {
        self.inner
            .try_lock()
            .map(|guard| MutexGuard { guard })
            .map_err(|e| std::sync::TryLockError::WouldBlock)
    }
}

impl<T> Clone for Mutex<T> {
    fn clone(&self) -> Self {
        Mutex {
            inner: Arc::clone(&self.inner),
        }
    }
}

pub struct MutexGuard<'a, T: Sized> {
    guard: std::sync::MutexGuard<'a, T>,
}

impl<'a, T> std::ops::Deref for MutexGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &*self.guard
    }
}

impl<'a, T> std::ops::DerefMut for MutexGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut *self.guard
    }
}

// ============================================================================
// RwLock
// ============================================================================

pub struct RwLock<T: Sized> {
    inner: Arc<Mutex<RwLockInner<T>>>,
}

struct RwLockInner<T> {
    value: T,
    readers: u32,
    writer: bool,
}

impl<T> RwLock<T> {
    pub fn new(value: T) -> Self {
        RwLock {
            inner: Arc::new(Mutex::new(RwLockInner {
                value,
                readers: 0,
                writer: false,
            })),
        }
    }

    pub async fn read(&self) -> RwLockReadGuard<T> {
        loop {
            let mut inner = self.inner.lock().await;
            if !inner.writer {
                inner.readers += 1;
                return RwLockReadGuard {
                    lock: Arc::clone(&self.inner),
                };
            }
            drop(inner);
            std::thread::sleep(Duration::from_micros(100));
        }
    }

    pub fn try_read(&self) -> Option<RwLockReadGuard<T>> {
        let inner = self.inner.lock().unwrap();
        if !inner.writer {
            Some(RwLockReadGuard {
                lock: Arc::clone(&self.inner),
            })
        } else {
            None
        }
    }

    pub async fn write(&self) -> RwLockWriteGuard<T> {
        loop {
            let mut inner = self.inner.lock().await;
            if inner.readers == 0 && !inner.writer {
                inner.writer = true;
                return RwLockWriteGuard {
                    lock: Arc::clone(&self.inner),
                };
            }
            drop(inner);
            std::thread::sleep(Duration::from_micros(100));
        }
    }

    pub fn try_write(&self) -> Option<RwLockWriteGuard<T>> {
        let inner = self.inner.lock().unwrap();
        if inner.readers == 0 && !inner.writer {
            let guard = RwLockWriteGuard {
                lock: Arc::clone(&self.inner),
            };
            Some(guard)
        } else {
            None
        }
    }
}

impl<T> Clone for RwLock<T> {
    fn clone(&self) -> Self {
        RwLock {
            inner: Arc::clone(&self.inner),
        }
    }
}

pub struct RwLockReadGuard<'a, T: Sized> {
    lock: Arc<Mutex<RwLockInner<T>>>,
}

impl<'a, T> std::ops::Deref for RwLockReadGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.lock.lock().unwrap().value
    }
}

pub struct RwLockWriteGuard<'a, T: Sized> {
    lock: Arc<Mutex<RwLockInner<T>>>,
}

impl<'a, T> std::ops::Deref for RwLockWriteGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.lock.lock().unwrap().value
    }
}

impl<'a, T> std::ops::DerefMut for RwLockWriteGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut *self.lock.lock().unwrap()
    }
}

// ============================================================================
// Barrier
// ============================================================================

pub struct Barrier {
    count: usize,
    tx: Arc<Mutex<usize>>,
    rx: Arc<Mutex<usize>>,
}

impl Barrier {
    pub fn new(count: usize) -> Self {
        Barrier {
            count,
            tx: Arc::new(Mutex::new(0)),
            rx: Arc::new(Mutex::new(0)),
        }
    }

    pub async fn wait(&self) {
        let mut tx = self.tx.lock().await;
        *tx += 1;
        if *tx < self.count {
            return;
        }
        // Last one - wake everyone
        let mut rx = self.rx.lock().await;
        *rx = self.count;
    }
}

// ============================================================================
// Semaphore
// ============================================================================

pub struct Semaphore {
    permits: Arc<Mutex<u32>>,
}

impl Semaphore {
    pub fn new(permits: u32) -> Self {
        Semaphore {
            permits: Arc::new(Mutex::new(permits)),
        }
    }

    pub async fn acquire(&self) -> SemaphorePermit<'_> {
        loop {
            if let Ok(mut permits) = self.permits.try_lock() {
                if *permits > 0 {
                    *permits -= 1;
                    return SemaphorePermit { semaphore: self };
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn try_acquire(&self) -> Option<SemaphorePermit<'_>> {
        if let Ok(mut permits) = self.permits.try_lock() {
            if *permits > 0 {
                *permits -= 1;
                return Some(SemaphorePermit { semaphore: self });
            }
        }
        None
    }
}

pub struct SemaphorePermit<'a> {
    semaphore: &'a Semaphore,
}

impl Drop for SemaphorePermit<'_> {
    fn drop(&mut self) {
        let mut permits = self.semaphore.permits.lock().unwrap();
        *permits += 1;
    }
}

// ============================================================================
// OnceCell
// ============================================================================

pub struct OnceCell<T>(Arc<Mutex<Option<T>>>);

impl<T> OnceCell<T> {
    pub fn new() -> Self {
        OnceCell(Arc::new(Mutex::new(None)))
    }

    pub fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T,
    {
        let mut guard = self.0.lock().unwrap();
        if guard.is_none() {
            *guard = Some(f());
        }
        // Safety: We're returning a reference that lives as long as self
        // The Option is never None after initialization
        unsafe { &*(&*guard as *const Option<T> as *const T) }
    }

    pub fn get(&self) -> Option<&T> {
        let guard = self.0.lock().unwrap();
        guard.as_ref()
    }
}

// ============================================================================
// Time
// ============================================================================

pub use time::sleep;

// Re-export time module
pub mod time {
    use super::*;
    use std::time::Duration as StdDuration;
    pub use std::time::Duration;

    pub async fn sleep(duration: Duration) {
        let start = Instant::now();
        while Instant::now().duration_since(start) < duration {
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[derive(Debug, Clone)]
    pub struct Interval {
        period: Duration,
        next: Instant,
    }

    impl Interval {
        pub fn at_interval(period: Duration) -> Self {
            Interval {
                period,
                next: Instant::now() + period,
            }
        }

        pub async fn tick(&mut self) {
            let now = Instant::now();
            if now < self.next {
                sleep(self.next - now).await;
            }
            self.next = Instant::now() + self.period;
        }
    }

    pub fn interval(period: Duration) -> Interval {
        Interval::at_interval(period)
    }

    pub async fn timeout<D, F>(duration: Duration, future: F) -> Result<F::Output, ()>
    where
        D: super::Deserializer<'static>,
        F: Future,
    {
        let start = Instant::now();
        let mut future = std::pin::pin!(future);
        let waker = create_null_waker();
        let mut context = Context::from_waker(&waker);

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return Ok(output);
            }

            if Instant::now().duration_since(start) >= duration {
                return Err(());
            }

            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

// ============================================================================
// Future Extensions
// ============================================================================

pub trait StreamExt: Sized {
    fn next(&mut self) -> Next<'_, Self> {
        Next { stream: self }
    }
}

pub struct Next<'a, S: Sized> {
    stream: &'a mut S,
}

impl<'a, S: Unpin + Stream> Future for Next<'a, S> {
    type Output = Option<S::Item>;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Ready(None)
    }
}

pub trait Stream {
    type Item;
}

// ============================================================================
// BlockOn
// ============================================================================

pub fn block_on<F: Future>(future: F) -> F::Output {
    let waker = create_null_waker();
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);

    loop {
        if let Poll::Ready(output) = Pin::new(&mut future).poll(&mut context) {
            return output;
        }
        run_tasks();
    }
}

// ============================================================================
// Runtime
// ============================================================================

#[derive(Clone)]
pub struct Runtime {
    // Simplified runtime - just a marker for now
}

impl Runtime {
    pub fn new() -> Self {
        Runtime {}
    }

    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        block_on(future)
    }
}

pub fn spawn_blocking<F, R>(f: F) -> std::thread::JoinHandle<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    std::thread::spawn(f)
}

pub fn yield_now() {
    std::thread::yield_now();
}

// ============================================================================
// Select
// ============================================================================

pub async fn select<A, B>(future_a: &mut A, future_b: &mut B) -> Result<A::Output, B::Output>
where
    A: Future + Unpin,
    B: Future + Unpin,
{
    loop {
        let waker = create_null_waker();
        let mut context = Context::from_waker(&waker);

        if let Poll::Ready(a) = Pin::new(future_a).poll(&mut context) {
            return Ok(a);
        }

        if let Poll::Ready(b) = Pin::new(future_b).poll(&mut context) {
            return Err(b);
        }

        yield_now();
    }
}

// ============================================================================
// Join
// ============================================================================

pub async fn join_all<I, F>(iter: I) -> Vec<F::Output>
where
    I: IntoIterator<Item = F>,
    F: Future,
{
    let mut outputs = Vec::new();
    for mut future in iter {
        outputs.push(future.await);
    }
    outputs
}

// ============================================================================
// Retry
// ============================================================================

pub async fn retry<D, F, T, E>(mut delay: Duration, max_retries: usize, mut f: F) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
{
    for attempt in 0..=max_retries {
        match f() {
            Ok(value) => return Ok(value),
            Err(e) if attempt < max_retries => {
                time::sleep(delay).await;
                delay = delay.mul_f32(2.0).min(Duration::from_secs(30));
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

pub trait Retry {
    fn retry<D, F, T, E>(self, delay: Duration, max_retries: usize, f: F) -> Result<T, E>
    where
        F: FnMut() -> Result<T, E>;
}

impl Retry for Duration {
    fn retry<D, F, T, E>(self, delay: Duration, max_retries: usize, mut f: F) -> Result<T, E>
    where
        F: FnMut() -> Result<T, E>,
    {
        block_on(retry(self, max_retries, f))
    }
}

// ============================================================================
// Task Module
// ============================================================================

pub mod task {
    use super::*;

    pub fn spawn<F>(future: F)
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        super::spawn(future)
    }

    pub fn spawn_blocking<F, R>(f: F) -> std::thread::JoinHandle<R>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        super::spawn_blocking(f)
    }
}

/// Stub JoinHandle for compatibility
pub struct JoinHandle<T> {
    _phantom: std::marker::PhantomData<T>,
}

// ============================================================================
// Sync Module
// ============================================================================

pub mod sync {
    pub use super::{Barrier, Mutex, OnceCell, RwLock, Semaphore};

    pub mod mpsc {
        pub use super::super::{
            Receiver, Sender, TryRecvError, TrySendError, UnboundedReceiver, UnboundedSender,
            channel, unbounded_channel,
        };
    }

    pub mod oneshot {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        /// One-shot channel for single-value communication
        pub struct Sender<T> {
            data: Arc<Mutex<Option<T>>>,
            closed: Arc<AtomicBool>,
        }

        pub struct Receiver<T> {
            data: Arc<Mutex<Option<T>>>,
            closed: Arc<AtomicBool>,
        }

        impl<T> Sender<T> {
            pub fn send(self, value: T) -> Result<(), T> {
                let mut guard = self.data.lock().unwrap();
                if guard.is_some() {
                    *guard = Some(value);
                    self.closed.store(true, Ordering::SeqCst);
                    Ok(())
                } else {
                    Err(value)
                }
            }
        }

        impl<T> Receiver<T> {
            pub async fn recv(self) -> Result<T, ()> {
                let mut guard = self.data.lock().unwrap();
                guard.take().ok_or(())
            }
        }

        pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
            let data = Arc::new(Mutex::new(None));
            let closed = Arc::new(AtomicBool::new(false));
            (
                Sender {
                    data: data.clone(),
                    closed: closed.clone(),
                },
                Receiver { data, closed },
            )
        }
    }
}

// Re-export mpsc at top level for compatibility
pub use sync::mpsc;

// ============================================================================
// Select Macro
// ============================================================================

#[macro_export]
macro_rules! select {
    (
        $($($future:expr => $handler:expr),+ $(,)*)*
    ) => {
        {
            // Poll all futures and return first ready one
            let mut wakers = Vec::new();
            let mut futures = Vec::new();

            $(
                let waker = create_null_waker();
                wakers.push(waker);
                futures.push(Box::pin($future));
            )+

            let mut selected = None;
            for (idx, future) in futures.into_iter().enumerate() {
                let waker = wakers.remove(idx);
                let mut context = Context::from_waker(&waker);
                if let Poll::Ready(result) = Pin::new(future).as_mut().poll(&mut context) {
                    match idx {
                        $(
                            0 => $handler(result),
                        )*
                        _ => unreachable!("invalid branch index"),
                    }
                    break;
                }
            }
        }
    };
}
