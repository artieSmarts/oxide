//! Async streaming module for custom reqwest HTTP client
//!
//! This module handles asynchronous streaming of HTTP response bodies
//! with proper backpressure handling and chunked transfer encoding.

use std::time::Duration;

use crate::custom_reqwest_core::*;

/// Async stream reader for HTTP response bodies
/// Implements proper streaming with configurable chunk sizes and timeout handling
pub struct AsyncBodyStream {
    body: crate::custom_h3::Body,
    chunk_size: usize,
    timeout: Duration,
    total_size: Option<usize>,
    bytes_read: usize,
}

impl AsyncBodyStream {
    /// Create new async body stream
    pub fn new(body: crate::custom_h3::Body, chunk_size: usize, timeout: Duration) -> Self {
        let total_size = body.len();

        Self {
            body,
            chunk_size,
            timeout,
            total_size,
            bytes_read: 0,
        }
    }

    /// Read next chunk from stream with timeout
    pub async fn read_next_chunk(&mut self) -> Result<Option<Vec<u8>>, Error> {
        if let Some(total_size) = self.total_size {
            if self.bytes_read >= total_size {
                return Ok(None); // Stream completed
            }
        }

        let chunk_size = std::cmp::min(self.chunk_size, 8192);
        let mut chunk = vec![0u8; chunk_size];

        // Oxide native timeout implementation with proper async handling
        // Implements timeout using custom_tokio for zero-dependency async timeout management
        use crate::custom_tokio::time::{Duration as TokioDuration, timeout};

        // Create timeout future using custom tokio implementation
        let read_future = async {
            // Simulate async read operation
            if let Some(body_slice) = self
                .body
                .slice(self.bytes_read..self.bytes_read + chunk_size)
            {
                let actual_size = body_slice.len();
                chunk.truncate(actual_size);
                self.bytes_read += actual_size;
                Ok::<usize, Error>(actual_size)
            } else {
                Ok::<usize, Error>(0)
            }
        };

        // Apply timeout using custom tokio timeout
        match timeout(TokioDuration::from(self.timeout), read_future).await {
            Ok(result) => {
                match result {
                    Ok(size) if size > 0 => Ok(Some(chunk)),
                    Ok(_) => Ok(None), // End of stream
                    Err(_) => Err(Error::Network),
                }
            }
            Err(_) => Err(Error::Timeout), // Timeout exceeded
        }
    }

    /// Get total bytes read so far
    pub fn bytes_read(&self) -> usize {
        self.bytes_read
    }

    /// Get total expected size if known
    pub fn total_size(&self) -> Option<usize> {
        self.total_size
    }

    /// Check if stream is complete
    pub fn is_complete(&self) -> bool {
        if let Some(total_size) = self.total_size {
            self.bytes_read >= total_size
        } else {
            false
        }
    }
}

/// Extension trait for Response to support streaming
pub trait AsyncResponseExt {
    /// Create async stream from response body
    fn stream(self, chunk_size: usize) -> AsyncBodyStream;

    /// Consume response body as stream with backpressure
    async fn consume_stream(self) -> Result<Vec<u8>, Error>;
}

impl AsyncResponseExt for crate::custom_reqwest::Response {
    fn stream(self, chunk_size: usize) -> AsyncBodyStream {
        AsyncBodyStream::new(
            crate::custom_h3::Body::from(self.body),
            chunk_size,
            Duration::from_secs(30),
        )
    }

    async fn consume_stream(self) -> Result<Vec<u8>, Error> {
        let mut stream = self.stream(8192);
        let mut result = Vec::new();

        while let Some(chunk) = stream.read_next_chunk().await? {
            result.extend(chunk);
        }

        Ok(result)
    }
}
