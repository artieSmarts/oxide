use std::collections::HashMap;
use std::sync::Arc;
use reqwest::Client;
use lru::LruCache;
use brotli::CompressorWriter;
use brotli_decompressor::Decompressor;
use std::io::{Read, Write};
#[cfg(feature = "custom_storage")]
use crate::storage::CustomDb;
#[cfg(feature = "custom_tls")]
use crate::tls::{CustomTlsConnector, CustomTlsConfig, WebpkiVerifier, TlsVersion, CipherSuite};
// use quiche::{Config, Connection}; // For future QUIC implementation

#[cfg(feature = "custom_storage")]
#[derive(Clone)]
pub struct Cache {
    memory_cache: Arc<std::sync::Mutex<LruCache<String, Vec<u8>>>>, // url -> compressed body
    disk_cache: Arc<CustomDb>,
}

#[cfg(not(feature = "custom_storage"))]
#[derive(Clone)]
pub struct Cache {
    memory_cache: Arc<std::sync::Mutex<LruCache<String, Vec<u8>>>>, // url -> compressed body
    disk_cache: Arc<sled::Db>,
}

impl Cache {
    pub fn new() -> Self {
        let memory_cache = Arc::new(std::sync::Mutex::new(LruCache::new(std::num::NonZeroUsize::new(1000).unwrap())));
        #[cfg(feature = "custom_storage")]
        let disk_cache = Arc::new(CustomDb::open("cache/db").expect("Failed to open custom disk cache"));
        #[cfg(not(feature = "custom_storage"))]
        let disk_cache = Arc::new(sled::open("cache/db").expect("Failed to open sled disk cache"));
        Cache {
            memory_cache,
            disk_cache,
        }
    }

    pub fn get(&self, url: &str) -> Option<String> {
        // Check memory first
        if let Ok(mut mem) = self.memory_cache.lock() {
            if let Some(compressed) = mem.get(url) {
                let mut decompressor = Decompressor::new(compressed.as_slice(), 4096);
                let mut decompressed = Vec::new();
                decompressor.read_to_end(&mut decompressed).ok()?;
                return String::from_utf8(decompressed).ok();
            }
        }
        // Check disk
        #[cfg(feature = "custom_storage")]
        let disk_result = self.disk_cache.get(url).ok().flatten();
        #[cfg(not(feature = "custom_storage"))]
        let disk_result = self.disk_cache.get(url).ok().flatten().map(|ivec| ivec.to_vec());
        if let Some(compressed) = disk_result {
            let mut decompressor = Decompressor::new(compressed.as_slice(), 4096);
            let mut decompressed = Vec::new();
            decompressor.read_to_end(&mut decompressed).ok()?;
            let body = String::from_utf8(decompressed).ok()?;
            // Promote to memory
            if let Ok(mut mem) = self.memory_cache.lock() {
                mem.put(url.to_string(), compressed);
            }
            return Some(body);
        }
        None
    }

    pub fn set(&self, url: String, body: String) {
        let mut compressor = CompressorWriter::new(Vec::new(), 4096, 11, 22);
        compressor.write_all(body.as_bytes()).unwrap();
        let compressed = compressor.into_inner();

        // Set in memory
        if let Ok(mut mem) = self.memory_cache.lock() {
            mem.put(url.clone(), compressed.clone());
        }
        // Set in disk
        #[cfg(feature = "custom_storage")]
        self.disk_cache.insert(url, compressed).unwrap();
        #[cfg(not(feature = "custom_storage"))]
        self.disk_cache.insert(url, compressed).unwrap();
    }
}

pub struct Networking {
    cache: Cache,
    client: Client,
}

impl Networking {
    pub fn new() -> Self {
        let client = Client::builder()
            .use_rustls_tls()
            .build()
            .expect("Failed to build HTTP client");
        Networking {
            cache: Cache::new(),
            client,
        }
    }

    pub async fn fetch_url(&self, url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(cached) = self.cache.get(url) {
            return Ok(cached);
        }

        let resp = self.client.get(url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(format!("HTTP error: {}", status).into());
        }
        let body = resp.text().await?;
        self.cache.set(url.to_string(), body.clone());
        Ok(body)
    }

    pub async fn send_request(
        &self,
        method: &str,
        url: &str,
        headers: Option<HashMap<String, String>>,
        body: Option<String>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if method == "GET" {
            return self.fetch_url(url).await;
        }

        let mut req = match method {
            "POST" => self.client.post(url),
            "PUT" => self.client.put(url),
            "DELETE" => self.client.delete(url),
            _ => self.client.request(reqwest::Method::from_bytes(method.as_bytes())?, url),
        };

        if let Some(hdrs) = headers {
            for (k, v) in hdrs {
                req = req.header(k, v);
            }
        }

        if let Some(b) = body {
            req = req.body(b);
        }

        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(format!("HTTP error: {}", status).into());
        }
        let body = resp.text().await?;
        Ok(body)
    }

    // Basic redirect handling - follow redirects manually if needed
    pub async fn fetch_with_redirects(&self, url: &str, max_redirects: usize) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let mut current_url = url.to_string();
        for _ in 0..max_redirects {
            let resp = self.client.get(&current_url).send().await?;
            if resp.status().is_redirection() {
                if let Some(location) = resp.headers().get("location") {
                    current_url = location.to_str()?.to_string();
                    continue;
                }
            }
            return resp.text().await.map_err(Into::into);
        }
        Err("Too many redirects".into())
    }

    // Placeholder for QUIC support - to be implemented
    pub async fn fetch_quic(&self, _url: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Implement QUIC using quiche
        Err("QUIC not implemented yet".into())
    }
}