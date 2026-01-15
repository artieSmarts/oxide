//! Async Trait Compatibility Layer
//!
//! This module provides compatibility with the `async-trait` crate without external dependencies.
//! It allows defining async methods in traits.

use std::future::Future;

/// Attribute macro for async trait methods.
///
/// This simulates the behavior of `` by converting async methods
/// to methods that return Pin<Box<dyn Future + Send + 'static>>.
///
/// # Usage
///
/// ```ignore
/// 
/// trait MyTrait {
///     async fn my_method(&self) -> i32;
/// }
///
/// 
/// impl MyTrait for MyStruct {
///     async fn my_method(&self) -> i32 {
///         42
///     }
/// }
/// ```
///
/// With this compatibility layer, you can use:
///
/// ```ignore
/// use crate::utils::async_trait;
///
/// 
/// trait MyTrait {
///     async fn my_method(&self) -> i32;
/// }
/// ```
///
/// Note: This is a simplified implementation. For full async-trait behavior,
/// consider using the actual `async-trait` crate or manually implementing
/// the Future trait for your async methods.

/// Marker trait for types that can be used as async trait bounds
pub trait AsyncTrait: Send + Sync {}

impl<T: Send + Sync> AsyncTrait for T {}

/// Type alias for async method return values
pub type PinBoxFuture<T> =
    std::pin::Pin<std::boxed::Box<dyn std::future::Future<Output = T> + Send + 'static>>;

/// Helper function to create a boxed pinned future
pub fn make_async_future<F, T>(future: F) -> PinBoxFuture<T>
where
    F: Future<Output = T> + Send + 'static,
    T: Send,
{
    std::pin::Pin::from(std::boxed::Box::new(future))
}

/// Wrapper for async trait implementations
#[derive(Debug)]
pub struct AsyncTraitWrapper<T: ?Sized> {
    _marker: std::marker::PhantomData<T>,
}

impl<T: ?Sized> AsyncTraitWrapper<T> {
    pub fn new() -> Self {
        AsyncTraitWrapper {
            _marker: std::marker::PhantomData,
        }
    }
}

/// Container for boxed async methods
#[derive(Debug)]
pub struct AsyncMethodContainer<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> AsyncMethodContainer<T> {
    pub fn new() -> Self {
        AsyncMethodContainer {
            _marker: std::marker::PhantomData,
        }
    }
}

/// Helper to convert async trait method to boxed future
#[macro_export]
macro_rules! async_trait_method {
    ($method:expr) => {
        Box::pin(async move { $method.await })
    };
}

/// Attribute macro implementation (procedural macro placeholder)
///
/// In a real implementation, this would be a procedural macro that:
/// 1. Parses the input TokenStream
/// 2. Transforms async fn declarations to fn returning PinBoxFuture<T>
/// 3. Adds necessary Send + Sync bounds
/// 4. Generates wrapper implementations
///
/// For this compatibility layer, we provide a manual approach:
#[derive(deprecated(
    since = "0.1.0",
    note = "Use manual future boxing or async-trait crate"
)]
#[derive(Debug)]
pub struct AsyncTrait;

impl AsyncTrait {
    /// Apply async_trait transformation to a trait
    ///
    /// This is a no-op placeholder. In practice, you would:
    /// 1. Define your trait with async methods
    /// 2. Manually convert to boxed future returns, or
    /// 3. Use the actual async-trait crate
    pub fn apply<T>(_item: T) -> T {
        _item
    }
}

/// Trait for types that can be awaited in async context
pub trait IntoAsync {
    type Output;
    fn into_async(self) -> impl Future<Output = Self::Output>;
}

impl<T> IntoAsync for T
where
    T: Future,
{
    type Output = T::Output;
    fn into_async(self) -> Self {
        self
    }
}

/// Extension trait for polling helper
pub trait PollExt {
    fn is_ready(&self) -> bool;
    fn ready(self) -> Self;
}

impl<T> PollExt for Poll<T> {
    fn is_ready(&self) -> bool {
        matches!(self, Poll::Ready(_))
    }

    fn ready(self) -> Self {
        self
    }
}

/// Context extension for async runtime integration
pub trait ContextExt {
    fn waker(&self) -> &Waker;
    fn wake(&self);
}

impl ContextExt for Context<'_> {
    fn waker(&self) -> &Waker {
        self.waker()
    }

    fn wake(&self) {
        self.waker().wake_by_ref();
    }
}

/// Custom waker implementation for lightweight task scheduling
#[derive(Debug, Clone)]
pub struct TaskWaker {
    task: std::sync::Arc<dyn Fn() + Send + Sync>,
}

impl TaskWaker {
    pub fn new(task: impl Fn() + Send + Sync + 'static) -> Self {
        TaskWaker {
            task: std::sync::Arc::new(task),
        }
    }

    fn raw_waker() -> RawWaker {
        unsafe fn clone(_data: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }

        unsafe fn wake(_data: *const ()) {}

        unsafe fn wake_by_ref(_data: *const ()) {}

        unsafe fn drop(_data: *const ()) {}

        static VTABLE: RawWakerVTable =
            RawWakerVTable::new(Some(clone), Some(wake), Some(wake_by_ref), Some(drop));
        RawWaker::new(std::ptr::null(), &VTABLE)
    }

    pub fn to_waker(&self) -> Waker {
        unsafe { Waker::from_raw(raw_waker()) }
    }
}

/// Stream trait helper for async iteration

pub trait AsyncIterator: Send + Sync {
    type Item;
    async fn next(&mut self) -> Option<Self::Item>;
}

/// Implementation of async iteration over a stream

impl<T: Send + Sync> AsyncIterator
    for std::pin::Pin<Box<dyn crate::custom_futures::Stream<Item = T> + Send>>
{
    type Item = T;
    async fn next(&mut self) -> Option<T> {
        crate::custom_futures::stream::StreamExt::next(self).await
    }
}
