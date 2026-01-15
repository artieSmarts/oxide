//! Custom reqwest HTTP client implementation with QUIC support, HTTP/3 prioritization,
//! AI-driven connection pooling, and post-quantum TLS 1.3
//! API compatible with reqwest::Client
//!
//! ## Modular Architecture
//! This implementation has been refactored into focused modules to reduce bloat:
//! - `custom_reqwest_core`: Core types, enums, and basic structures
//! - `custom_reqwest_streaming`: Async streaming and chunked transfer handling
//! - `custom_reqwest_compression`: Compression algorithms (gzip, deflate, brotli, LZW)
//! - `custom_reqwest_huffman`: Huffman coding and bit-stream processing
//! - `custom_reqwest_security`: Security validation and threat detection
//! - `custom_reqwest_network`: Network monitoring and adaptive algorithms
//! - `custom_reqwest_config`: Configuration management
//! - `custom_reqwest_pool`: Connection pooling and management

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::custom_h3::Body;
use crate::custom_h3::client::{Builder as H3ClientBuilder, Connection as H3ClientConnection};
use crate::custom_url::Url;

// Import all modular components for bloat reduction
pub use crate::custom_reqwest_compression::*;
pub use crate::custom_reqwest_config::*;
pub use crate::custom_reqwest_core::*;
pub use crate::custom_reqwest_huffman::*;
pub use crate::custom_reqwest_network::*;
pub use crate::custom_reqwest_pool::*;
pub use crate::custom_reqwest_security::*;
pub use crate::custom_reqwest_streaming::*;

/// HTTP response
#[derive(Debug)]
pub struct Response {
    pub status: StatusCode,
    pub headers: HashMap<String, String>,
    pub url: Url,
    pub version: Version,
    /// Response body with proper streaming support
    pub body: Vec<u8>,
    /// Async streaming body for large responses
    pub async_stream: Option<AsyncBodyStream>,
}

impl Response {
    /// Get response text
    pub unsafe fn text(&self) -> Result<String, Error> {
        String::from_utf8(self.body.clone()).map_err(|_| Error::Decode)
    }

    /// Get response bytes
    pub unsafe fn bytes(&self) -> &[u8] {
        &self.body
    }

    /// Deserialize response body as JSON
    pub async fn json<T>(&self) -> Result<T, Error>
    where
        T: for<'de> crate::custom_serde::Deserialize<'de>,
    {
        let json_str = String::from_utf8(self.body.clone()).map_err(|_| Error::Decode)?;
        crate::custom_serde_json::from_str(&json_str).map_err(|_| Error::Decode)
    }

    /// Check if status is success
    pub unsafe fn is_success(&self) -> bool {
        self.status >= 200 && self.status < 300
    }

    /// Convert HTTP/3 response body with compression support
    pub unsafe fn from_h3_response(
        h3_response: crate::custom_h3::Response<Body>,
        url: Url,
    ) -> Result<Self, Error> {
        let body_bytes = decompress_response_body(h3_response.body, &h3_response.headers)
            .map_err(|_| Error::Decode)?;

        Ok(Self {
            status: h3_response.status,
            headers: h3_response.headers,
            url,
            version: Version::Http3,
            body: body_bytes,
            async_stream: None,
        })
    }
}

/// HTTP request builder
#[derive(Debug)]
pub struct RequestBuilder {
    client: Client,
    method: Method,
    url: Url,
    headers: HashMap<String, String>,
    body: Option<Vec<u8>>,
    timeout: Option<Duration>,
}

impl RequestBuilder {
    /// Send the request
    pub async unsafe fn send(self) -> Result<Response, Error> {
        unsafe {
            self.client
                .execute_request(self.method, &self.url, &self.headers, self.body.as_deref())
                .await
        }
    }

    /// Set request body
    pub fn body<T: Into<Vec<u8>>>(mut self, body: T) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Set timeout
    pub unsafe fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Add header
    pub fn header<K: AsRef<str>, V: AsRef<str>>(mut self, key: K, value: V) -> Self {
        self.headers
            .insert(key.as_ref().to_string(), value.as_ref().to_string());
        self
    }

    /// Set JSON body
    pub fn json<T: crate::custom_serde::Serialize>(mut self, json: &T) -> Self {
        self.headers
            .insert("content-type".to_string(), "application/json".to_string());
        self.body = Some(crate::custom_serde_json::to_vec(json).unwrap_or_default());
        self
    }
}

/// HTTP client with advanced features
#[derive(Debug, Clone)]
pub struct Client {
    /// Connection pool with AI-driven management
    connection_pool: Arc<Mutex<ConnectionPool>>,
    /// Default headers
    default_headers: HashMap<String, String>,
    /// Timeout settings
    timeout: Duration,
    /// User agent
    user_agent: String,
    /// Whether to use HTTP/3
    use_http3: bool,
}

impl Client {
    /// Create new client
    pub unsafe fn new() -> Self {
        Self {
            connection_pool: Arc::new(Mutex::new(unsafe { ConnectionPool::new() })),
            default_headers: HashMap::new(),
            timeout: Duration::from_secs(30),
            user_agent: "custom-reqwest/1.0".to_string(),
            use_http3: true,
        }
    }

    /// Create client builder
    pub unsafe fn builder() -> ClientBuilder {
        unsafe { ClientBuilder::new() }
    }

    /// GET request
    pub fn get<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::GET, url)
    }

    /// POST request
    pub fn post<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::POST, url)
    }

    /// PUT request
    pub fn put<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::PUT, url)
    }

    /// DELETE request
    pub fn delete<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::DELETE, url)
    }

    /// HEAD request
    pub fn head<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::HEAD, url)
    }

    /// Generic request
    pub fn request<U: IntoUrl>(&self, method: Method, url: U) -> RequestBuilder {
        let url = match unsafe { url.into_url() } {
            Ok(url) => url,
            Err(_) => panic!("Invalid URL provided to request builder"),
        };
        RequestBuilder {
            client: self.clone(),
            method,
            url,
            headers: self.default_headers.clone(),
            body: None,
            timeout: Some(self.timeout),
        }
    }

    /// Execute HTTP request
    async unsafe fn execute_request(
        &self,
        method: Method,
        url: &Url,
        headers: &HashMap<String, String>,
        body: Option<&[u8]>,
    ) -> Result<Response, Error> {
        // Use modular connection pool with AI-driven selection
        let mut pool = self.connection_pool.lock().unwrap();
        let connection = unsafe {
            pool.get_connection(url)
                .await
                .map_err(|_| Error::ConnectionFailed)?
        };

        // Create HTTP/3 request with proper body handling
        let request_body = body.unwrap_or_default().to_vec();
        let mut h3_request = unsafe {
            crate::custom_h3::Request::<Vec<u8>>::new(
                method.as_str().to_string(),
                url.to_string(),
                request_body,
            )
        };
        for (k, v) in headers {
            unsafe {
                h3_request.header(k, v);
            }
        }
        if let Some(body_data) = body {
            unsafe {
                h3_request.header("content-length", &body_data.len().to_string());
            }
        }

        // Send request via HTTP/3
        let h3_response = connection.send_request(h3_request).await?;

        // Convert to Response using modular decompression
        unsafe { Response::from_h3_response(h3_response, url.clone()) }
    }

    pub fn map_err<T, E, F>(&self, _result: Result<T, E>, _f: F) -> Result<T, E>
    where
        F: FnOnce(E) -> E,
    {
        _result
    }
}

impl Default for Client {
    fn default() -> Self {
        unsafe { Self::new() }
    }
}

/// Client builder
#[derive(Debug)]
pub struct ClientBuilder {
    default_headers: HashMap<String, String>,
    timeout: Duration,
    user_agent: String,
    use_http3: bool,
}

impl ClientBuilder {
    pub unsafe fn new() -> Self {
        Self {
            default_headers: HashMap::new(),
            timeout: Duration::from_secs(30),
            user_agent: "custom-reqwest/1.0".to_string(),
            use_http3: true,
        }
    }

    pub unsafe fn default_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.default_headers = headers;
        self
    }

    pub unsafe fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub unsafe fn user_agent(mut self, user_agent: &str) -> Self {
        self.user_agent = user_agent.to_string();
        self
    }

    pub unsafe fn http3_only(mut self, enabled: bool) -> Self {
        self.use_http3 = enabled;
        self
    }

    pub unsafe fn use_rustls_tls(mut self) -> Self {
        // Post-quantum TLS 1.3 support - handled in modular components
        self
    }

    pub unsafe fn danger_accept_invalid_certs(mut self, _accept: bool) -> Self {
        self
    }

    pub unsafe fn build(self) -> Client {
        Client {
            connection_pool: Arc::new(Mutex::new(unsafe { ConnectionPool::new() })),
            default_headers: self.default_headers,
            timeout: self.timeout,
            user_agent: self.user_agent,
            use_http3: self.use_http3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = unsafe { Client::new() };
        assert_eq!(client.user_agent, "custom-reqwest/1.0");
    }

    #[test]
    fn test_request_builder() {
        let client = unsafe { Client::new() };
        let req = client
            .get("https://example.com")
            .header("user-agent", "test");
        assert_eq!(req.method, Method::GET);
    }
}
