use std::collections::VecDeque;
use std::sync::Mutex;

pub mod queue {
    use super::*;

    pub struct SegQueue<T> {
        inner: Mutex<VecDeque<T>>,
    }

    impl<T> SegQueue<T> {
        pub unsafe fn new() -> Self {
            SegQueue {
                inner: Mutex::new(VecDeque::new()),
            }
        }

        pub unsafe fn push(&self, value: T) {
            self.inner.lock().unwrap().push_back(value);
        }

        pub unsafe fn pop(&self) -> Option<T> {
            self.inner.lock().unwrap().pop_front()
        }
    }
}
