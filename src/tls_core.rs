//! Core TLS protocol implementation for Oxide Browser
//! Implements TLS 1.3 handshake, record layer, and protocol mechanics

use crate::security::{SecureUrl, SecurityError};
use std::io::{Read, Write};

/// TLS error types specific to protocol handling
#[derive(Debug, Clone, PartialEq)]
pub enum TlsProtocolError {
    ConnectionFailed(String),
    HandshakeFailed(String),
    ProtocolError(String),
    RecordLayerError(String),
    ExtensionError(String),
    InvalidState(String),
    MessageParseError(String),
}

/// TLS connection states for protocol state machine
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TlsState {
    Unconnected,
    ClientHello,
    ServerHello,
    EncryptedExtensions,
    Certificate,
    CertificateVerify,
    Finished,
    Connected,
    Closed,
}

/// TLS record layer content types
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TlsRecordType {
    ChangeCipherSpec = 20,
    Alert = 21,
    Handshake = 22,
    ApplicationData = 23,
}

/// TLS protocol version
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct TlsVersion {
    pub major: u8,
    pub minor: u8,
}

impl TlsVersion {
    pub const TLS_1_3: Self = Self {
        major: 0x03,
        minor: 0x04,
    };
    pub const TLS_1_2: Self = Self {
        major: 0x03,
        minor: 0x03,
    };
}

/// TLS handshake message types
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TlsHandshakeType {
    HelloRequest = 0,
    ClientHello = 1,
    ServerHello = 2,
    HelloRetryRequest = 6,
    EncryptedExtensions = 8,
    Certificate = 11,
    CertificateRequest = 13,
    CertificateVerify = 15,
    Finished = 20,
}

/// Core TLS protocol implementation
pub struct TlsProtocol {
    pub state: TlsState,
    pub version: TlsVersion,
    pub socket: Option<std::net::TcpStream>,
    pub handshake_messages: Vec<Vec<u8>>,
    pub record_sequence: u64,
    pub received_sequence: u64,
}

impl TlsProtocol {
    /// Create new TLS protocol instance
    pub fn new() -> Self {
        Self {
            state: TlsState::Unconnected,
            version: TlsVersion::TLS_1_3,
            socket: None,
            handshake_messages: Vec::new(),
            record_sequence: 0,
            received_sequence: 0,
        }
    }

    /// Initialize TLS connection
    pub fn connect(&mut self, url: &str) -> Result<(), TlsProtocolError> {
        let secure_url =
            SecureUrl::parse(url).map_err(|e| TlsProtocolError::ConnectionFailed(e.to_string()))?;

        if !secure_url.is_secure() {
            return Err(TlsProtocolError::ConnectionFailed(
                "URL must be HTTPS".to_string(),
            ));
        }

        let hostname = secure_url.host();
        if hostname.is_empty() {
            return Err(TlsProtocolError::ConnectionFailed(
                "Invalid hostname".to_string(),
            ));
        }

        // Create TCP connection
        let port = secure_url.port().unwrap_or(443);
        let address = format!("{}:{}", hostname, port);

        let socket = std::net::TcpStream::connect(&address)
            .map_err(|e| TlsProtocolError::ConnectionFailed(format!("Failed to connect: {}", e)))?;

        self.socket = Some(socket);
        self.state = TlsState::ClientHello;

        Ok(())
    }

    /// Send TLS record
    pub fn send_record(
        &mut self,
        record_type: TlsRecordType,
        data: &[u8],
    ) -> Result<(), TlsProtocolError> {
        let socket = self.socket.as_mut().ok_or_else(|| {
            TlsProtocolError::ConnectionFailed("No socket connection".to_string())
        })?;

        // TLS record header
        let mut record = Vec::with_capacity(5 + data.len());

        // Content type
        record.push(record_type as u8);

        // Version
        record.push(self.version.major);
        record.push(self.version.minor);

        // Length
        record.push((data.len() >> 8) as u8);
        record.push(data.len() as u8);

        // Data
        record.extend_from_slice(data);

        socket
            .write_all(&record)
            .map_err(|e| TlsProtocolError::RecordLayerError(format!("Write failed: {}", e)))?;

        self.record_sequence = self.record_sequence.wrapping_add(1);

        Ok(())
    }

    /// Receive TLS record
    pub fn receive_record(&mut self) -> Result<(TlsRecordType, Vec<u8>), TlsProtocolError> {
        let socket = self.socket.as_mut().ok_or_else(|| {
            TlsProtocolError::ConnectionFailed("No socket connection".to_string())
        })?;

        // Receive record header
        let mut header = [0u8; 5];
        socket
            .read_exact(&mut header)
            .map_err(|e| TlsProtocolError::RecordLayerError(format!("Read failed: {}", e)))?;

        let record_type = match header[0] {
            20 => TlsRecordType::ChangeCipherSpec,
            21 => TlsRecordType::Alert,
            22 => TlsRecordType::Handshake,
            23 => TlsRecordType::ApplicationData,
            _ => {
                return Err(TlsProtocolError::RecordLayerError(
                    "Unknown record type".to_string(),
                ));
            }
        };

        // Check version
        if header[1] != self.version.major || header[2] != self.version.minor {
            return Err(TlsProtocolError::ProtocolError(
                "Version mismatch".to_string(),
            ));
        }

        // Get length
        let length = ((header[3] as usize) << 8) | (header[4] as usize);

        // Receive record data
        let mut record_data = vec![0u8; length];
        socket
            .read_exact(&mut record_data)
            .map_err(|e| TlsProtocolError::RecordLayerError(format!("Read failed: {}", e)))?;

        self.received_sequence = self.received_sequence.wrapping_add(1);

        Ok((record_type, record_data))
    }

    /// Send handshake message
    pub fn send_handshake_message(
        &mut self,
        message_type: TlsHandshakeType,
        data: &[u8],
    ) -> Result<(), TlsProtocolError> {
        let mut message = Vec::with_capacity(4 + data.len());

        // Message type
        message.push(message_type as u8);

        // Length (3 bytes)
        message.push(((data.len() >> 16) & 0xFF) as u8);
        message.push(((data.len() >> 8) & 0xFF) as u8);
        message.push((data.len() & 0xFF) as u8);

        // Message data
        message.extend_from_slice(data);

        // Store for transcript hash
        self.handshake_messages.push(message.clone());

        // Send as handshake record
        self.send_record(TlsRecordType::Handshake, &message)
    }

    /// Receive and parse handshake message
    pub fn receive_handshake_message(
        &mut self,
    ) -> Result<(TlsHandshakeType, Vec<u8>), TlsProtocolError> {
        let (record_type, mut data) = self.receive_record()?;

        if record_type != TlsRecordType::Handshake {
            return Err(TlsProtocolError::ProtocolError(
                "Expected handshake record".to_string(),
            ));
        }

        if data.len() < 4 {
            return Err(TlsProtocolError::MessageParseError(
                "Handshake message too short".to_string(),
            ));
        }

        // Parse message type
        let message_type = match data[0] {
            0 => TlsHandshakeType::HelloRequest,
            1 => TlsHandshakeType::ClientHello,
            2 => TlsHandshakeType::ServerHello,
            6 => TlsHandshakeType::HelloRetryRequest,
            8 => TlsHandshakeType::EncryptedExtensions,
            11 => TlsHandshakeType::Certificate,
            13 => TlsHandshakeType::CertificateRequest,
            15 => TlsHandshakeType::CertificateVerify,
            20 => TlsHandshakeType::Finished,
            _ => {
                return Err(TlsProtocolError::MessageParseError(
                    "Unknown handshake type".to_string(),
                ));
            }
        };

        // Parse length
        let length = ((data[1] as usize) << 16) | ((data[2] as usize) << 8) | (data[3] as usize);

        if data.len() < 4 + length {
            return Err(TlsProtocolError::MessageParseError(
                "Handshake message truncated".to_string(),
            ));
        }

        // Extract message data
        let message_data = data[4..4 + length].to_vec();

        // Store for transcript hash
        self.handshake_messages.push(data);

        Ok((message_type, message_data))
    }

    /// Update protocol state
    pub fn update_state(&mut self, new_state: TlsState) {
        self.state = new_state;
    }

    /// Get current protocol state
    pub fn state(&self) -> TlsState {
        self.state
    }

    /// Check if connection is established
    pub fn is_connected(&self) -> bool {
        matches!(self.state, TlsState::Connected)
    }

    /// Close TLS connection
    pub fn close(&mut self) -> Result<(), TlsProtocolError> {
        // Send close_notify alert
        let close_notify = vec![1, 0]; // warning level, close_notify description
        self.send_record(TlsRecordType::Alert, &close_notify)?;

        self.state = TlsState::Closed;
        Ok(())
    }

    /// Get handshake transcript for key derivation
    pub fn get_transcript_hash(&self) -> Result<Vec<u8>, TlsProtocolError> {
        use crate::crypto::hash_functions::{Digest, Sha256};

        let mut transcript = Vec::new();
        for message in &self.handshake_messages {
            transcript.extend_from_slice(message);
        }

        let hash = Sha256::digest(&transcript);
        Ok(hash.0.to_vec())
    }
}

impl std::fmt::Display for TlsProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TlsProtocolError::ConnectionFailed(msg) => write!(f, "TLS connection failed: {}", msg),
            TlsProtocolError::HandshakeFailed(msg) => write!(f, "TLS handshake failed: {}", msg),
            TlsProtocolError::ProtocolError(msg) => write!(f, "TLS protocol error: {}", msg),
            TlsProtocolError::RecordLayerError(msg) => write!(f, "TLS record layer error: {}", msg),
            TlsProtocolError::ExtensionError(msg) => write!(f, "TLS extension error: {}", msg),
            TlsProtocolError::InvalidState(msg) => write!(f, "Invalid TLS state: {}", msg),
            TlsProtocolError::MessageParseError(msg) => write!(f, "Message parse error: {}", msg),
        }
    }
}

impl std::error::Error for TlsProtocolError {}

/// Convert SecurityError to TlsProtocolError
impl From<SecurityError> for TlsProtocolError {
    fn from(error: SecurityError) -> Self {
        match error {
            SecurityError::ConnectionFailed(msg) => TlsProtocolError::ConnectionFailed(msg),
            SecurityError::ProtocolError(msg) => TlsProtocolError::ProtocolError(msg),
            SecurityError::HandshakeFailed(msg) => TlsProtocolError::HandshakeFailed(msg),
            _ => TlsProtocolError::ProtocolError(error.to_string()),
        }
    }
}
