//! Real WebPKI implementation for certificate validation
//! Replaces placeholder implementation with actual webpki certificate validation

use std::time::SystemTime;
use std::convert::TryFrom;
use webpki::{
    EndEntityCert, TrustAnchor, TlsServerTrustAnchors, Time,
    DnsNameRef, DnsName,
    ECDSA_P256_SHA256, ECDSA_P384_SHA384, 
    RSA_PKCS1_2048_8192_SHA256, RSA_PKCS1_2048_8192_SHA384,
    ED25519,
};

// Re-export webpki types for compatibility
pub use webpki::Error as WebPkiError;
pub use webpki::ErrorKind;

// Certificate validation error types
#[derive(Debug, Clone, PartialEq)]
pub enum WebPkiCertificateError {
    InvalidCertificate(String),
    InvalidSignature(String),
    CertificateExpired,
    CertificateNotYetValid,
    InvalidHostname(String),
    UntrustedCertificate,
    UnsupportedAlgorithm,
    RevokedCertificate,
}

impl std::fmt::Display for WebPkiCertificateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WebPkiCertificateError::InvalidCertificate(msg) => 
                write!(f, "Invalid certificate: {}", msg),
            WebPkiCertificateError::InvalidSignature(msg) => 
                write!(f, "Invalid signature: {}", msg),
            WebPkiCertificateError::CertificateExpired => 
                write!(f, "Certificate expired"),
            WebPkiCertificateError::CertificateNotYetValid => 
                write!(f, "Certificate not yet valid"),
            WebPkiCertificateError::InvalidHostname(msg) => 
                write!(f, "Invalid hostname: {}", msg),
            WebPkiCertificateError::UntrustedCertificate => 
                write!(f, "Untrusted certificate"),
            WebPkiCertificateError::UnsupportedAlgorithm => 
                write!(f, "Unsupported algorithm"),
            WebPkiCertificateError::RevokedCertificate => 
                write!(f, "Certificate revoked"),
        }
    }
}

impl std::error::Error for WebPkiCertificateError {}

impl From<webpki::Error> for WebPkiCertificateError {
    fn from(error: webpki::Error) -> Self {
        match error.kind() {
            webpki::ErrorKind::Expired => WebPkiCertificateError::CertificateExpired,
            webpki::ErrorKind::NotValidYet => WebPkiCertificateError::CertificateNotYetValid,
            webpki::ErrorKind::UnsupportedSignatureAlgorithm => 
                WebPkiCertificateError::UnsupportedAlgorithm,
            webpki::ErrorKind::InvalidSignatureForPublicKey => 
                WebPkiCertificateError::InvalidSignature("Invalid signature for public key".to_string()),
            webpki::ErrorKind::InvalidDER => 
                WebPkiCertificateError::InvalidCertificate("Invalid DER format".to_string()),
            webpki::ErrorKind::InvalidSignature => 
                WebPkiCertificateError::InvalidSignature("Invalid signature".to_string()),
            webpki::ErrorKind::BadDER => 
                WebPkiCertificateError::InvalidCertificate("Bad DER format".to_string()),
            webpki::ErrorKind::EncodingError => 
                WebPkiCertificateError::InvalidCertificate("Encoding error".to_string()),
            webpki::ErrorKind::NameConstraintViolation => 
                WebPkiCertificateError::InvalidHostname("Name constraint violation".to_string()),
            webpki::ErrorKind::InvalidSubjectName => 
                WebPkiCertificateError::InvalidCertificate("Invalid subject name".to_string()),
            webpki::ErrorKind::InvalidIssuerName => 
                WebPkiCertificateError::InvalidCertificate("Invalid issuer name".to_string()),
            webpki::ErrorKind::UnknownIssuer => 
                WebPkiCertificateError::UntrustedCertificate,
            webpki::ErrorKind::NoMatchingExtension => 
                WebPkiCertificateError::InvalidCertificate("Missing required extension".to_string()),
            webpki::ErrorKind::RequiredExtensionMissing => 
                WebPkiCertificateError::InvalidCertificate("Required extension missing".to_string()),
            webpki::ErrorKind::CertNotAllowedForIssue => 
                WebPkiCertificateError::InvalidCertificate("Certificate not allowed for issuance".to_string()),
            webpki::ErrorKind::CertNotAllowedForSign => 
                WebPkiCertificateError::InvalidCertificate("Certificate not allowed for signing".to_string()),
            webpki::ErrorKind::UnknownCriticalExtension => 
                WebPkiCertificateError::InvalidCertificate("Unknown critical extension".to_string()),
            webpki::ErrorKind::DuplicateExtension => 
                WebPkiCertificateError::InvalidCertificate("Duplicate extension".to_string()),
            webpki::ErrorKind::InconsistentExtensions => 
                WebPkiCertificateError::InvalidCertificate("Inconsistent extensions".to_string()),
            webpki::ErrorKind::MaximumChecksReached => 
                WebPkiCertificateError::UntrustedCertificate,
            _ => WebPkiCertificateError::InvalidCertificate(format!("Certificate validation error: {:?}", error)),
        }
    }
}

/// Time representation for certificate validation
#[derive(Clone, Copy, Debug)]
pub struct Time(webpki::Time);

impl Time {
    /// Get current time for certificate validation
    pub fn now() -> Self {
        Time(webpki::Time::try_from(SystemTime::now()).unwrap())
    }

    /// Create time from Unix timestamp
    pub fn from_seconds(secs: u64) -> Result<Self, WebPkiCertificateError> {
        Ok(Time(webpki::Time::try_from(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))?))
    }

    /// Get seconds since Unix epoch
    pub fn as_secs(&self) -> u64 {
        self.0.as_secs()
    }
}

impl TryFrom<SystemTime> for Time {
    type Error = WebPkiCertificateError;

    fn try_from(time: SystemTime) -> Result<Self, Self::Error> {
        Ok(Time(webpki::Time::try_from(time)?))
    }
}

/// Trust anchor representing a root certificate
#[derive(Clone, Debug)]
pub struct TrustAnchor {
    inner: TrustAnchor<'static>,
}

impl TrustAnchor {
    /// Create trust anchor from DER-encoded certificate
    pub fn from_cert_der(cert_der: &[u8]) -> Result<Self, WebPkiCertificateError> {
        let inner = webpki::TrustAnchor::try_from_cert_der(cert_der)?;
        Ok(Self { inner })
    }

    /// Get the inner trust anchor reference
    pub fn inner(&self) -> &TrustAnchor<'static> {
        &self.inner
    }
}

/// Trust anchors for TLS server validation
pub type TlsServerTrustAnchors<'a> = TlsServerTrustAnchors<'a>;

/// End entity certificate for validation
#[derive(Clone, Debug)]
pub struct EndEntityCert {
    inner: EndEntityCert<'static>,
}

impl EndEntityCert {
    /// Create end-entity certificate from DER-encoded data
    pub fn from_der(cert_der: &[u8]) -> Result<Self, WebPkiCertificateError> {
        let inner = webpki::EndEntityCert::try_from(cert_der)?;
        Ok(Self { inner })
    }

    /// Verify certificate is valid for use as TLS server certificate
    pub fn verify_is_valid_tls_server_cert(
        &self,
        supported_sig_algs: &[&webpki::SignatureAlgorithm],
        trust_anchors: &[TrustAnchor],
        intermediate_certs: &[&[u8]],
        time: Time,
    ) -> Result<(), WebPkiCertificateError> {
        let webpki_trust_anchors: Vec<_> = trust_anchors
            .iter()
            .map(|ta| ta.inner().to_owned())
            .collect();
        let trust_anchors_ref = TlsServerTrustAnchors(&webpki_trust_anchors);

        let intermediates: Vec<_> = intermediate_certs
            .iter()
            .map(|&cert| cert)
            .collect();

        self.inner
            .verify_is_valid_tls_server_cert(
                supported_sig_algs,
                &trust_anchors_ref,
                &intermediates,
                time.0,
            )
            .map_err(|e| e.into())
    }

    /// Verify certificate is valid for the given DNS name
    pub fn verify_is_valid_for_dns_name(&self, dns_name: &str) -> Result<(), WebPkiCertificateError> {
        let dns_name_ref = DnsNameRef::try_from_ascii_str(dns_name)?;
        self.inner
            .verify_is_valid_for_dns_name(dns_name_ref)
            .map_err(|e| e.into())
    }

    /// Get the inner end-entity certificate reference
    pub fn inner(&self) -> &EndEntityCert<'static> {
        &self.inner
    }
}

/// DNS name reference for hostname verification
#[derive(Clone, Debug)]
pub struct DnsNameRef<'a>(DnsNameRef<'a>);

impl<'a> DnsNameRef<'a> {
    /// Create DNS name reference from ASCII string
    pub fn from_ascii_str(s: &'a str) -> Result<Self, WebPkiCertificateError> {
        Ok(Self(DnsNameRef::try_from_ascii_str(s)?))
    }

    /// Get reference as string
    pub fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

/// DNS name for hostname verification
#[derive(Clone, Debug)]
pub struct DnsName(DnsName);

impl DnsName {
    /// Create DNS name from ASCII string
    pub fn from_ascii_str(s: &str) -> Result<Self, WebPkiCertificateError> {
        Ok(Self(DnsName::try_from_ascii_str(s)?))
    }

    /// Get reference to DNS name
    pub fn as_ref(&self) -> DnsNameRef<'_> {
        DnsNameRef(self.0.as_ref())
    }
}

/// Signature algorithms for certificate verification
pub mod signature_algorithms {
    pub use webpki::ECDSA_P256_SHA256;
    pub use webpki::ECDSA_P384_SHA384;
    pub use webpki::RSA_PKCS1_2048_8192_SHA256;
    pub use webpki::RSA_PKCS1_2048_8192_SHA384;
    pub use webpki::ED25519;
}

/// Supported signature algorithms for TLS certificate verification
pub fn supported_signature_algorithms() -> Vec<&'static webpki::SignatureAlgorithm> {
    vec![
        &ECDSA_P256_SHA256,
        &ECDSA_P384_SHA384,
        &RSA_PKCS1_2048_8192_SHA256,
        &RSA_PKCS1_2048_8192_SHA384,
        &ED25519,
    ]
}

/// Certificate verification result
#[derive(Debug, Clone)]
pub struct CertificateVerificationResult {
    pub is_valid: bool,
    pub error: Option<WebPkiCertificateError>,
    pub certificate: Option<EndEntityCert>,
}

impl CertificateVerificationResult {
    pub fn success(certificate: EndEntityCert) -> Self {
        Self {
            is_valid: true,
            error: None,
            certificate: Some(certificate),
        }
    }

    pub fn failure(error: WebPkiCertificateError) -> Self {
        Self {
            is_valid: false,
            error: Some(error),
            certificate: None,
        }
    }
}

/// Complete certificate chain verification with hostname validation
pub fn verify_server_certificate(
    cert_der: &[u8],
    intermediates: &[&[u8]],
    hostname: &str,
    trust_anchors: &[TrustAnchor],
) -> Result<CertificateVerificationResult, WebPkiCertificateError> {
    // Parse the end-entity certificate
    let cert = EndEntityCert::from_der(cert_der)?;

    // Get supported signature algorithms
    let algs = supported_signature_algorithms();

    // Get current time for validation
    let time = Time::now();

    // Verify certificate chain
    cert.verify_is_valid_tls_server_cert(&algs, trust_anchors, intermediates, time)?;

    // Verify hostname matches certificate
    cert.verify_is_valid_for_dns_name(hostname)?;

    Ok(CertificateVerificationResult::success(cert))
}

/// Extract issuer from certificate DER
pub fn extract_issuer_from_cert(cert_der: &[u8]) -> Result<Vec<u8>, WebPkiCertificateError> {
    use webpki::Cert;
    let cert = Cert::from_der(cert_der)?;
    Ok(cert.issuer().to_vec())
}

/// Extract subject from certificate DER
pub fn extract_subject_from_cert(cert_der: &[u8]) -> Result<Vec<u8>, WebPkiCertificateError> {
    use webpki::Cert;
    let cert = Cert::from_der(cert_der)?;
    Ok(cert.subject().to_vec())
}

/// Extract validity period from certificate DER
pub fn extract_validity_from_cert(cert_der: &[u8]) -> Result<(u64, u64), WebPkiCertificateError> {
    use webpki::Cert;
    let cert = Cert::from_der(cert_der)?;
    let validity = cert.validity();
    
    let not_before = validity.not_before.as_secs();
    let not_after = validity.not_after.as_secs();
    
    Ok((not_before, not_after))
}

/// Extract signature algorithm OID from certificate DER
pub fn extract_signature_algorithm_from_cert(cert_der: &[u8]) -> Result<Vec<u8>, WebPkiCertificateError> {
    use webpki::Cert;
    let cert = Cert::from_der(cert_der)?;
    Ok(cert.signature_alg().oid().as_bytes().to_vec())
}

/// Extract public key from certificate DER
pub fn extract_public_key_from_cert(cert_der: &[u8]) -> Result<Vec<u8>, WebPkiCertificateError> {
    use webpki::Cert;
    let cert = Cert::from_der(cert_der)?;
    // Return the SPKI (Subject Public Key Info) as bytes
    let spki = cert.subject_public_key_info();
    Ok(spki.as_ref().to_vec())
}
