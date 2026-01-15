//! Emergency Memory Safety Checkpoint
//! Provides comprehensive bounds checking and memory safety for universal model operations

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::error_unified::OxideError;

/// Memory safety configuration
#[derive(Debug, Clone)]
pub struct MemorySafetyConfig {
    pub enable_bounds_checking: bool,
    pub enable_overflow_protection: bool,
    pub max_buffer_size: usize,
    pub enable_performance_monitoring: bool,
    pub strict_mode: bool,
    pub enable_compile_time_checks: bool,
}

/// Memory operation types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryOperation {
    SliceAccess,
    BufferRead,
    BufferWrite,
    ArrayIndex,
    StringOperation,
    HashOperation,
    Serialization,
    Deserialization,
}

/// Memory safety violation types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemorySafetyViolation {
    BufferOverflow { operation: MemoryOperation, size: usize, limit: usize },
    IndexOutOfBounds { operation: MemoryOperation, index: usize, size: usize },
    NullPointerAccess { operation: MemoryOperation },
    InvalidLength { operation: MemoryOperation, length: usize, expected: Option<usize> },
    TypeMismatch { operation: MemoryOperation, expected: String, actual: String },
}

/// Safe memory operation result
#[derive(Debug, Clone)]
pub struct SafeMemoryResult<T> {
    pub data: T,
    pub operation_time_ms: f64,
    pub bounds_checked: bool,
    pub safety_violations: Vec<MemorySafetyViolation>,
}

/// Memory safety statistics
#[derive(Debug, Clone, Default)]
pub struct MemorySafetyStats {
    pub total_operations: u64,
    pub safe_operations: u64,
    pub violations_detected: u64,
    pub avg_operation_time_ms: f64,
    pub max_operation_time_ms: f64,
    pub last_violation: Option<MemorySafetyViolation>,
    pub operation_counts: HashMap<MemoryOperation, u64>,
}

/// Emergency Memory Safety Checkpoint
pub struct MemorySafetyCheckpoint {
    config: MemorySafetyConfig,
    stats: Arc<Mutex<MemorySafetyStats>>,
    violation_callbacks: Arc<Mutex<HashMap<String, Box<dyn Fn(MemorySafetyViolation) + Send + Sync>>>>,
}

impl MemorySafetyCheckpoint {
    /// Create a new memory safety checkpoint
    pub fn new(config: MemorySafetyConfig) -> Self {
        Self {
            config,
            stats: Arc::new(Mutex::new(MemorySafetyStats::default())),
            violation_callbacks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Safe slice access with bounds checking
    pub fn safe_slice_access<T>(&self, data: &[T], index: usize, operation: MemoryOperation) -> Result<&T, OxideError> {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // Bounds checking
        if self.config.enable_bounds_checking {
            if index >= data.len() {
                let violation = MemorySafetyViolation::IndexOutOfBounds {
                    operation,
                    index,
                    size: data.len(),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Index out of bounds: {} >= {} in {:?}",
                    index, data.len(), operation
                )));
            }
        }

        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(&data[index])
    }

    /// Safe slice access with mutable reference
    pub fn safe_slice_access_mut<T>(
        &self,
        data: &mut [T],
        index: usize,
        operation: MemoryOperation,
    ) -> Result<&mut T, OxideError> {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // Bounds checking
        if self.config.enable_bounds_checking {
            if index >= data.len() {
                let violation = MemorySafetyViolation::IndexOutOfBounds {
                    operation,
                    index,
                    size: data.len(),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Index out of bounds: {} >= {} in {:?}",
                    index, data.len(), operation
                )));
            }
        }

        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(&mut data[index])
    }

    /// Safe buffer read with size validation
    pub fn safe_buffer_read(
        &self,
        buffer: &[u8],
        offset: usize,
        length: usize,
        operation: MemoryOperation,
    ) -> Result<&[u8], OxideError> {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // Size validation
        if self.config.enable_bounds_checking {
            if offset >= buffer.len() {
                let violation = MemorySafetyViolation::IndexOutOfBounds {
                    operation,
                    index: offset,
                    size: buffer.len(),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Buffer offset out of bounds: {} >= {}",
                    offset, buffer.len()
                )));
            }

            if offset + length > buffer.len() {
                let violation = MemorySafetyViolation::BufferOverflow {
                    operation,
                    size: offset + length,
                    limit: buffer.len(),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Buffer overflow: {} + {} > {}",
                    offset, length, buffer.len()
                )));
            }

            // Check against maximum buffer size
            if length > self.config.max_buffer_size {
                let violation = MemorySafetyViolation::BufferOverflow {
                    operation,
                    size: length,
                    limit: self.config.max_buffer_size,
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Buffer size exceeds maximum: {} > {}",
                    length, self.config.max_buffer_size
                )));
            }
        }

        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(&buffer[offset..offset + length])
    }

    /// Safe string operation with validation
    pub fn safe_string_operation<F, R>(
        &self,
        input: &str,
        operation: MemoryOperation,
        operation_fn: F,
    ) -> Result<R, OxideError>
    where
        F: Fn(&str) -> Result<R, OxideError>,
    {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // String length validation
        if self.config.enable_bounds_checking {
            if input.len() > self.config.max_buffer_size {
                let violation = MemorySafetyViolation::BufferOverflow {
                    operation,
                    size: input.len(),
                    limit: self.config.max_buffer_size,
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "String length exceeds maximum: {} > {}",
                    input.len(), self.config.max_buffer_size
                )));
            }

            // Check for null bytes (potential security issue)
            if input.contains('\0') {
                let violation = MemorySafetyViolation::InvalidLength {
                    operation,
                    length: input.len(),
                    expected: None,
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(
                    "String contains null bytes".to_string()
                ));
            }
        }

        // Perform the actual operation
        let result = operation_fn(input)?;
        
        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(result)
    }

    /// Safe hash operation with bounds checking
    pub fn safe_hash_operation<F, R>(
        &self,
        data: &[u8],
        operation: MemoryOperation,
        operation_fn: F,
    ) -> Result<R, OxideError>
    where
        F: Fn(&[u8]) -> Result<R, OxideError>,
    {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // Data size validation
        if self.config.enable_bounds_checking {
            if data.is_empty() {
                let violation = MemorySafetyViolation::InvalidLength {
                    operation,
                    length: 0,
                    expected: Some(1),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(
                    "Cannot perform hash operation on empty data".to_string()
                ));
            }

            if data.len() > self.config.max_buffer_size {
                let violation = MemorySafetyViolation::BufferOverflow {
                    operation,
                    size: data.len(),
                    limit: self.config.max_buffer_size,
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Data size exceeds maximum for hash operation: {} > {}",
                    data.len(), self.config.max_buffer_size
                )));
            }
        }

        // Perform the hash operation
        let result = operation_fn(data)?;
        
        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(result)
    }

    /// Safe array conversion with length validation
    pub fn safe_array_conversion<T, const N: usize>(
        &self,
        slice: &[T],
        operation: MemoryOperation,
    ) -> Result<[T; N], OxideError>
    where
        T: Copy + Default,
    {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // Length validation
        if self.config.enable_bounds_checking {
            if slice.len() < N {
                let violation = MemorySafetyViolation::InvalidLength {
                    operation,
                    length: slice.len(),
                    expected: Some(N),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Slice too short for array conversion: {} < {}",
                    slice.len(), N
                )));
            }
        }

        // Safe conversion
        let mut array = [T::default(); N];
        for (i, &item) in slice.iter().enumerate().take(N) {
            array[i] = item;
        }

        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(array)
    }

    /// Safe byte slice to integer conversion
    pub fn safe_bytes_to_integer<T>(
        &self,
        bytes: &[u8],
        operation: MemoryOperation,
    ) -> Result<T, OxideError>
    where
        T: FromBytes,
    {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        let mut violations = Vec::new();

        // Size validation
        let expected_size = T::SIZE;
        if self.config.enable_bounds_checking {
            if bytes.len() < expected_size {
                let violation = MemorySafetyViolation::InvalidLength {
                    operation,
                    length: bytes.len(),
                    expected: Some(expected_size),
                };
                violations.push(violation.clone());
                self.record_violation(violation);
                return Err(OxideError::Security(format!(
                    "Insufficient bytes for conversion: {} < {}",
                    bytes.len(), expected_size
                )));
            }
        }

        // Safe conversion
        let result = T::from_bytes_safe(bytes, expected_size)?;
        
        // Update statistics
        self.record_operation(operation, start_time, violations.is_empty());

        Ok(result)
    }

    /// Register a violation callback
    pub fn register_violation_callback<F>(&self, name: String, callback: F)
    where
        F: Fn(MemorySafetyViolation) + Send + Sync + 'static,
    {
        let mut callbacks = self.violation_callbacks.lock().unwrap();
        callbacks.insert(name, Box::new(callback));
    }

    /// Get memory safety statistics
    pub fn get_stats(&self) -> MemorySafetyStats {
        self.stats.lock().unwrap().clone()
    }

    /// Reset statistics
    pub fn reset_stats(&self) {
        let mut stats = self.stats.lock().unwrap();
        *stats = MemorySafetyStats::default();
    }

    /// Record a memory safety violation
    fn record_violation(&self, violation: MemorySafetyViolation) {
        // Update statistics
        {
            let mut stats = self.stats.lock().unwrap();
            stats.violations_detected += 1;
            stats.last_violation = Some(violation.clone());
        }

        // Execute callbacks
        let callbacks = self.violation_callbacks.lock().unwrap();
        for callback in callbacks.values() {
            callback(violation.clone());
        }
    }

    /// Record operation statistics
    fn record_operation(&self, operation: MemoryOperation, start_time: Option<Instant>, successful: bool) {
        let mut stats = self.stats.lock().unwrap();
        stats.total_operations += 1;
        stats.operation_counts.entry(operation.clone()).and_modify(|count| *count += 1).or_insert(1);
        
        if successful {
            stats.safe_operations += 1;
        }

        // Update timing statistics
        if let Some(start) = start_time {
            let duration = start.elapsed();
            let duration_ms = duration.as_secs_f64() * 1000.0;
            
            if stats.total_operations == 1 {
                stats.avg_operation_time_ms = duration_ms;
                stats.max_operation_time_ms = duration_ms;
            } else {
                stats.max_operation_time_ms = stats.max_operation_time_ms.max(duration_ms);
                stats.avg_operation_time_ms = 
                    (stats.avg_operation_time_ms * (stats.total_operations - 1) as f64 + duration_ms) /
                    stats.total_operations as f64;
            }
        }
    }
}

/// Trait for types that can be safely converted from bytes
pub trait FromBytes: Sized {
    const SIZE: usize;
    
    fn from_bytes_safe(bytes: &[u8], size: usize) -> Result<Self, OxideError>;
}

/// Safe byte conversion implementations
impl FromBytes for u8 {
    const SIZE: usize = 1;
    
    fn from_bytes_safe(bytes: &[u8], _size: usize) -> Result<Self, OxideError> {
        Ok(bytes[0])
    }
}

impl FromBytes for u16 {
    const SIZE: usize = 2;
    
    fn from_bytes_safe(bytes: &[u8], size: usize) -> Result<Self, OxideError> {
        if size < Self::SIZE {
            return Err(OxideError::Security("Insufficient bytes for u16".to_string()));
        }
        
        let mut result = 0u16;
        result |= (bytes[0] as u16) << 0;
        result |= (bytes[1] as u16) << 8;
        Ok(result)
    }
}

impl FromBytes for u32 {
    const SIZE: usize = 4;
    
    fn from_bytes_safe(bytes: &[u8], size: usize) -> Result<Self, OxideError> {
        if size < Self::SIZE {
            return Err(OxideError::Security("Insufficient bytes for u32".to_string()));
        }
        
        let mut result = 0u32;
        result |= (bytes[0] as u32) << 0;
        result |= (bytes[1] as u32) << 8;
        result |= (bytes[2] as u32) << 16;
        result |= (bytes[3] as u32) << 24;
        Ok(result)
    }
}

impl FromBytes for u64 {
    const SIZE: usize = 8;
    
    fn from_bytes_safe(bytes: &[u8], size: usize) -> Result<Self, OxideError> {
        if size < Self::SIZE {
            return Err(OxideError::Security("Insufficient bytes for u64".to_string()));
        }
        
        let mut result = 0u64;
        result |= (bytes[0] as u64) << 0;
        result |= (bytes[1] as u64) << 8;
        result |= (bytes[2] as u64) << 16;
        result |= (bytes[3] as u64) << 24;
        result |= (bytes[4] as u64) << 32;
        result |= (bytes[5] as u64) << 40;
        result |= (bytes[6] as u64) << 48;
        result |= (bytes[7] as u64) << 56;
        Ok(result)
    }
}

/// Memory safety guard for automatic bounds checking
pub struct MemorySafetyGuard<'a, T> {
    checkpoint: &'a MemorySafetyCheckpoint,
    data: &'a [T],
    operation: MemoryOperation,
}

impl<'a, T> MemorySafetyGuard<'a, T> {
    pub fn new(checkpoint: &'a MemorySafetyCheckpoint, data: &'a [T], operation: MemoryOperation) -> Self {
        Self {
            checkpoint,
            data,
            operation,
        }
    }

    pub fn safe_index(&self, index: usize) -> Result<&T, OxideError> {
        self.checkpoint.safe_slice_access(self.data, index, self.operation)
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Default for MemorySafetyConfig {
    fn default() -> Self {
        Self {
            enable_bounds_checking: true,
            enable_overflow_protection: true,
            max_buffer_size: 10_000_000, // 10MB
            enable_performance_monitoring: true,
            strict_mode: false,
            enable_compile_time_checks: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_slice_access() {
        let config = MemorySafetyConfig::default();
        let checkpoint = MemorySafetyCheckpoint::new(config);
        
        let data = vec![1, 2, 3, 4, 5];
        
        // Valid access
        let result = checkpoint.safe_slice_access(&data, 2, MemoryOperation::SliceAccess);
        assert!(result.is_ok());
        assert_eq!(*result.unwrap(), 3);
        
        // Invalid access (out of bounds)
        let result = checkpoint.safe_slice_access(&data, 10, MemoryOperation::SliceAccess);
        assert!(result.is_err());
    }

    #[test]
    fn test_safe_buffer_read() {
        let config = MemorySafetyConfig::default();
        let checkpoint = MemorySafetyCheckpoint::new(config);
        
        let buffer = vec![1, 2, 3, 4, 5, 6, 7, 8];
        
        // Valid read
        let result = checkpoint.safe_buffer_read(&buffer, 2, 3, MemoryOperation::BufferRead);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), &[3, 4, 5]);
        
        // Invalid read (out of bounds)
        let result = checkpoint.safe_buffer_read(&buffer, 6, 5, MemoryOperation::BufferRead);
        assert!(result.is_err());
    }

    #[test]
    fn test_safe_array_conversion() {
        let config = MemorySafetyConfig::default();
        let checkpoint = MemorySafetyCheckpoint::new(config);
        
        let data = vec![1, 2, 3, 4, 5];
        
        // Valid conversion
        let result = checkpoint.safe_array_conversion::<u32, 4>(&data, MemoryOperation::ArrayIndex);
        assert!(result.is_ok());
        
        // Invalid conversion (insufficient data)
        let result = checkpoint.safe_array_conversion::<u32, 10>(&data, MemoryOperation::ArrayIndex);
        assert!(result.is_err());
    }

    #[test]
    fn test_safe_bytes_to_integer() {
        let config = MemorySafetyConfig::default();
        let checkpoint = MemorySafetyCheckpoint::new(config);
        
        let bytes = vec![0x12, 0x34, 0x56, 0x78];
        
        // Valid conversion
        let result = checkpoint.safe_bytes_to_integer::<u32>(&bytes, MemoryOperation::HashOperation);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0x78563412); // Little-endian
        
        // Invalid conversion (insufficient bytes)
        let bytes = vec![0x12, 0x34];
        let result = checkpoint.safe_bytes_to_integer::<u64>(&bytes, MemoryOperation::HashOperation);
        assert!(result.is_err());
    }

    #[test]
    fn test_memory_safety_stats() {
        let config = MemorySafetyConfig::default();
        let checkpoint = MemorySafetyCheckpoint::new(config);
        
        let data = vec![1, 2, 3];
        
        // Perform some operations
        let _ = checkpoint.safe_slice_access(&data, 1, MemoryOperation::SliceAccess);
        let _ = checkpoint.safe_buffer_read(&data, 0, 2, MemoryOperation::BufferRead);
        
        let stats = checkpoint.get_stats();
        assert_eq!(stats.total_operations, 2);
        assert_eq!(stats.safe_operations, 2);
        assert_eq!(stats.violations_detected, 0);
    }
}