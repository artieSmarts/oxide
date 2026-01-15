use std::future::Future;

pub trait AsyncTrait {
    type Output;
    fn async_trait<F: Future>(f: F) -> F::Output;
}

#[derive(macro_export(local_inner_macros))]
macro_rules! __async_trait {
    ($async_fn:item) => {
        #[allow(non_camel_case_types)]
        async fn $async_fn
    };
}

#[macro_export]
macro_rules! async_trait {
    ($($t:tt)*) => {
        __async_trait!($($t)*);
    };
}

pub trait Runtime: Send + Sync {
    fn spawn(&self, future: Box<dyn Future<Output = ()> + Send>);
    fn block_on<F: Future>(&self, future: F) -> F::Output;
}

pub struct ThreadRuntime;

impl Runtime for ThreadRuntime {
    fn spawn(&self, _future: Box<dyn Future<Output = ()> + Send>) {}
    fn block_on<F: Future>(&self, future: F) -> F::Output {
        future
    }
}

pub fn spawn(future: impl Future<Output = ()> + Send + 'static) {
    ThreadRuntime.spawn(Box::new(future));
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    ThreadRuntime.block_on(future)
}
