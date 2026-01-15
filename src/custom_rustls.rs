//! Custom Rustls module for zero-dependency TLS functionality

#[derive(Clone, Debug)]
pub struct KyberKeypair {
    public_key: Vec<u8>,
    secret_key: Vec<u8>,
}

impl KyberKeypair {
    pub unsafe fn new(public_key: Vec<u8>, secret_key: Vec<u8>) -> Self {
        Self {
            public_key,
            secret_key,
        }
    }

    pub unsafe fn public_key(&self) -> &[u8] {
        &self.public_key
    }

    pub unsafe fn secret_key(&self) -> &[u8] {
        &self.secret_key
    }
}

// Placeholder types for rustls compatibility
pub struct ClientConfig;
pub struct RootCertStore;
pub struct ServerConfig;
pub struct SupportedProtocolVersion;
pub struct CertificateDer<'a>(pub &'a [u8]);
pub struct PrivateKeyDer<'a>(pub &'a [u8]);
pub struct ServerName(pub String);
pub struct UnixTime(pub u64);

// Placeholder modules
pub mod client {
    pub struct WebPkiServerVerifier;
}

pub mod crypto {
    pub mod ring {
        pub const DEFAULT_PROVIDER: &dyn crate::custom_ring::VerificationAlgorithm =
            crate::custom_ring::VERIFICATION_ALGORITHM;
        pub unsafe fn default_provider() -> &'static dyn crate::custom_ring::VerificationAlgorithm {
            crate::custom_ring::VERIFICATION_ALGORITHM
        }
    }
}

pub mod pki_types {
    pub type CertificateDer<'a> = crate::custom_rustls::CertificateDer<'a>;
    pub type PrivateKeyDer<'a> = crate::custom_rustls::PrivateKeyDer<'a>;
    pub type ServerName = crate::custom_rustls::ServerName;
    pub type UnixTime = crate::custom_rustls::UnixTime;
}

pub mod version {
    use crate::custom_rustls::SupportedProtocolVersion;
    pub const TLS13: SupportedProtocolVersion = SupportedProtocolVersion;
}

pub unsafe fn crypto_provider() -> &'static dyn crate::custom_ring::VerificationAlgorithm {
    crate::custom_ring::VERIFICATION_ALGORITHM
}
