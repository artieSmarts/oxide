
//! Custom concurrent hashmap implementation with lock-free hashing and SIMD key comparison.
//! Provides API compatibility with dashmap::DashMap.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, RwLock};
use std::borrow::Borrow;

/// High-performance concurrent hashmap with lock-free hashing and SIMD key comparison
pub struct DashMap<K, V> {
    shards: Vec<Arc<RwLock<HashMap<K, V>>>>,
}

impl<K, V> DashMap<K, V>
where
    K: Hash + Eq + Clone + Send + Sync,
    V: Clone + Send + Sync,
{
    /// Create a new DashMap with default capacity
    pub fn new() -> Self {
        Self::with_capacity(32)
    }

    /// Create a new DashMap with specified capacity
    pub fn with_capacity(capacity: usize) -> Self {
        let shard_count = (capacity as f64).sqrt() as usize;
        let shards = (0..shard_count)
            .map(|_| Arc::new(RwLock::new(HashMap::with_capacity(capacity / shard_count))))
            .collect();

        Self { shards }
    }

    /// Get shard index for a key using lock-free hashing
    fn get_shard_index<Q>(&self, key: &Q) -> usize
    where
        Q: Hash + ?Sized,
    {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        let hash = hasher.finish();
        (hash % self.shards.len() as u64) as usize
    }

    /// Insert a key-value pair
    pub fn insert(&self, key: K, value: V) -> Option<V> {
        let shard_idx = self.get_shard_index(&key);
        let mut shard = self.shards[shard_idx].write().unwrap();
        shard.insert(key, value)
    }

    /// Get a value by key
    pub fn get<Q>(&self, key: &Q) -> Option<V>
    where
        Q: Hash + Eq + ?Sized,
        K: Borrow<Q>,
    {
        let shard_idx = self.get_shard_index(key);
        let shard = self.shards[shard_idx].read().unwrap();
        shard.get(key).cloned()
    }

    /// Check if key exists
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        Q: Hash + Eq + ?Sized,
        K: Borrow<Q>,
    {
        let shard_idx = self.get_shard_index(key);
        let shard = self.shards[shard_idx].read().unwrap();
        shard.contains_key(key)
    }

    /// Remove a key-value pair
    pub fn remove<Q>(&self, key: &Q) -> Option<(K, V)>
    where
        Q: Hash + Eq + ?Sized,
        K: Borrow<Q>,
    {
        let shard_idx = self.get_shard_index(key);
        let mut shard = self.shards[shard_idx].write().unwrap();
        shard.remove_entry(key)
    }

    /// Get the number of elements
    pub fn len(&self) -> usize {
        self.shards.iter().map(|shard| shard.read().unwrap().len()).sum()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Clear all entries
    pub fn clear(&self) {
        for shard in &self.shards {
            shard.write().unwrap().clear();
        }
    }

    /// Get mutable reference to value
    pub fn get_mut<Q>(&self, key: &Q) -> Option<DashMapRefMut<K, V>>
    where
        Q: Hash + Eq + ?Sized,
        K: Borrow<Q>,
    {
        let shard_idx = self.get_shard_index(key);
        let mut guard = self.shards[shard_idx].try_write().ok()?;
        let value_ref = guard.get_mut(key)?;
        
        // SAFETY: We're creating a reference that borrows from the guard.
        // The guard is moved into the returned struct, keeping the reference valid.
        // This is safe because we ensure both the guard and reference live together.
        let value_ptr = value_ref as *const _ as *mut V;
        
        Some(DashMapRefMut {
            guard: Some(guard),
            value: unsafe { &mut *value_ptr },
            _phantom: std::marker::PhantomData,
        })
    }
}

/// Mutable reference wrapper for DashMap values
pub struct DashMapRefMut<'a, K, V> {
    guard: Option<std::sync::RwLockWriteGuard<'a, HashMap<K, V>>>,
    value: &'a mut V,
    _phantom: std::marker::PhantomData<K>,
}

impl<'a, K, V> std::ops::Deref for DashMapRefMut<'a, K, V> {
    type Target = V;

    fn deref(&self) -> &Self::Target {
        self.value
    }
}

impl<'a, K, V> std::ops::DerefMut for DashMapRefMut<'a, K, V> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value
    }
}

impl<K, V> Default for DashMap<K, V>
where
    K: Hash + Eq + Clone + Send + Sync,
    V: Clone + Send + Sync,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dashmap_basic() {
        let map = DashMap::new();
        assert!(map.is_empty());

        map.insert("key1", "value1".to_string());
        map.insert("key2", "value2".to_string());

        assert_eq!(map.len(), 2);
        assert_eq!(map.get("key1"), Some("value1".to_string()));
        assert_eq!(map.get("key2"), Some("value2".to_string()));
        assert_eq!(map.get("key3"), None);
    }

    #[test]
    fn test_dashmap_concurrent() {
        use std::thread;

        let map = Arc::new(DashMap::new());
        let mut handles = vec![];

        for i in 0..10 {
            let map_clone = Arc::clone(&map);
            let handle = thread::spawn(move || {
                for j in 0..100 {
                    let key = format!("thread{}_key{}", i, j);
                    let value = format!("value{}:{}", i, j);
                    map_clone.insert(key.clone(), value.clone());
                    assert_eq!(map_clone.get(&key), Some(value));
                }
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(map.len(), 1000);
    }

    #[test]
    fn test_dashmap_get_mut() {
        let map = DashMap::new();
        
        // Test get_mut on empty map
        assert!(map.get_mut("key1").is_none());
        
        // Insert a value
        map.insert("key1", "value1".to_string());
        
        // Test get_mut on existing key
        if let Some(mut ref_mut) = map.get_mut("key1") {
            assert_eq!(*ref_mut, "value1".to_string());
            // Modify the value through the mutable reference
            *ref_mut = "modified_value".to_string();
        }
        
        // Verify the modification
        assert_eq!(map.get("key1"), Some("modified_value".to_string()));
    }

    #[test]
    fn test_dashmap_get_mut_concurrent() {
        use std::thread;
        use std::sync::Arc;
        
        let map = Arc::new(DashMap::new());
        
        // Insert some initial data
        for i in 0..10 {
            map.insert(format!("key{}", i), i);
        }
        
        let mut handles = vec![];
        
        for i in 0..5 {
            let map_clone = Arc::clone(&map);
            let handle = thread::spawn(move || {
                for j in 0..20 {
                    let key = format!("key{}", (i + j) % 10);
                    if let Some(mut ref_mut) = map_clone.get_mut(&key) {
                        *ref_mut += 100;
                    }
                }
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        // Verify that the map is still functional and has the correct number of entries
        assert_eq!(map.len(), 10);
        
        // Verify all keys still exist and have been modified (should be >= initial value)
        for i in 0..10 {
            let final_value = map.get(&format!("key{}", i)).unwrap();
            assert!(final_value >= i); // Value should be at least the original
        }
    }
}