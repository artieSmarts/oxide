//! Real HTTP client implementation using reqwest
//! API compatible with original custom_reqwest interface
//!
//! This implementation replaces placeholder code with actual HTTP networking
//! using the reqwest crate for production-ready HTTP functionality.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::custom_reqwest_core::*;
use crate::custom_url::Url;

// Re-export types from core for compatibility
pub use crate::custom_reqwest_core::*;

/// HTTP response wrapper around reqwest Response
#[derive(Debug, Clone)]
pub struct Response {
    /// The underlying reqwest response
    pub inner: reqwest::Response,
    /// The original URL that was requested
    pub url: Url,
    /// Response body - lazily loaded
    body_cache: Option<Vec<u8>>,
}

impl Response {
    /// Get response text - safely handles UTF-8
    pub async fn text(&mut self) -> Result<String, Error> {
        self.inner
            .text()
            .await
            .map_err(|e| Error::from_reqwest_error(&e))
    }

    /// Get response bytes
    pub async fn bytes(&mut self) -> Result<&[u8], Error> {
        if let Some(ref cached) = self.body_cache {
            return Ok(cached.as_slice());
        }

        let bytes = self
            .inner
            .bytes()
            .await
            .map_err(|e| Error::from_reqwest_error(&e))?
            .to_vec();

        self.body_cache = Some(bytes.clone());
        Ok(bytes.as_slice())
    }

    /// Get response body as mutable bytes for backward compatibility
    pub async fn body(&mut self) -> Result<&[u8], Error> {
        self.bytes().await
    }

    /// Deserialize response body as JSON
    pub async fn json<T>(&mut self) -> Result<T, Error>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        self.inner
            .json()
            .await
            .map_err(|e| Error::from_reqwest_error(&e))
    }

    /// Check if status is success (2xx)
    pub fn is_success(&self) -> bool {
        self.inner.status().is_success()
    }

    /// Get the HTTP status code
    pub fn status(&self) -> StatusCode {
        self.inner.status().as_u16()
    }

    /// Get response headers
    pub fn headers(&self) -> &reqwest::header::HeaderMap {
        self.inner.headers()
    }

    /// Get the URL of the response
    pub fn url(&self) -> &reqwest::Url {
        self.inner.url()
    }

    /// Get the HTTP version
    pub fn version(&self) -> Version {
        match self.inner.version() {
            http::Version::HTTP_09 => Version::Http09,
            http::Version::HTTP_10 => Version::Http10,
            http::Version::HTTP_11 => Version::Http11,
            http::Version::HTTP_2 => Version::Http2,
            http::Version::HTTP_3 => Version::Http3,
            _ => Version::Http11,
        }
    }
}

impl From<(reqwest::Response, Url)> for Response {
    fn from((inner, url): (reqwest::Response, Url)) -> Self {
        Self {
            inner,
            url,
            body_cache: None,
        }
    }
}

/// HTTP request builder with reqwest backend
#[derive(Debug, Clone)]
pub struct RequestBuilder {
    client: Client,
    method: Method,
    url: Url,
    headers: HashMap<String, String>,
    body: Option<Vec<u8>>,
    timeout: Option<Duration>,
}

impl RequestBuilder {
    /// Send the request - implements actual HTTP request
    pub async fn send(mut self) -> Result<Response, Error> {
        let mut reqwest_builder = self
            .client
            .reqwest_client
            .request(self.method.to_reqwest(), self.url.to_string());

        // Add headers
        for (key, value) in &self.headers {
            reqwest_builder = reqwest_builder.header(key, value);
        }

        // Add body if present
        if let Some(body) = &self.body {
            reqwest_builder = reqwest_builder.body(body.clone());
        }

        // Add timeout if specified
        if let Some(timeout) = self.timeout {
            reqwest_builder = reqwest_builder.timeout(timeout);
        }

        // Execute the request
        let response = reqwest_builder
            .send()
            .await
            .map_err(|e| Error::from_reqwest_error(&e))?;

        Ok(Response::from((response, self.url)))
    }

    /// Set request body
    pub fn body<T: Into<Vec<u8>>>(mut self, body: T) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Set timeout
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Add header
    pub fn header<K: AsRef<str>, V: AsRef<str>>(mut self, key: K, value: V) -> Self {
        self.headers
            .insert(key.as_ref().to_string(), value.as_ref().to_string());
        self
    }

    /// Set JSON body - compatible with custom serde
    pub fn json<T: serde::Serialize>(mut self, json: &T) -> Result<Self, Error> {
        self.headers
            .insert("content-type".to_string(), "application/json".to_string());
        self.body = Some(serde_json::to_vec(json).map_err(|_| Error::Decode)?);
        Ok(self)
    }
}

/// HTTP client with real reqwest backend
#[derive(Debug, Clone)]
pub struct Client {
    /// The actual reqwest client for HTTP operations
    reqwest_client: Arc<reqwest::Client>,
    /// Default headers to include with every request
    default_headers: HashMap<String, String>,
    /// Default timeout
    timeout: Duration,
    /// User agent string
    user_agent: String,
    /// Whether to use HTTP/2 and HTTP/3
    http_versions: HttpVersions,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct HttpVersions {
    http1: bool,
    http2: bool,
    http3: bool,
}

impl Default for HttpVersions {
    fn default() -> Self {
        Self {
            http1: true,
            http2: true,
            http3: false, // Requires additional features
        }
    }
}

impl Client {
    /// Create new HTTP client with real reqwest backend
    pub fn new() -> Result<Self, Error> {
        Self::builder().build()
    }

    /// Create client builder
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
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

    /// PATCH request
    pub fn patch<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::PATCH, url)
    }

    /// OPTIONS request
    pub fn options<U: IntoUrl>(&self, url: U) -> RequestBuilder {
        self.request(Method::OPTIONS, url)
    }

    /// Generic request
    pub fn request<U: IntoUrl>(&self, method: Method, url: U) -> RequestBuilder {
        let url = match url.into_url() {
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

    /// Execute a request directly (low-level)
    pub async fn execute(
        &self,
        method: Method,
        url: &Url,
        body: Option<&[u8]>,
    ) -> Result<Response, Error> {
        let mut builder = self
            .reqwest_client
            .request(method.to_reqwest(), url.to_string());

        if let Some(body_data) = body {
            builder = builder.body(body_data.to_vec());
        }

        let response = builder
            .send()
            .await
            .map_err(|e| Error::from_reqwest_error(&e))?;

        Ok(Response::from((response, url.clone())))
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new().expect("Failed to create default HTTP client")
    }
}

/// Client builder for configuring HTTP client
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    default_headers: HashMap<String, String>,
    timeout: Duration,
    user_agent: String,
    connect_timeout: Option<Duration>,
    read_timeout: Option<Duration>,
    write_timeout: Option<Duration>,
    http_versions: HttpVersions,
    https_only: bool,
    cookie_store: bool,
    max_redirs: u32,
}

impl ClientBuilder {
    pub fn new() -> Self {
        Self {
            default_headers: HashMap::new(),
            timeout: Duration::from_secs(30),
            user_agent: "oxide-http-client/1.0".to_string(),
            connect_timeout: Some(Duration::from_secs(10)),
            read_timeout: None,
            write_timeout: None,
            http_versions: HttpVersions::default(),
            https_only: false,
            cookie_store: false,
            max_redirs: 10,
        }
    }

    pub fn default_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.default_headers = headers;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = Some(timeout);
        self
    }

    pub fn read_timeout(mut self, timeout: Duration) -> Self {
        self.read_timeout = Some(timeout);
        self
    }

    pub fn write_timeout(mut self, timeout: Duration) -> Self {
        self.write_timeout = Some(timeout);
        self
    }

    pub fn user_agent(mut self, user_agent: &str) -> Self {
        self.user_agent = user_agent.to_string();
        self
    }

    pub fn http1_only(mut self) -> Self {
        self.http_versions = HttpVersions {
            http1: true,
            http2: false,
            http3: false,
        };
        self
    }

    pub fn http2_only(mut self) -> Self {
        self.http_versions = HttpVersions {
            http1: false,
            http2: true,
            http3: false,
        };
        self
    }

    pub fn https_only(mut self, enabled: bool) -> Self {
        self.https_only = enabled;
        self
    }

    pub fn cookie_store(mut self, enabled: bool) -> Self {
        self.cookie_store = enabled;
        self
    }

    pub fn max_redirs(mut self, max: u32) -> Self {
        self.max_redirs = max;
        self
    }

    pub fn build(self) -> Result<Client, Error> {
        // Build reqwest client configuration
        let mut builder = reqwest::Client::builder()
            .timeout(self.timeout)
            .user_agent(&self.user_agent);

        // Configure timeouts
        if let Some(connect_timeout) = self.connect_timeout {
            builder = builder.connect_timeout(connect_timeout);
        }
        if let Some(read_timeout) = self.read_timeout {
            builder = builder.read_timeout(read_timeout);
        }
        if let Some(write_timeout) = self.write_timeout {
            builder = builder.write_timeout(write_timeout);
        }

        // Configure HTTP versions
        if self.http_versions.http2 {
            // HTTP/2 is enabled by default in reqwest when using TLS
        }
        // Note: HTTP/3 requires the 'http3' feature which needs quic-msn/neqo
        // For simplicity, we start with HTTP/1.1 and HTTP/2 support

        // Configure HTTPS-only mode
        if self.https_only {
            builder = builder.https_only(true);
        }

        // Configure cookie store
        if self.cookie_store {
            builder = builder.cookie_store(true);
        }

        // Configure max redirects
        builder = builder.redirect(reqwest::redirect::Policy::limited(self.max_redirs as usize));

        // Build the client
        let reqwest_client = builder.build().map_err(|e| Error::from_reqwest_error(&e))?;

        Ok(Client {
            reqwest_client: Arc::new(reqwest_client),
            default_headers: self.default_headers,
            timeout: self.timeout,
            user_agent: self.user_agent,
            http_versions: self.http_versions,
        })
    }
}

// Extension trait for converting custom Method to reqwest Method
trait ToReqwestMethod {
    fn to_reqwest(&self) -> reqwest::Method;
}

impl ToReqwestMethod for Method {
    fn to_reqwest(&self) -> reqwest::Method {
        match self {
            Method::GET => reqwest::Method::GET,
            Method::POST => reqwest::Method::POST,
            Method::PUT => reqwest::Method::PUT,
            Method::DELETE => reqwest::Method::DELETE,
            Method::HEAD => reqwest::Method::HEAD,
            Method::OPTIONS => reqwest::Method::OPTIONS,
            Method::CONNECT => reqwest::Method::CONNECT,
            Method::PATCH => reqwest::Method::PATCH,
            Method::TRACE => reqwest::Method::TRACE,
        }
    }
}

// Extension trait for converting custom Error from reqwest errors
impl Error {
    /// Convert a reqwest error to our custom error type
    pub fn from_reqwest_error(e: &reqwest::Error) -> Self {
        if e.is_timeout() {
            return Error::Timeout;
        }
        if e.is_connect() {
            return Error::ConnectionFailed;
        }
        if e.is_decode() {
            return Error::Decode;
        }
        // Check status code for more specific errors
        if let Some(status) = e.status() {
            if status.is_client_error() || status.is_server_error() {
                return Error::Network; // Use Network for HTTP errors
            }
        }
        Error::Network
    }
}

// Implement FromStr for Method for backward compatibility
impl std::str::FromStr for Method {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "GET" => Ok(Method::GET),
            "POST" => Ok(Method::POST),
            "PUT" => Ok(Method::PUT),
            "DELETE" => Ok(Method::DELETE),
            "HEAD" => Ok(Method::HEAD),
            "OPTIONS" => Ok(Method::OPTIONS),
            "CONNECT" => Ok(Method::CONNECT),
            "PATCH" => Ok(Method::PATCH),
            "TRACE" => Ok(Method::TRACE),
            _ => Err(()),
        }
    }
}

// Implement Display for Method
impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_client_creation() {
        let client = Client::new();
        assert!(client.is_ok());
        let client = client.unwrap();
        assert_eq!(client.user_agent, "oxide-http-client/1.0");
    }

    #[tokio::test]
    async fn test_get_request() {
        let client = Client::new().unwrap();

        // Test against a simple endpoint
        let response = client.get("https://httpbin.org/get").send().await;

        assert!(response.is_ok());
        let mut resp = response.unwrap();
        assert!(resp.is_success());
    }

    #[tokio::test]
    async fn test_post_request() {
        let client = Client::new().unwrap();

        let response = client
            .post("https://httpbin.org/post")
            .body("test data")
            .send()
            .await;

        assert!(response.is_ok());
        let mut resp = response.unwrap();
        assert!(resp.is_success());
    }

    #[tokio::test]
    async fn test_json_request() {
        let client = Client::new().unwrap();

        let map = serde_json::json!({
            "test": "value"
        });

        let response = client
            .post("https://httpbin.org/post")
            .json(&map)
            .unwrap()
            .send()
            .await;

        assert!(response.is_ok());
        let mut resp = response.unwrap();
        assert!(resp.is_success());
    }

    #[tokio::test]
    async fn test_error_handling() {
        let client = Client::new().unwrap();

        // Test invalid URL
        let response = client.get("not-a-valid-url").send().await;

        assert!(response.is_err());
    }
}
