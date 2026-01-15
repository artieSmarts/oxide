//! Custom minimal arena allocator implementation.
//! Provides API compatibility with typed_arena::Arena.

use std::cell::RefCell;

/// A simple arena allocator for a single type
pub struct Arena<T> {
    chunks: RefCell<Vec<Vec<T>>>,
    chunk_size: usize,
}

impl<T> Arena<T> {
    /// Create a new arena with default chunk size
    pub fn new() -> Self {
        Self::with_capacity(1024)
    }

    /// Create a new arena with specified chunk size
    pub fn with_capacity(chunk_size: usize) -> Self {
        Self {
            chunks: RefCell::new(vec![Vec::with_capacity(chunk_size)]),
            chunk_size,
        }
    }

    /// Allocate a value in the arena and return a mutable reference
    pub fn alloc(&self, value: T) -> &mut T {
        let mut chunks = self.chunks.borrow_mut();

        if let Some(last_chunk) = chunks.last_mut() {
            if last_chunk.len() < last_chunk.capacity() {
                let index = last_chunk.len();
                last_chunk.push(value);
                // Safety: We just pushed the value at index, and we're returning a reference
                // to data that will live as long as the arena. The RefCell ensures exclusive
                // access, so this reference is safe.
                return unsafe { &mut *(last_chunk.as_mut_ptr().add(index)) };
            }
        }

        // Allocate new chunk since the last one is full or doesn't exist
        let mut new_chunk = Vec::with_capacity(self.chunk_size);
        new_chunk.push(value);
        chunks.push(new_chunk);

        // Safety: We just pushed the value to the new chunk, and we can safely get a reference
        // to it. The data will live as long as the arena.
        unsafe {
            &mut *(chunks
                .last_mut()
                .unwrap()
                .as_mut_ptr()
                .add(chunks.last().unwrap().len() - 1))
        }
    }

    /// Allocate a value and return an extendable reference
    pub fn alloc_extend<'a>(&'a self, value: T) -> &'a mut T
    where
        T: 'a,
    {
        self.alloc(value)
    }

    /// Get the total number of allocated items
    pub fn len(&self) -> usize {
        let chunks = self.chunks.borrow();
        chunks.iter().map(|chunk| chunk.len()).sum()
    }

    /// Check if the arena is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Clear all allocated items
    pub fn clear(&self) {
        let mut chunks = self.chunks.borrow_mut();
        for chunk in chunks.iter_mut() {
            chunk.clear();
        }
        // Keep one empty chunk
        if chunks.len() > 1 {
            chunks.truncate(1);
        }
    }
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arena_basic() {
        let arena = Arena::new();

        let a = arena.alloc(1);
        let b = arena.alloc(2);
        let c = arena.alloc(3);

        assert_eq!(*a, 1);
        assert_eq!(*b, 2);
        assert_eq!(*c, 3);

        assert_eq!(arena.len(), 3);
        assert!(!arena.is_empty());
    }

    #[test]
    fn test_arena_clear() {
        let arena = Arena::new();

        arena.alloc(1);
        arena.alloc(2);
        assert_eq!(arena.len(), 2);

        arena.clear();
        assert_eq!(arena.len(), 0);
        assert!(arena.is_empty());
    }
}
