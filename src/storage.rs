use brotli::CompressorWriter;
use brotli_decompressor::Decompressor;
use lru::LruCache;
#[cfg(feature = "custom_storage")]
use std::collections::BTreeMap;
#[cfg(feature = "custom_storage")]
use std::fs::{self, File};
#[cfg(feature = "custom_storage")]
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
#[cfg(feature = "custom_storage")]
use std::path::PathBuf;
#[cfg(feature = "custom_storage")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "custom_storage")]
use bincode;
#[cfg(feature = "custom_storage")]
use memmap2::Mmap;
#[cfg(feature = "custom_storage")]
use rayon::prelude::*;
use sled::Db;
#[cfg(not(feature = "custom_storage"))]
use std::io::{Read, Write};
#[cfg(not(feature = "custom_storage"))]
use std::sync::Mutex;

#[cfg(feature = "custom_storage")]
#[derive(Clone)]
pub struct CustomDb {
    path: PathBuf,
    memtable: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
    wal_writer: Arc<Mutex<BufWriter<File>>>,
    levels: Arc<Mutex<Vec<Vec<SSTable>>>>,
    page_cache: Arc<Mutex<lru::LruCache<String, Mmap>>>,
}

#[cfg(feature = "custom_storage")]
impl CustomDb {
    pub fn open<P: Into<PathBuf>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.into();
        fs::create_dir_all(&path)?;

        let memtable = Arc::new(Mutex::new(BTreeMap::new()));
        let wal_path = path.join("wal");
        let wal_file = File::create(&wal_path)?;
        let wal_writer = Arc::new(Mutex::new(BufWriter::new(wal_file)));

        let levels = Arc::new(Mutex::new(vec![vec![]; 7])); // 7 levels
        let page_cache = Arc::new(Mutex::new(lru::LruCache::new(std::num::NonZeroUsize::new(100).unwrap())));

        // Recover from WAL
        if wal_path.exists() {
            let wal_data = fs::read(&wal_path)?;
            let entries: Vec<(String, Vec<u8>)> = bincode::deserialize(&wal_data)?;
            for (k, v) in entries {
                memtable.lock().unwrap().insert(k, v);
            }
        }

        Ok(CustomDb {
            path,
            memtable,
            wal_writer,
            levels,
            page_cache,
        })
    }

    pub fn insert<K: Into<String>, V: Into<Vec<u8>>>(&self, key: K, value: V) -> Result<(), Box<dyn std::error::Error>> {
        let key = key.into();
        let value = value.into();

        // Write to WAL
        {
            let mut wal = self.wal_writer.lock().unwrap();
            let entry = vec![(key.clone(), value.clone())];
            let serialized = bincode::serialize(&entry)?;
            wal.write_all(&serialized)?;
            wal.flush()?;
        }

        // Insert into memtable
        self.memtable.lock().unwrap().insert(key, value);

        // Check if memtable needs flush
        if self.memtable.lock().unwrap().len() > 1000 {
            self.flush_memtable()?;
        }

        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        // Check memtable
        if let Some(value) = self.memtable.lock().unwrap().get(key) {
            return Ok(Some(value.clone()));
        }

        // Search levels
        let levels = self.levels.lock().unwrap();
        for level in &*levels {
            for sstable in level {
                if let Some(value) = sstable.get(key, &self.page_cache)? {
                    return Ok(Some(value));
                }
            }
        }

        Ok(None)
    }

    pub fn remove(&self, key: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.memtable.lock().unwrap().remove(key);
        // For simplicity, not implementing tombstone in SSTables yet
        Ok(())
    }

    fn flush_memtable(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut memtable = self.memtable.lock().unwrap();
        if memtable.is_empty() {
            return Ok(());
        }

        let entries: Vec<_> = memtable.drain().collect();
        drop(memtable); // Release lock

        let sstable = SSTable::create(&self.path, entries)?;
        self.levels.lock().unwrap()[0].push(sstable);

        // Trigger compaction if needed
        self.compact_if_needed()?;

        Ok(())
    }

    fn compact_if_needed(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut levels = self.levels.lock().unwrap();
        for i in 0..levels.len() - 1 {
            if levels[i].len() > 4 { // Threshold
                let to_compact: Vec<_> = levels[i].drain(..).collect();
                let next_level = &levels[i + 1];
                let compacted = self.compact_sstables(to_compact, next_level.clone())?;
                levels[i + 1] = compacted;
                break;
            }
        }
        Ok(())
    }

    fn compact_sstables(&self, sstables: Vec<SSTable>, next_level: Vec<SSTable>) -> Result<Vec<SSTable>, Box<dyn std::error::Error>> {
        let mut all_entries = vec![];

        // Collect all entries from sstables to compact and next level
        for sstable in sstables.iter().chain(next_level.iter()) {
            all_entries.extend(sstable.entries.iter().cloned());
        }

        // Sort and deduplicate (keep latest)
        all_entries.sort_by(|a, b| a.0.cmp(&b.0));
        let mut deduped = vec![];
        for (k, v) in all_entries {
            if deduped.last().map(|(last_k, _)| last_k != &k).unwrap_or(true) {
                deduped.push((k, v));
            } else {
                *deduped.last_mut().unwrap() = (k, v);
            }
        }

        // Create new SSTable
        Ok(vec![SSTable::create(&self.path, deduped)?])
    }
}

#[cfg(feature = "custom_storage")]
struct SSTable {
    path: PathBuf,
    index: Vec<(String, u64)>, // key -> offset
    entries: Vec<(String, Vec<u8>)>, // For simplicity, keep entries in memory; in full impl, parse from file
}

#[cfg(feature = "custom_storage")]
impl SSTable {
    fn create(path: &PathBuf, entries: Vec<(String, Vec<u8>)>) -> Result<Self, Box<dyn std::error::Error>> {
        let id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
        let file_path = path.join(format!("sstable_{}.bin", id));
        let mut file = File::create(&file_path)?;
        let mut index = vec![];

        for (key, value) in &entries {
            let offset = file.stream_position()?;
            bincode::serialize_into(&mut file, &(key, value))?;
            index.push((key.clone(), offset));
        }

        Ok(SSTable {
            path: file_path,
            index,
            entries,
        })
    }

    fn get(&self, key: &str, cache: &Arc<Mutex<lru::LruCache<String, Mmap>>>) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        if let Some(&(_, offset)) = self.index.iter().find(|(k, _)| k == key) {
            let mut cache = cache.lock().unwrap();
            if let Some(mmap) = cache.get(&self.path.to_string_lossy().to_string()) {
                let data: (String, Vec<u8>) = bincode::deserialize_from(&mmap[offset as usize..])?;
                return Ok(Some(data.1));
            } else {
                let file = File::open(&self.path)?;
                let mmap = unsafe { Mmap::map(&file)? };
                let data: (String, Vec<u8>) = bincode::deserialize_from(&mmap[offset as usize..])?;
                cache.put(self.path.to_string_lossy().to_string(), mmap);
                return Ok(Some(data.1));
            }
        }
        Ok(None)
    }
}

/// Hierarchical storage: memory (LRU), disk (sled or custom), cloud (stub).
#[cfg(feature = "custom_storage")]
pub struct HierarchicalStorage {
    memory: Mutex<LruCache<String, Vec<u8>>>,
    disk: CustomDb,
    // cloud: Placeholder for cloud storage
}

#[cfg(not(feature = "custom_storage"))]
pub struct HierarchicalStorage {
    memory: Mutex<LruCache<String, Vec<u8>>>,
    disk: Db,
    // cloud: Placeholder for cloud storage
}

impl HierarchicalStorage {
    pub fn new() -> Self {
        let memory = Mutex::new(LruCache::new(std::num::NonZeroUsize::new(1000).unwrap()));
        #[cfg(feature = "custom_storage")]
        let disk = CustomDb::open("storage/db").expect("Failed to open custom storage db");
        #[cfg(not(feature = "custom_storage"))]
        let disk = sled::open("storage/db").expect("Failed to open sled storage db");
        HierarchicalStorage { memory, disk }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        // Check memory
        if let Ok(mut mem) = self.memory.lock() {
            if let Some(compressed) = mem.get(key) {
                let mut decompressor = Decompressor::new(compressed.as_slice(), 4096);
                let mut decompressed = Vec::new();
                decompressor.read_to_end(&mut decompressed).ok()?;
                return String::from_utf8(decompressed).ok();
            }
        }
        // Check disk
        #[cfg(feature = "custom_storage")]
        let disk_result = self.disk.get(key).ok().flatten();
        #[cfg(not(feature = "custom_storage"))]
        let disk_result = self.disk.get(key).ok().flatten().map(|ivec| ivec.to_vec());
        if let Some(compressed) = disk_result {
            let mut decompressor = Decompressor::new(compressed.as_slice(), 4096);
            let mut decompressed = Vec::new();
            decompressor.read_to_end(&mut decompressed).ok()?;
            let value = String::from_utf8(decompressed).ok()?;
            // Promote to memory
            if let Ok(mut mem) = self.memory.lock() {
                mem.put(key.to_string(), compressed);
            }
            return Some(value);
        }
        // Check cloud (stub)
        None
    }

    pub fn set(&self, key: String, value: String) {
        let mut compressor = CompressorWriter::new(Vec::new(), 4096, 11, 22);
        compressor.write_all(value.as_bytes()).unwrap();
        let compressed = compressor.into_inner();

        // Set in memory
        if let Ok(mut mem) = self.memory.lock() {
            mem.put(key.clone(), compressed.clone());
        }
        // Set in disk
        #[cfg(feature = "custom_storage")]
        self.disk.insert(key, compressed).unwrap();
        #[cfg(not(feature = "custom_storage"))]
        self.disk.insert(key, compressed).unwrap();
        // Set in cloud (stub)
    }

    pub fn evict(&self, key: &str) {
        if let Ok(mut mem) = self.memory.lock() {
            mem.pop(key);
        }
        #[cfg(feature = "custom_storage")]
        self.disk.remove(key).unwrap();
        #[cfg(not(feature = "custom_storage"))]
        self.disk.remove(key).unwrap();
        // Evict from cloud (stub)
    }

    // Intelligent eviction policies (LRU handles memory, sled handles disk)
}