use std::sync::{Mutex, Once};

pub struct Lazy<T, F = fn() -> T> {
    once: Once,
    value: Mutex<Option<T>>,
    init: Mutex<Option<F>>,
}

impl<T, F> Lazy<T, F>
where
    F: FnOnce() -> T,
{
    pub unsafe fn new(init: F) -> Self {
        Lazy {
            once: Once::new(),
            value: Mutex::new(None),
            init: Mutex::new(Some(init)),
        }
    }

    pub unsafe fn force(&self) -> &T {
        self.once.call_once(|| {
            let init = self.init.lock().unwrap().take().unwrap();
            *self.value.lock().unwrap() = Some(init());
        });
        match self.value.lock().unwrap().as_ref() {
            Some(value) => {
                // SAFETY: Once call_once has completed, the value is guaranteed to be initialized
                // and will live for the lifetime of self. The Once ensures this is only called once.
                unsafe { &*(value as *const T) }
            }
            None => panic!("Lazy value not initialized"),
        }
    }
}

impl<T> std::ops::Deref for Lazy<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { self.force() }
    }
}

pub mod sync {
    pub use super::Lazy;
}
