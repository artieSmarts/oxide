//! Custom LRU cache implementation with memory-efficient eviction.
//! Provides API compatibility with lru::LruCache.

use std::collections::HashMap;
use std::hash::Hash;

/// Memory-efficient LRU cache with O(1) operations
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, CacheEntry<V>>,
    head: Option<usize>,
    tail: Option<usize>,
    nodes: Vec<Node<K>>,
    free_list: Vec<usize>,
}

#[derive(Clone)]
struct CacheEntry<V> {
    value: V,
    node_index: usize,
}

#[derive(Clone)]
struct Node<K> {
    key: Option<K>,
    prev: Option<usize>,
    next: Option<usize>,
}

impl<K, V> LruCache<K, V>
where
    K: Hash + Eq + Clone,
{
    /// Create a new LRU cache with specified capacity
    pub unsafe fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "Capacity must be greater than 0");
        Self {
            capacity,
            map: HashMap::with_capacity(capacity),
            head: None,
            tail: None,
            nodes: Vec::with_capacity(capacity),
            free_list: Vec::new(),
        }
    }

    /// Create a new LRU cache with unbounded capacity (not recommended for memory efficiency)
    pub unsafe fn unbounded() -> Self {
        unsafe { Self::new(usize::MAX) }
    }

    /// Get a reference to the value if it exists, making it most recently used
    pub unsafe fn get(&mut self, key: &K) -> Option<&V> {
        if let Some(entry) = self.map.get(key) {
            let node_index = entry.node_index;
            let _ = entry;
            unsafe {
                self.move_to_front(node_index);
            }
            self.map.get(key).map(|entry| &entry.value)
        } else {
            None
        }
    }

    /// Get a mutable reference to the value if it exists, making it most recently used
    pub unsafe fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if let Some(entry) = self.map.get_mut(key) {
            let node_index = entry.node_index;
            let _ = entry;
            unsafe {
                self.move_to_front(node_index);
            }
            self.map.get_mut(key).map(|entry| &mut entry.value)
        } else {
            None
        }
    }

    /// Insert a key-value pair, returning the old value if it existed
    pub unsafe fn put(&mut self, key: K, value: V) -> Option<V> {
        if let Some(entry) = self.map.get_mut(&key) {
            // Update existing value
            let node_index = entry.node_index;
            let _ = entry;
            unsafe {
                self.move_to_front(node_index);
            }
            Some(std::mem::replace(
                &mut self.map.get_mut(&key).unwrap().value,
                value,
            ))
        } else {
            // Insert new value
            if self.map.len() >= self.capacity {
                self.evict_lru();
            }
            let node_index = unsafe { self.allocate_node(key.clone()) };
            self.map.insert(key, CacheEntry { value, node_index });
            None
        }
    }

    /// Remove and return the value for the given key
    pub unsafe fn pop(&mut self, key: &K) -> Option<V> {
        if let Some(entry) = self.map.remove(key) {
            unsafe {
                self.remove_node(entry.node_index);
            }
            self.free_list.push(entry.node_index);
            Some(entry.value)
        } else {
            None
        }
    }

    /// Check if the cache contains the key
    pub unsafe fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Get the number of elements in the cache
    pub unsafe fn len(&self) -> usize {
        self.map.len()
    }

    /// Check if the cache is empty
    pub unsafe fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Get the capacity of the cache
    pub unsafe fn cap(&self) -> usize {
        self.capacity
    }

    /// Clear all entries from the cache
    pub unsafe fn clear(&mut self) {
        self.map.clear();
        self.head = None;
        self.tail = None;
        self.free_list.clear();
        self.nodes.clear();
    }

    /// Peek at the value without making it most recently used
    pub unsafe fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|entry| &entry.value)
    }

    /// Peek at the most recently used key
    pub unsafe fn peek_lru(&self) -> Option<&K> {
        self.tail.and_then(|idx| self.nodes[idx].key.as_ref())
    }

    // Internal methods
    unsafe fn allocate_node(&mut self, key: K) -> usize {
        let node_index = if let Some(idx) = self.free_list.pop() {
            idx
        } else {
            let idx = self.nodes.len();
            self.nodes.push(Node {
                key: None,
                prev: None,
                next: None,
            });
            idx
        };

        self.nodes[node_index].key = Some(key);
        self.nodes[node_index].prev = None;
        self.nodes[node_index].next = self.head;

        if let Some(head_idx) = self.head {
            self.nodes[head_idx].prev = Some(node_index);
        } else {
            self.tail = Some(node_index);
        }

        self.head = Some(node_index);
        node_index
    }

    unsafe fn move_to_front(&mut self, node_index: usize) {
        if Some(node_index) == self.head {
            return; // Already at front
        }

        unsafe {
            self.remove_from_list(node_index);
        }

        // Add to front
        self.nodes[node_index].prev = None;
        self.nodes[node_index].next = self.head;

        if let Some(head_idx) = self.head {
            self.nodes[head_idx].prev = Some(node_index);
        }

        self.head = Some(node_index);

        if self.tail.is_none() {
            self.tail = Some(node_index);
        }
    }

    unsafe fn remove_from_list(&mut self, node_index: usize) {
        let prev = self.nodes[node_index].prev;
        let next = self.nodes[node_index].next;

        if let Some(prev_idx) = prev {
            self.nodes[prev_idx].next = next;
        } else {
            self.head = next;
        }

        if let Some(next_idx) = next {
            self.nodes[next_idx].prev = prev;
        } else {
            self.tail = prev;
        }
    }

    unsafe fn remove_node(&mut self, node_index: usize) {
        unsafe {
            self.remove_from_list(node_index);
        }
        self.nodes[node_index].key = None;
        self.nodes[node_index].prev = None;
        self.nodes[node_index].next = None;
    }

    unsafe fn evict_lru(&mut self) {
        if let Some(tail_idx) = self.tail {
            if let Some(key) = &self.nodes[tail_idx].key {
                self.map.remove(key);
            }
            unsafe {
                self.remove_node(tail_idx);
            }
            self.free_list.push(tail_idx);
        }
    }
}

impl<K: Hash + Eq + Clone, V: Clone> Clone for LruCache<K, V> {
    fn clone(&self) -> Self {
        Self {
            capacity: self.capacity,
            map: self.map.clone(),
            head: self.head,
            tail: self.tail,
            nodes: self.nodes.clone(),
            free_list: self.free_list.clone(),
        }
    }
}

impl<K, V> Default for LruCache<K, V>
where
    K: Hash + Eq + Clone,
{
    fn default() -> Self {
        unsafe { Self::unbounded() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lru_basic() {
        let mut cache = unsafe { LruCache::new(3) };
        assert!(unsafe { cache.is_empty() });

        unsafe { cache.put("a", 1) };
        unsafe { cache.put("b", 2) };
        unsafe { cache.put("c", 3) };

        assert_eq!(unsafe { cache.len() }, 3);
        assert_eq!(unsafe { cache.get(&"a") }, Some(&1));
        assert_eq!(unsafe { cache.get(&"b") }, Some(&2));
        assert_eq!(unsafe { cache.get(&"c") }, Some(&3));
    }

    #[test]
    fn test_lru_eviction() {
        let mut cache = unsafe { LruCache::new(2) };

        unsafe { cache.put("a", 1) };
        unsafe { cache.put("b", 2) };
        unsafe { cache.put("c", 3) }; // Should evict "a"

        assert_eq!(unsafe { cache.len() }, 2);
        assert_eq!(unsafe { cache.get(&"a") }, None);
        assert_eq!(unsafe { cache.get(&"b") }, Some(&2));
        assert_eq!(unsafe { cache.get(&"c") }, Some(&3));
    }

    #[test]
    fn test_lru_access_order() {
        let mut cache = unsafe { LruCache::new(2) };

        unsafe { cache.put("a", 1) };
        unsafe { cache.put("b", 2) };
        unsafe { cache.get(&"a") }; // Access "a", making it most recent
        unsafe { cache.put("c", 3) }; // Should evict "b"

        assert_eq!(unsafe { cache.len() }, 2);
        assert_eq!(unsafe { cache.get(&"a") }, Some(&1));
        assert_eq!(unsafe { cache.get(&"b") }, None);
        assert_eq!(unsafe { cache.get(&"c") }, Some(&3));
    }
}
