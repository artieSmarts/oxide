//! Comprehensive tests and documentation
//!
//! This section provides extensive tests and examples for all const generic utilities.

extern crate alloc;

// Tests using oxide-native implementations and standard library
#[cfg(test)]
mod tests {
    use super::*;
    use super::examples::*;

    #[test]
    fn test_message_buffer_construction() {
        // Test MessageBuffer using oxide-native implementation
        let mut buffer = MessageBuffer::<32>::new();
        assert_eq!(buffer.len(), 0);
        
        let data = b"Hello, World!";
        let result = buffer.append(data);
        assert!(result);
        assert_eq!(buffer.len(), data.len());
        
        let slice = buffer.as_slice();
        assert_eq!(slice, data);
    }

    #[test]
    fn test_image_processor() {
        // Test ImageProcessor using oxide-native implementation
        let mut processor = ImageProcessor::<64, 64>::new();
        assert_eq!(processor.get_pixel(0, 0), 0.0);
        
        processor.apply_brightness(2.0);
        assert_eq!(processor.get_pixel(0, 0), 0.0); // Still 0 since it was 0 initially
    }

    #[test]
    fn test_network_stack_construction() {
        // Test NetworkStack using oxide-native implementation
        let enabled_stack = NetworkStack::<true>::new();
        assert!(enabled_stack.is_some());
        
        let disabled_stack = NetworkStack::<false>::new();
        assert!(disabled_stack.is_none());
    }

    #[test]
    fn test_event_queue() {
        // Test EventQueue using oxide-native implementation
        let mut queue = EventQueue::<i32, 5>::new();
        assert_eq!(queue.len(), 0);
        assert_eq!(queue.capacity(), 5);
        
        // Test push and pop
        assert!(queue.push(42).is_ok());
        assert_eq!(queue.len(), 1);
        
        assert_eq!(queue.pop(), Some(42));
        assert_eq!(queue.len(), 0);
        
        // Test capacity limit
        for i in 0..6 {
            if i < 5 {
                assert!(queue.push(i).is_ok());
            } else {
                assert!(queue.push(i).is_err());
            }
        }
    }

    #[test]
    fn test_state_machine_transitions() {
        // Test StateMachine using oxide-native implementation
        let idle_machine = StateMachine::<Idle>::new();
        let running_machine = idle_machine.start();
        assert!(std::mem::discriminant(&running_machine) != 
                std::mem::discriminant(&idle_machine));
        
        let back_to_idle = running_machine.stop();
        assert!(std::mem::discriminant(&back_to_idle) == 
                std::mem::discriminant(&idle_machine));
        
        // Test error transition
        let error_machine = running_machine.error();
        assert!(std::mem::discriminant(&error_machine) != 
                std::mem::discriminant(&running_machine));
        
        let reset_machine = error_machine.reset();
        assert!(std::mem::discriminant(&reset_machine) == 
                std::mem::discriminant(&idle_machine));
    }
}

/// Examples demonstrating usage patterns
pub mod examples {
    /// Example: Const-sized message buffer
    pub struct MessageBuffer<const SIZE: usize> {
        buffer: [u8; SIZE],
        len: usize,
    }

    impl<const SIZE: usize> MessageBuffer<SIZE> {
        pub const fn new() -> Self {
            Self {
                buffer: [0u8; SIZE],
                len: 0,
            }
        }

        pub fn append(&mut self, data: &[u8]) -> bool {
            if self.len + data.len() <= SIZE {
                // Safe: We have already checked that there's enough space in the buffer
                // and the source and destination pointers don't overlap
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        data.as_ptr(),
                        self.buffer.as_mut_slice().as_mut_ptr().add(self.len),
                        data.len(),
                    );
                }
                self.len += data.len();
                true
            } else {
                false
            }
        }

        pub fn len(&self) -> usize {
            self.len
        }

        pub fn as_slice(&self) -> &[u8] {
            &self.buffer[..self.len]
        }
    }

    /// Example: SIMD-enabled image processing
    pub struct ImageProcessor<const WIDTH: usize, const HEIGHT: usize> {
        pixels: [[f32; WIDTH]; HEIGHT],
    }

    impl<const WIDTH: usize, const HEIGHT: usize> ImageProcessor<WIDTH, HEIGHT> {
        pub const fn new() -> Self {
            Self {
                pixels: [[0.0; WIDTH]; HEIGHT],
            }
        }

        pub fn apply_brightness(&mut self, factor: f32) {
            for row in &mut self.pixels {
                for pixel in row.iter_mut() {
                    *pixel *= factor;
                }
            }
        }

        pub fn get_pixel(&self, x: usize, y: usize) -> f32 {
            self.pixels[y][x]
        }
    }

    /// Example: Feature-gated networking stack
    pub struct NetworkStack<const ENABLED: bool>;

    impl<const ENABLED: bool> NetworkStack<ENABLED> {
        pub fn new() -> Option<Self> {
            if ENABLED { Some(Self) } else { None }
        }

        pub fn send_data(&self, _data: &[u8]) -> Result<(), &'static str> {
            if ENABLED {
                Ok(()) // Would send data
            } else {
                Err("Networking feature disabled")
            }
        }
    }

    /// Example: Const generic event system
    pub struct EventQueue<T, const CAPACITY: usize> {
        events: std::vec::Vec<T>,
    }

    impl<T, const CAPACITY: usize> EventQueue<T, CAPACITY> {
        pub const fn new() -> Self {
            Self { events: std::vec::Vec::new() }
        }

        pub fn push(&mut self, event: T) -> Result<(), T> {
            if self.events.len() >= CAPACITY {
                Err(event)
            } else {
                self.events.push(event);
                Ok(())
            }
        }

        pub fn pop(&mut self) -> Option<T> {
            self.events.pop()
        }

        pub fn len(&self) -> usize {
            self.events.len()
        }

        pub fn capacity(&self) -> usize {
            CAPACITY
        }
    }

    /// Example: Type-level state machine
    pub trait State {}
    pub struct Idle;
    pub struct Running;
    pub struct Error;

    impl State for Idle {}
    impl State for Running {}
    impl State for Error {}

    pub struct StateMachine<S: State> {
        _state: core::marker::PhantomData<S>,
    }

    impl StateMachine<Idle> {
        pub fn new() -> Self {
            Self {
                _state: core::marker::PhantomData,
            }
        }

        pub fn start(self) -> StateMachine<Running> {
            StateMachine {
                _state: core::marker::PhantomData,
            }
        }
    }

    impl StateMachine<Running> {
        pub fn stop(self) -> StateMachine<Idle> {
            StateMachine {
                _state: core::marker::PhantomData,
            }
        }

        pub fn error(self) -> StateMachine<Error> {
            StateMachine {
                _state: core::marker::PhantomData,
            }
        }
    }

    impl StateMachine<Error> {
        pub fn reset(self) -> StateMachine<Idle> {
            StateMachine {
                _state: core::marker::PhantomData,
            }
        }
    }
}
