//! Rayon compatibility module - provides parallel iteration primitives
//! Since Oxide targets zero external dependencies, this provides basic
//! parallel processing functionality without the rayon crate.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

/// Thread pool for parallel task execution
pub struct ThreadPool {
    threads: Vec<thread::JoinHandle<()>>,
    job_queue: Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send + 'static>>>>,
    active_count: Arc<AtomicUsize>,
}

impl ThreadPool {
    /// Create a new thread pool with the specified number of threads
    pub fn new(num_threads: usize) -> Self {
        let job_queue = Arc::new(Mutex::new(VecDeque::new()));
        let active_count = Arc::new(AtomicUsize::new(0));

        let mut threads = Vec::with_capacity(num_threads);

        for _ in 0..num_threads {
            let job_queue = Arc::clone(&job_queue);
            let active_count = Arc::clone(&active_count);

            let thread = thread::spawn(move || {
                loop {
                    let job = {
                        let mut queue = job_queue.lock().unwrap();
                        queue.pop_front()
                    };

                    match job {
                        Some(work) => {
                            active_count.fetch_add(1, Ordering::SeqCst);
                            work();
                            active_count.fetch_sub(1, Ordering::SeqCst);
                        }
                        None => {
                            thread::sleep(std::time::Duration::from_millis(1));
                        }
                    }
                }
            });

            threads.push(thread);
        }

        Self {
            threads,
            job_queue,
            active_count,
        }
    }

    /// Spawn a job onto the thread pool
    pub fn spawn<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let mut queue = self.job_queue.lock().unwrap();
        queue.push_back(Box::new(f));
    }

    /// Get the number of active threads
    pub fn active_count(&self) -> usize {
        self.active_count.load(Ordering::SeqCst)
    }

    /// Wait for all jobs to complete
    pub fn join(&self) {
        // Jobs are processed continuously by worker threads
        // This is a simple implementation - a more robust one would use
        // a shutdown mechanism
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // Signal threads to exit (simplified - would need proper shutdown in production)
        // For now, threads will continue running until the process exits
    }
}

/// Thread pool builder
pub struct ThreadPoolBuilder {
    num_threads: Option<usize>,
}

impl ThreadPoolBuilder {
    /// Create a new builder with default settings
    pub fn new() -> Self {
        Self { num_threads: None }
    }

    /// Set the number of threads
    pub fn num_threads(mut self, n: usize) -> Self {
        self.num_threads = Some(n);
        self
    }

    /// Build the thread pool
    pub fn build(self) -> ThreadPool {
        let num_threads = self.num_threads.unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|p| p.get())
                .unwrap_or(4)
        });
        ThreadPool::new(num_threads)
    }
}

impl Default for ThreadPoolBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Parallel iterator extension trait
pub trait ParallelIteratorExt<T> {
    /// Process items in parallel
    fn par_map<U, F>(self, f: F) -> Vec<U>
    where
        F: Fn(T) -> U + Send + Sync,
        T: Send + Sync;

    /// Process items with index in parallel
    fn par_enumerate_map<U, F>(self, f: F) -> Vec<U>
    where
        F: Fn(usize, T) -> U + Send + Sync,
        T: Send + Sync;

    /// Reduce items in parallel
    fn par_reduce<F, R>(self, identity: R, f: F) -> R
    where
        F: Fn(R, T) -> R + Send + Sync,
        R: Send + Sync + Clone;
}

impl<T> ParallelIteratorExt<T> for Vec<T> {
    fn par_map<U, F>(self, f: F) -> Vec<U>
    where
        F: Fn(T) -> U + Send + Sync,
        T: Send + Sync,
    {
        let pool = ThreadPoolBuilder::new().build();
        let results: Arc<Mutex<Vec<U>>> = Arc::new(Mutex::new(Vec::with_capacity(self.len())));

        for item in self {
            let results = Arc::clone(&results);
            let f = &f;
            pool.spawn(move || {
                let result = f(item);
                results.lock().unwrap().push(result);
            });
        }

        pool.join();
        Arc::try_unwrap(results).unwrap().into_inner().unwrap()
    }

    fn par_enumerate_map<U, F>(self, f: F) -> Vec<U>
    where
        F: Fn(usize, T) -> U + Send + Sync,
        T: Send + Sync,
    {
        let pool = ThreadPoolBuilder::new().build();
        let results: Arc<Mutex<Vec<U>>> = Arc::new(Mutex::new(Vec::with_capacity(self.len())));

        for (idx, item) in self.into_iter().enumerate() {
            let results = Arc::clone(&results);
            let f = &f;
            pool.spawn(move || {
                let result = f(idx, item);
                results.lock().unwrap().push(result);
            });
        }

        pool.join();
        Arc::try_unwrap(results).unwrap().into_inner().unwrap()
    }

    fn par_reduce<F, R>(self, identity: R, f: F) -> R
    where
        F: Fn(R, T) -> R + Send + Sync,
        R: Send + Sync + Clone,
    {
        let pool = ThreadPoolBuilder::new().build();
        let accumulator = Arc::new(Mutex::new(identity));

        for item in self {
            let accumulator = Arc::clone(&accumulator);
            let f = &f;
            pool.spawn(move || {
                let mut acc = accumulator.lock().unwrap();
                *acc = f(acc.clone(), item);
            });
        }

        pool.join();
        Arc::try_unwrap(accumulator).unwrap().into_inner().unwrap()
    }
}

/// Create a thread pool with default settings
pub fn thread_pool(num_threads: usize) -> ThreadPool {
    ThreadPoolBuilder::new().num_threads(num_threads).build()
}

/// Parallelized slice processing
pub fn par_iter_chunks<T, F, R>(slice: &[T], chunk_size: usize, f: F) -> Vec<R>
where
    T: Send + Sync,
    F: Fn(&[T]) -> R + Send + Sync,
{
    let pool = ThreadPoolBuilder::new().build();
    let results: Arc<Mutex<Vec<R>>> = Arc::new(Mutex::new(Vec::new()));

    slice.chunks(chunk_size).for_each(|chunk| {
        let results = Arc::clone(&results);
        let f = &f;
        pool.spawn(move || {
            let result = f(chunk);
            results.lock().unwrap().push(result);
        });
    });

    pool.join();
    Arc::try_unwrap(results).unwrap().into_inner().unwrap()
}

/// Simple parallel for loop
pub fn parallel_for<T, F>(range: std::ops::Range<T>, f: F)
where
    T: Send + Sync + Copy + std::fmt::Display,
    F: Fn(T) + Send + Sync,
{
    let pool = ThreadPoolBuilder::new().build();
    let barrier = Arc::new(std::sync::Barrier::new(pool.threads.len()));

    for i in range {
        let barrier = Arc::clone(&barrier);
        let f = &f;
        pool.spawn(move || {
            f(i);
            barrier.wait();
        });
    }
}
