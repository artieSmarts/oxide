//! Real rustls module for TLS functionality
//! Replaces placeholder implementation with actual rustls TLS 1.3 support

use rustls::RootCertStore;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use std::sync::Arc;

// Re-export rustls types for compatibility
pub use rustls::ClientConfig;
pub use rustls::ServerConfig;
pub use rustls::SupportedProtocolVersion;

// TLS versions
pub mod version {
    use rustls::version;

    pub const TLS13: &'static version::SupportedProtocolVersion = &version::TLS13;
    pub const TLS12: &'static version::SupportedProtocolVersion = &version::TLS12;
}

// Certificate types
pub type CertificateDer<'a> = CertificateDer<'a>;
pub type PrivateKeyDer<'a> = PrivateKeyDer<'a>;
pub type ServerName = ServerName;
pub type UnixTime = UnixTime;

// Root certificate store for validation
pub struct RootCertStore(pub Arc<RootCertStore>);

impl RootCertStore {
    /// Create a new empty root cert store
    pub fn empty() -> Self {
        Self(Arc::new(RootCertStore::empty_impl()))
    }

    fn empty_impl() -> RootCertStore {
        RootCertStore::from(EmptyRootCertStore {})
    }

    /// Add trust anchors from webpki-roots
    pub fn add_trust_anchors_from_webpki(&mut self) {
        let trust_anchors = webpki_roots::TLS_SERVER_ROOTS
            .iter()
            .map(|ta| ta.to_owned())
            .collect();
        let root_store = RootCertStore::from_iter(trust_anchors);
        self.0 = Arc::new(root_store);
    }

    /// Load root certificates from PEM file
    pub fn add_pem_file(&mut self, pem_data: &[u8]) -> Result<(), std::io::Error> {
        use rustls_pemfile::certs;
        let certificates = certs(pem_data)?;
        let root_store =
            RootCertStore::from_iter(certificates.into_iter().map(CertificateDer::from));
        self.0 = Arc::new(root_store);
        Ok(())
    }
}

impl From<EmptyRootCertStore> for RootCertStore {
    fn from(_: EmptyRootCertStore) -> Self {
        Self(Arc::new(RootCertStore::empty()))
    }
}

impl FromIterator<CertificateDer<'static>> for RootCertStore {
    fn from_iter<I: IntoIterator<Item = CertificateDer<'static>>>(iter: I) -> Self {
        let mut store = RootCertStore::empty_impl();
        for cert in iter {
            store.0.add(cert).unwrap();
        }
        Self(Arc::new(store.0))
    }
}

impl Clone for RootCertStore {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

// Placeholder for empty root cert store (rustls doesn't have this directly)
struct EmptyRootCertStore {}

impl Default for EmptyRootCertStore {
    fn default() -> Self {
        Self {}
    }
}

impl rustls::server::ResolvesServerCert for EmptyRootCertStore {
    fn resolve(
        &self,
        _client_hello: rustls::server::ClientHello<'_>,
    ) -> Option<rustls::server::CertifiedKey> {
        None
    }
}

impl rustls::client::ResolvesClientCert for EmptyRootCertStore {
    fn resolve(
        &self,
        _acceptable_issuers: &[&[u8]],
        _signature_algorithms: &[rustls::SignatureScheme],
    ) -> Option<rustls::client::CertifiedKey> {
        None
    }

    fn has_certs(&self) -> bool {
        false
    }
}

/// Create a default client configuration with TLS 1.3 support
pub fn create_client_config() -> ClientConfig {
    let mut config = ClientConfig::builder()
        .with_safe_defaults()
        .with_root_certificates({
            let mut store = RootCertStore::empty();
            store.add_trust_anchors_from_webpki();
            store
        })
        .with_no_client_auth();

    // Enable only TLS 1.3 and TLS 1.2 for modern security
    config.max_protocol_version = Some(rustls::version::TLS13.version);
    config.min_protocol_version = Some(rustls::version::TLS12.version);

    config
}

/// Create a default server configuration
pub fn create_server_config() -> ServerConfig {
    let mut config = ServerConfig::builder()
        .with_safe_defaults()
        .with_no_client_auth();

    // Enable only TLS 1.3 and TLS 1.2 for modern security
    config.max_protocol_version = Some(rustls::version::TLS13.version);
    config.min_protocol_version = Some(rustls::version::TLS12.version);

    config
}

// Client module for compatibility
pub mod client {
    pub use rustls::client::WebPkiServerVerifier;
    pub type ServerVerifier = rustls::client::WebPkiServerVerifier;
}

// Crypto module for compatibility
pub mod crypto {
    pub use rustls::crypto;

    pub mod ring {
        // ring compatibility - we use rustls's built-in crypto
        pub use rustls::crypto::ring as provider;
    }
}

// Pki types for compatibility
pub mod pki_types {
    pub use rustls::pki_types::*;
}

// Version module for compatibility
pub mod version {
    pub use rustls::version::*;
}

/// Get the crypto provider for rustls
pub fn crypto_provider() -> &'static dyn rustls::crypto::CryptoProvider {
    // Use rustls's default crypto provider
    rustls::crypto::default_provider()
}
