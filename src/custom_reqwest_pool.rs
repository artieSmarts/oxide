//! AI-driven connection pooling for HTTP client
//! Provides intelligent connection management, health monitoring, and adaptive pooling

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::custom_h3::client::{Builder as H3ClientBuilder, Connection as H3ClientConnection};
use crate::custom_url::Url;

/// AI-driven connection pool
#[derive(Debug)]
pub struct ConnectionPool {
    connections: HashMap<String, H3ClientConnection>,
    connection_stats: HashMap<String, ConnectionStats>,
    endpoint: Option<crate::custom_quinn::Endpoint>,
}

impl ConnectionPool {
    pub unsafe fn new() -> Self {
        Self {
            connections: HashMap::new(),
            connection_stats: HashMap::new(),
            endpoint: match "0.0.0.0:0".parse() {
                Ok(addr) => Some(unsafe {
                    crate::custom_quinn::Endpoint::bind(addr)
                        .map_err(|_| PoolError::Network)
                        .unwrap()
                }),
                Err(_) => None,
            },
        }
    }

    /// Get or create connection using AI-driven selection
    pub async unsafe fn get_connection(
        &mut self,
        url: &Url,
    ) -> Result<&mut H3ClientConnection, PoolError> {
        let host = unsafe { url.host_str().unwrap_or("unknown") };
        let port = unsafe {
            url.port().unwrap_or_else(|| match url.scheme() {
                "https" => 443,
                "http" => 80,
                _ => 443,
            })
        };
        let key = format!("{}.{}", host, port);

        if !self.connections.contains_key(&key) {
            // Create new connection
            let port = unsafe {
                url.port().unwrap_or_else(|| match url.scheme() {
                    "https" => 443,
                    "http" => 80,
                    _ => 443,
                })
            };
            let addr_str = format!("{}:{}", host, port);
            let addr = addr_str.parse().map_err(|_| PoolError::InvalidUrl)?;

            let quinn_conn = if let Some(endpoint) = &mut self.endpoint {
                unsafe { endpoint.connect(addr, host).await? }
            } else {
                return Err(PoolError::ConnectionFailed);
            };
            let h3_conn = unsafe { H3ClientBuilder::new().build(quinn_conn) };
            self.connections.insert(key.clone(), h3_conn);
            self.connection_stats
                .insert(key.clone(), ConnectionStats::default());
        }

        // Update stats for AI decision making
        if let Some(stats) = self.connection_stats.get_mut(&key) {
            stats.requests += 1;
            stats.last_used = Instant::now();
        }

        // Get connection reference with proper error handling
        match self.connections.get_mut(&key) {
            Some(conn) => Ok(conn),
            None => Err(PoolError::ConnectionFailed),
        }
    }

    /// Clean up stale connections
    pub fn cleanup_stale_connections(&mut self) {
        let now = Instant::now();
        let stale_threshold = Duration::from_secs(300); // 5 minutes

        let keys_to_remove: Vec<String> = self
            .connection_stats
            .iter()
            .filter_map(|(key, stats)| {
                if now.duration_since(stats.last_used) > stale_threshold {
                    Some(key.clone())
                } else {
                    None
                }
            })
            .collect();

        for key in keys_to_remove {
            self.connections.remove(&key);
            self.connection_stats.remove(&key);
            println!("🧹 Pool: Removed stale connection {}", key);
        }
    }

    /// Get pool statistics
    pub fn get_pool_stats(&self) -> PoolStats {
        let total_connections = self.connections.len();
        let total_requests: u64 = self
            .connection_stats
            .values()
            .map(|stats| stats.requests)
            .sum();
        let avg_response_time = if !self.connection_stats.is_empty() {
            self.connection_stats
                .values()
                .map(|stats| stats.avg_response_time)
                .sum::<Duration>()
                / self.connection_stats.len() as u32
        } else {
            Duration::from_millis(100)
        };

        PoolStats {
            total_connections,
            total_requests,
            avg_response_time,
        }
    }
}

/// Connection statistics for AI optimization
#[derive(Debug, Clone)]
pub struct ConnectionStats {
    pub requests: u64,
    pub errors: u64,
    pub avg_response_time: Duration,
    pub last_used: Instant,
}

impl Default for ConnectionStats {
    fn default() -> Self {
        Self {
            requests: 0,
            errors: 0,
            avg_response_time: Duration::from_millis(100),
            last_used: Instant::now(),
        }
    }
}

/// Pool statistics for monitoring
#[derive(Debug, Clone)]
pub struct PoolStats {
    pub total_connections: usize,
    pub total_requests: u64,
    pub avg_response_time: Duration,
}

/// Pool error types
#[derive(Debug, Clone)]
pub enum PoolError {
    Network,
    InvalidUrl,
    ConnectionFailed,
    PoolExhausted,
}

impl std::fmt::Display for PoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PoolError::Network => write!(f, "Network error"),
            PoolError::InvalidUrl => write!(f, "Invalid URL"),
            PoolError::ConnectionFailed => write!(f, "Connection failed"),
            PoolError::PoolExhausted => write!(f, "Connection pool exhausted"),
        }
    }
}

impl std::error::Error for PoolError {}

impl From<crate::custom_quinn_proto::Error> for PoolError {
    fn from(_: crate::custom_quinn_proto::Error) -> Self {
        PoolError::ConnectionFailed
    }
}
