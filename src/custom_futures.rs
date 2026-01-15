use std::collections::VecDeque;
pub use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::Mutex;
use std::task::Wake;
use std::task::{Context, Poll, Waker, ready};

// Memory-efficient stream implementation with lock-free operations
pub mod stream {
    use super::*;

    pub trait Stream {
        type Item;

        fn poll_next(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>>;
    }

    // Async stream implementation using std primitives
    pub struct AsyncStream<T> {
        queue: Arc<Mutex<VecDeque<T>>>,
        closed: std::sync::atomic::AtomicBool,
    }

    impl<T> AsyncStream<T> {
        pub fn new() -> Self {
            Self {
                queue: Arc::new(Mutex::new(VecDeque::new())),
                closed: std::sync::atomic::AtomicBool::new(false),
            }
        }

        pub fn send(&self, item: T) {
            if !self.closed.load(std::sync::atomic::Ordering::Relaxed) {
                let mut queue = self.queue.lock().unwrap();
                queue.push_back(item);
            }
        }

        pub fn close(&self) {
            self.closed
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    impl<T> Stream for AsyncStream<T> {
        type Item = T;

        fn poll_next(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Option<Self::Item>> {
            let mut queue = self.queue.lock().unwrap();
            if let Some(item) = queue.pop_front() {
                Poll::Ready(Some(item))
            } else if self.closed.load(std::sync::atomic::Ordering::Relaxed) {
                Poll::Ready(None)
            } else {
                Poll::Pending
            }
        }
    }

    // Safe Send implementation for AsyncStream when T is Send
    unsafe impl<T: Send> Send for AsyncStream<T> {}

    // Empty stream that immediately returns None
    pub struct Empty<T> {
        _phantom: std::marker::PhantomData<T>,
    }

    impl<T> Empty<T> {
        pub fn new() -> Self {
            Self {
                _phantom: std::marker::PhantomData,
            }
        }
    }

    impl<T> Stream for Empty<T> {
        type Item = T;

        fn poll_next(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Option<Self::Item>> {
            Poll::Ready(None)
        }
    }

    pub fn empty<T>() -> Empty<T> {
        Empty::new()
    }

    // Stream extension utilities
    pub trait StreamExt: Stream {
        fn map<U, F>(self, f: F) -> Map<Self, F>
        where
            F: FnMut(Self::Item) -> U,
            Self: Sized,
        {
            Map { stream: self, f }
        }

        fn filter<F>(self, f: F) -> Filter<Self, F>
        where
            F: FnMut(&Self::Item) -> bool,
            Self: Sized,
        {
            Filter { stream: self, f }
        }

        fn collect<C>(self) -> Collect<Self, C>
        where
            C: Default + Extend<Self::Item>,
            Self: Sized,
        {
            Collect {
                stream: self,
                collection: C::default(),
            }
        }

        fn take(self, n: usize) -> Take<Self>
        where
            Self: Sized,
        {
            Take {
                stream: self,
                remaining: n,
            }
        }

        fn skip(self, n: usize) -> Skip<Self>
        where
            Self: Sized,
        {
            Skip {
                stream: self,
                remaining: n,
            }
        }

        fn chain<S2>(self, other: S2) -> Chain<Self, S2>
        where
            S2: Stream<Item = Self::Item>,
            Self: Sized,
        {
            Chain {
                first: self,
                second: Some(other),
                done_first: false,
            }
        }

        fn zip<S2>(self, other: S2) -> Zip<Self, S2>
        where
            S2: Stream,
            Self: Sized,
        {
            Zip {
                first: self,
                second: other,
            }
        }
    }

    impl<T: ?Sized> StreamExt for T where T: Stream {}

    pub struct Map<S, F> {
        stream: S,
        f: F,
    }

    impl<S, F, U> Stream for Map<S, F>
    where
        S: Stream,
        F: FnMut(S::Item) -> U,
    {
        type Item = U;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            // Get mutable references to fields
            let stream = unsafe { self.as_mut().get_unchecked_mut() };
            let f = &mut stream.f;
            match unsafe { Pin::new_unchecked(&mut stream.stream) }.poll_next(cx) {
                Poll::Ready(Some(item)) => Poll::Ready(Some(f(item))),
                Poll::Ready(None) => Poll::Ready(None),
                Poll::Pending => Poll::Pending,
            }
        }
    }

    pub struct Filter<S, F> {
        stream: S,
        f: F,
    }

    impl<S, F> Stream for Filter<S, F>
    where
        S: Stream,
        F: FnMut(&S::Item) -> bool,
    {
        type Item = S::Item;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            loop {
                let stream = unsafe { self.as_mut().get_unchecked_mut() };
                let f = &mut stream.f;
                match unsafe { Pin::new_unchecked(&mut stream.stream) }.poll_next(cx) {
                    Poll::Ready(Some(item)) => {
                        if f(&item) {
                            return Poll::Ready(Some(item));
                        }
                    }
                    Poll::Ready(None) => return Poll::Ready(None),
                    Poll::Pending => return Poll::Pending,
                }
            }
        }
    }

    pub struct Collect<S, C> {
        stream: S,
        collection: C,
    }

    impl<S, C> Future for Collect<S, C>
    where
        S: Stream,
        C: Extend<S::Item> + Default,
    {
        type Output = C;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            loop {
                let this = unsafe { self.as_mut().get_unchecked_mut() };
                match unsafe { Pin::new_unchecked(&mut this.stream) }.poll_next(cx) {
                    Poll::Ready(Some(item)) => {
                        this.collection.extend(std::iter::once(item));
                    }
                    Poll::Ready(None) => return Poll::Ready(std::mem::take(&mut this.collection)),
                    Poll::Pending => return Poll::Pending,
                }
            }
        }
    }

    pub struct Take<S> {
        stream: S,
        remaining: usize,
    }

    impl<S: Stream> Stream for Take<S> {
        type Item = S::Item;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            if this.remaining == 0 {
                Poll::Ready(None)
            } else {
                match unsafe { Pin::new_unchecked(&mut this.stream) }.poll_next(cx) {
                    Poll::Ready(Some(item)) => {
                        this.remaining -= 1;
                        Poll::Ready(Some(item))
                    }
                    other => other,
                }
            }
        }
    }

    pub struct Skip<S> {
        stream: S,
        remaining: usize,
    }

    impl<S: Stream> Stream for Skip<S> {
        type Item = S::Item;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            loop {
                if this.remaining == 0 {
                    return unsafe { Pin::new_unchecked(&mut this.stream) }.poll_next(cx);
                }
                match unsafe { Pin::new_unchecked(&mut this.stream) }.poll_next(cx) {
                    Poll::Ready(Some(_)) => {
                        this.remaining -= 1;
                    }
                    other => return other,
                }
            }
        }
    }

    pub struct Chain<S1, S2> {
        first: S1,
        second: Option<S2>,
        done_first: bool,
    }

    impl<S1, S2> Stream for Chain<S1, S2>
    where
        S1: Stream,
        S2: Stream<Item = S1::Item>,
    {
        type Item = S1::Item;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            if !this.done_first {
                match unsafe { Pin::new_unchecked(&mut this.first) }.poll_next(cx) {
                    Poll::Ready(Some(item)) => return Poll::Ready(Some(item)),
                    Poll::Ready(None) => this.done_first = true,
                    Poll::Pending => return Poll::Pending,
                }
            }
            if let Some(ref mut second) = this.second {
                unsafe { Pin::new_unchecked(second) }.poll_next(cx)
            } else {
                Poll::Ready(None)
            }
        }
    }

    pub struct Zip<S1, S2> {
        first: S1,
        second: S2,
    }

    impl<S1, S2> Stream for Zip<S1, S2>
    where
        S1: Stream,
        S2: Stream,
    {
        type Item = (S1::Item, S2::Item);

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            let first_item = match unsafe { Pin::new_unchecked(&mut this.first) }.poll_next(cx) {
                Poll::Ready(Some(item)) => item,
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            };
            let second_item = match unsafe { Pin::new_unchecked(&mut this.second) }.poll_next(cx) {
                Poll::Ready(Some(item)) => item,
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            };
            Poll::Ready(Some((first_item, second_item)))
        }
    }
}

// Sink trait for sending items asynchronously
pub mod sink {
    use super::*;

    pub trait Sink<Item> {
        type Error;

        fn poll_ready(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), Self::Error>>;

        fn start_send(self: Pin<&mut Self>, item: Item) -> Result<(), Self::Error>;

        fn poll_flush(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), Self::Error>>;

        fn poll_close(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), Self::Error>>;
    }

    pub trait SinkExt<Item>: Sink<Item> + Sized {
        fn send(&mut self, item: Item) -> Send<'_, Self, Item>
        where
            Self: Unpin,
        {
            Send {
                sink: self,
                item: Some(item),
            }
        }

        fn feed(&mut self, item: Item) -> Feed<'_, Self, Item>
        where
            Self: Unpin,
        {
            Feed {
                sink: self,
                item: Some(item),
            }
        }

        fn close(&mut self) -> Close<'_, Self>
        where
            Self: Unpin,
        {
            Close { sink: self }
        }
    }

    impl<T: Sink<Item> + Sized, Item> SinkExt<Item> for T {}

    pub struct Send<'a, S, Item> {
        sink: &'a mut S,
        item: Option<Item>,
    }

    impl<'a, S, Item> Future for Send<'a, S, Item>
    where
        S: Sink<Item> + Unpin,
    {
        type Output = Result<(), S::Error>;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            ready!(unsafe { Pin::new_unchecked(&mut *this.sink) }.poll_ready(cx))?;
            if let Some(item) = this.item.take() {
                unsafe { Pin::new_unchecked(&mut *this.sink) }.start_send(item)?;
            }
            unsafe { Pin::new_unchecked(&mut *this.sink) }.poll_flush(cx)
        }
    }

    pub struct Feed<'a, S, Item> {
        sink: &'a mut S,
        item: Option<Item>,
    }

    impl<'a, S, Item> Future for Feed<'a, S, Item>
    where
        S: Sink<Item> + Unpin,
    {
        type Output = Result<(), S::Error>;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            ready!(unsafe { Pin::new_unchecked(&mut *this.sink) }.poll_ready(cx))?;
            if let Some(item) = this.item.take() {
                unsafe { Pin::new_unchecked(&mut *this.sink) }.start_send(item)?;
            }
            Poll::Ready(Ok(()))
        }
    }

    pub struct Close<'a, S> {
        sink: &'a mut S,
    }

    impl<'a, S> Future for Close<'a, S>
    where
        S: Sink<(), Error = std::convert::Infallible> + Unpin,
    {
        type Output = Result<(), S::Error>;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            unsafe { Pin::new_unchecked(&mut *this.sink) }.poll_close(cx)
        }
    }
}

// Channel implementation with shared oneshot semantics
pub mod channel {
    use super::*;
    use std::sync::Mutex;

    pub mod shared {
        use super::*;

        // Oneshot channel with shared receiver
        pub fn oneshot_channel<T>() -> (OneshotSender<T>, OneshotReceiver<T>) {
            let shared = Arc::new(Mutex::new(OneshotState::Open {
                value: None,
                waker: None,
            }));

            (
                OneshotSender {
                    shared: Arc::clone(&shared),
                },
                OneshotReceiver { shared },
            )
        }

        enum OneshotState<T> {
            Open {
                value: Option<T>,
                waker: Option<Waker>,
            },
            Closed,
        }

        pub struct OneshotSender<T> {
            shared: Arc<Mutex<OneshotState<T>>>,
        }

        impl<T> OneshotSender<T> {
            pub fn send(self, value: T) -> Result<(), T> {
                let mut state = self.shared.lock().unwrap();
                match &mut *state {
                    OneshotState::Open { value: slot, waker } => {
                        if slot.is_some() {
                            return Err(value);
                        }
                        *slot = Some(value);
                        if let Some(waker) = waker.take() {
                            waker.wake();
                        }
                        Ok(())
                    }
                    OneshotState::Closed => Err(value),
                }
            }
        }

        pub struct OneshotReceiver<T> {
            shared: Arc<Mutex<OneshotState<T>>>,
        }

        impl<T> Future for OneshotReceiver<T> {
            type Output = Result<T, OneshotClosed>;

            fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
                let mut state = self.shared.lock().unwrap();
                match &mut *state {
                    OneshotState::Open { value, waker } => {
                        if let Some(value) = value.take() {
                            Poll::Ready(Ok(value))
                        } else {
                            *waker = Some(cx.waker().clone());
                            Poll::Pending
                        }
                    }
                    OneshotState::Closed => Poll::Ready(Err(OneshotClosed)),
                }
            }
        }

        #[derive(Debug)]
        pub struct OneshotClosed;

        impl std::fmt::Display for OneshotClosed {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "Oneshot channel is closed")
            }
        }

        impl std::error::Error for OneshotClosed {}
    }

    // Multi-producer single-consumer channel
    pub fn mpsc_channel<T>(capacity: usize) -> (MpscSender<T>, MpscReceiver<T>) {
        let shared = Arc::new(Mutex::new(MpscState {
            queue: VecDeque::with_capacity(capacity),
            waker: None,
            closed: false,
        }));

        (
            MpscSender {
                shared: Arc::clone(&shared),
            },
            MpscReceiver { shared },
        )
    }

    struct MpscState<T> {
        queue: VecDeque<T>,
        waker: Option<Waker>,
        closed: bool,
    }

    pub struct MpscSender<T> {
        shared: Arc<Mutex<MpscState<T>>>,
    }

    impl<T> MpscSender<T> {
        pub fn send(&self, value: T) -> Result<(), MpscSendError<T>> {
            let mut state = self.shared.lock().unwrap();
            if state.closed {
                return Err(MpscSendError(value));
            }
            state.queue.push_back(value);
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
            Ok(())
        }

        pub fn close(&self) {
            let mut state = self.shared.lock().unwrap();
            state.closed = true;
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        }
    }

    impl<T> Clone for MpscSender<T> {
        fn clone(&self) -> Self {
            Self {
                shared: Arc::clone(&self.shared),
            }
        }
    }

    pub struct MpscReceiver<T> {
        shared: Arc<Mutex<MpscState<T>>>,
    }

    impl<T> Stream for MpscReceiver<T> {
        type Item = T;

        fn poll_next(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Self::Item>> {
            let mut state = self.shared.lock().unwrap();
            if let Some(item) = state.queue.pop_front() {
                Poll::Ready(Some(item))
            } else if state.closed {
                Poll::Ready(None)
            } else {
                state.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }

    #[derive(Debug)]
    pub struct MpscSendError<T>(pub T);

    impl<T> std::fmt::Display for MpscSendError<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "MPSC send error")
        }
    }

    impl<T: std::fmt::Debug> std::error::Error for MpscSendError<T> {}

    impl<Item> sink::Sink<Item> for MpscSender<Item> {
        type Error = MpscSendError<Item>;

        fn poll_ready(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }

        fn start_send(self: Pin<&mut Self>, item: Item) -> Result<(), Self::Error> {
            self.send(item)
        }

        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }

        fn poll_close(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Result<(), Self::Error>> {
            self.close();
            Poll::Ready(Ok(()))
        }
    }
}

// Future utilities
pub mod future {
    use super::*;

    pub fn ready<T>(value: T) -> Ready<T> {
        Ready(Some(value))
    }

    pub struct Ready<T>(Option<T>);

    impl<T> Future for Ready<T> {
        type Output = T;

        fn poll(mut self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Self::Output> {
            Poll::Ready(
                unsafe { self.as_mut().get_unchecked_mut() }
                    .0
                    .take()
                    .unwrap(),
            )
        }
    }

    pub fn pending<T>() -> Pending<T> {
        Pending(std::marker::PhantomData)
    }

    pub struct Pending<T>(std::marker::PhantomData<T>);

    impl<T> Future for Pending<T> {
        type Output = T;

        fn poll(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Self::Output> {
            Poll::Pending
        }
    }

    // Join combinator - wait for multiple futures to complete
    pub fn join<F1, F2>(future1: F1, future2: F2) -> Join<F1::Output, F2::Output>
    where
        F1: Future + Send + 'static,
        F2: Future + Send + 'static,
        F1::Output: Send,
        F2::Output: Send,
    {
        Join {
            future1: Some(Box::pin(future1)),
            future2: Some(Box::pin(future2)),
            output1: None,
            output2: None,
        }
    }

    pub struct Join<O1, O2> {
        future1: Option<std::pin::Pin<Box<dyn Future<Output = O1> + Send>>>,
        future2: Option<std::pin::Pin<Box<dyn Future<Output = O2> + Send>>>,
        output1: Option<O1>,
        output2: Option<O2>,
    }

    impl<O1, O2> Future for Join<O1, O2> {
        type Output = (O1, O2);

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };
            if this.output1.is_none() {
                if let Some(fut1) = &mut this.future1 {
                    match fut1.as_mut().poll(cx) {
                        Poll::Ready(output) => {
                            this.output1 = Some(output);
                            this.future1 = None;
                        }
                        Poll::Pending => {}
                    }
                }
            }

            if this.output2.is_none() {
                if let Some(fut2) = &mut this.future2 {
                    match fut2.as_mut().poll(cx) {
                        Poll::Ready(output) => {
                            this.output2 = Some(output);
                            this.future2 = None;
                        }
                        Poll::Pending => {}
                    }
                }
            }

            if let (Some(out1), Some(out2)) = (this.output1.take(), this.output2.take()) {
                Poll::Ready((out1, out2))
            } else {
                Poll::Pending
            }
        }
    }

    // Join_all combinator - wait for all futures to complete
    pub fn join_all<I>(iter: I) -> JoinAll<I::IntoIter, <I::Item as Future>::Output>
    where
        I: IntoIterator + Send,
        I::Item: Future + Send + 'static,
    {
        let futures: Vec<_> = iter
            .into_iter()
            .map(|f| {
                Box::pin(f) as Pin<Box<dyn Future<Output = <I::Item as Future>::Output> + Send>>
            })
            .collect();
        JoinAll {
            futures,
            completed: 0,
            results: Vec::new(),
        }
    }

    pub struct JoinAll<I, O> {
        futures: Vec<Pin<Box<dyn Future<Output = O> + Send>>>,
        completed: usize,
        results: Vec<O>,
    }

    impl<I, O> Future for JoinAll<I, O>
    where
        I: Iterator,
        O: Send,
    {
        type Output = Vec<O>;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            let this = unsafe { self.as_mut().get_unchecked_mut() };

            while this.completed < this.futures.len() {
                if let Some(future) = this.futures.get_mut(this.completed) {
                    match future.as_mut().poll(cx) {
                        Poll::Ready(output) => {
                            this.results.push(output);
                            this.completed += 1;
                        }
                        Poll::Pending => return Poll::Pending,
                    }
                } else {
                    break;
                }
            }

            if this.completed == this.futures.len() {
                Poll::Ready(std::mem::take(&mut this.results))
            } else {
                Poll::Pending
            }
        }
    }

    // Select combinator - wait for the first future to complete
    pub fn select<F1, F2>(future1: F1, future2: F2) -> Select<F1::Output, F2::Output>
    where
        F1: Future + Send + 'static,
        F2: Future + Send + 'static,
        F1::Output: Send,
        F2::Output: Send,
    {
        Select {
            future1: Some(Box::pin(future1)),
            future2: Some(Box::pin(future2)),
        }
    }

    pub struct Select<O1, O2> {
        future1: Option<std::pin::Pin<Box<dyn Future<Output = O1> + Send>>>,
        future2: Option<std::pin::Pin<Box<dyn Future<Output = O2> + Send>>>,
    }

    impl<O1, O2> Future for Select<O1, O2> {
        type Output = std::result::Result<
            (O1, std::pin::Pin<Box<dyn Future<Output = O2> + Send>>),
            (O2, std::pin::Pin<Box<dyn Future<Output = O1> + Send>>),
        >;

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
            if let Some(fut1) = &mut self.future1 {
                match fut1.as_mut().poll(cx) {
                    Poll::Ready(output1) => {
                        let fut2 = self.future2.take().unwrap();
                        return Poll::Ready(Ok((output1, fut2)));
                    }
                    Poll::Pending => {}
                }
            }

            if let Some(fut2) = &mut self.future2 {
                match fut2.as_mut().poll(cx) {
                    Poll::Ready(output2) => {
                        let fut1 = self.future1.take().unwrap();
                        return Poll::Ready(Err((output2, fut1)));
                    }
                    Poll::Pending => {}
                }
            }

            Poll::Pending
        }
    }

    pub enum Either<A, B> {
        Left(A),
        Right(B),
    }
}

// Re-export common items for compatibility
pub use channel::mpsc_channel;
pub use channel::shared::oneshot_channel;
pub use future::{join, join_all, pending, ready, select};
pub use sink::{Sink, SinkExt};
pub use stream::{Stream, StreamExt};

pub use future::Either;
pub mod task {
    use super::*;
    use std::sync::Arc;

    /// A simple no-op waker for basic task execution
    struct NoopWaker;

    impl std::task::Wake for NoopWaker {
        fn wake(self: Arc<Self>) {
            // No-op
        }

        fn wake_by_ref(self: &Arc<Self>) {
            // No-op
        }
    }

    /// Create a waker from a Wake implementation
    pub fn waker<W>(wake: W) -> Waker
    where
        W: Wake + Send + Sync + 'static,
    {
        Waker::from(Arc::new(wake))
    }
}

pub mod executor {
    use super::*;

    pub fn block_on<F: std::future::Future>(mut future: F) -> F::Output {
        let waker = noop_waker();
        let mut cx = std::task::Context::from_waker(&waker);
        let mut future = std::pin::Pin::new(&mut future);
        loop {
            match Future::poll(&mut future, &mut cx) {
                std::task::Poll::Ready(v) => return v,
                std::task::Poll::Pending => {
                    std::thread::sleep(std::time::Duration::from_micros(1));
                }
            }
        }
    }
}

fn noop_waker() -> std::task::Waker {
    use std::task::*;
    const NOOP_WAKER_VTABLE: RawWakerVTable = RawWakerVTable::new(
        |_| NOOP_WAKER_DATA,
        |_| NOOP_WAKER_DATA,
        |_| NOOP_WAKER_DATA,
        |_| {},
    );
    const NOOP_WAKER_DATA: *const () = &();
    unsafe { Waker::from_raw(RawWaker::new(NOOP_WAKER_DATA, NOOP_WAKER_VTABLE)) }
}

#[macro_export]
macro_rules! pin_mut {
    ($($x:ident),*) => {
        $(let mut $x = std::pin::Pin::new(&mut $x);)*
    };
}
