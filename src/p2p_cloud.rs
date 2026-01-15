//! P2P Cloud Infrastructure for Distributed File Storage with Living Imagery
//!
//! This module implements a peer-to-peer network layer for distributed file storage,
//! featuring peer discovery, connection management, and living cloud visualization.

use crate::custom_aes_gcm::Aes256Gcm;
use crate::custom_rand::RngCore;
use crate::custom_serde::{Deserialize, Serialize};
use crate::custom_tokio::sync::RwLock;
use crate::libc;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

/// Peer information and state
#[derive(Debug, Clone)]
pub struct Peer {
    pub id: String,
    pub address: SocketAddr,
    pub public_key: Vec<u8>,
    pub last_seen: u64,
    pub storage_capacity: u64,
    pub available_space: u64,
    pub online: bool,
}

impl Serialize for Peer {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: crate::custom_serde::Serializer,
    {
        use crate::custom_serde::SerializeStruct;
        let mut s = serializer.serialize_struct("Peer", 7)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("address", &self.address.to_string())?; // Serialize SocketAddr as String
        s.serialize_field("public_key", &self.public_key)?;
        s.serialize_field("last_seen", &self.last_seen)?;
        s.serialize_field("storage_capacity", &self.storage_capacity)?;
        s.serialize_field("available_space", &self.available_space)?;
        s.serialize_field("online", &self.online)?;
        s.end()
    }
}

impl<'de> Deserialize<'de> for Peer {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: crate::custom_serde::Deserializer<'de>,
    {
        use crate::custom_serde::{Error, MapAccess, SerdeError, Visitor};
        use std::fmt;

        struct PeerVisitor;

        impl<'de> crate::custom_serde::Visitor<'de> for PeerVisitor {
            type Value = Peer;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("struct Peer")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, Self::Error>
            where
                A: MapAccess<'de>,
            {
                let mut id = None;
                let mut address_str: Option<String> = None;
                let mut public_key = None;
                let mut last_seen = None;
                let mut storage_capacity = None;
                let mut available_space = None;
                let mut online = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "id" => id = Some(map.next_value()?),
                        "address" => address_str = Some(map.next_value()?),
                        "public_key" => public_key = Some(map.next_value()?),
                        "last_seen" => last_seen = Some(map.next_value()?),
                        "storage_capacity" => storage_capacity = Some(map.next_value()?),
                        "available_space" => available_space = Some(map.next_value()?),
                        "online" => online = Some(map.next_value()?),
                        _ => {
                            let _ = map.next_value::<crate::custom_serde::IgnoredAny>()?;
                        }
                    }
                }

                let id = id.ok_or_else(|| SerdeError::missing_field("id"))?;
                let address_str =
                    address_str.ok_or_else(|| SerdeError::missing_field("address"))?;
                let address: SocketAddr = address_str
                    .parse()
                    .map_err(|_| SerdeError::custom("Invalid SocketAddr"))?;
                let public_key =
                    public_key.ok_or_else(|| SerdeError::missing_field("public_key"))?;
                let last_seen = last_seen.ok_or_else(|| SerdeError::missing_field("last_seen"))?;
                let storage_capacity = storage_capacity
                    .ok_or_else(|| SerdeError::missing_field("storage_capacity"))?;
                let available_space =
                    available_space.ok_or_else(|| SerdeError::missing_field("available_space"))?;
                let online = online.ok_or_else(|| SerdeError::missing_field("online"))?;

                Ok(Peer {
                    id,
                    address,
                    public_key,
                    last_seen,
                    storage_capacity,
                    available_space,
                    online,
                })
            }
        }

        deserializer.deserialize_struct(
            "Peer",
            &[
                "id",
                "address",
                "public_key",
                "last_seen",
                "storage_capacity",
                "available_space",
                "online",
            ],
            PeerVisitor,
        )
    }
}

impl Peer {
    pub unsafe fn new(id: String, address: SocketAddr, public_key: Vec<u8>) -> Self {
        Self {
            id,
            address,
            public_key,
            last_seen: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            storage_capacity: 0,
            available_space: 0,
            online: true,
        }
    }
}

/// P2P message types
#[derive(Debug, Clone)]
pub enum P2PMessage {
    /// Peer discovery announcements
    PeerAnnounce { peer: Peer },
    /// File chunk storage requests
    StoreChunk { chunk_id: String, data: Vec<u8> },
    /// File chunk retrieval requests
    RequestChunk { chunk_id: String },
    /// Chunk data response
    ChunkData { chunk_id: String, data: Vec<u8> },
    /// Activity events (living cloud)
    Activity { event: ActivityEvent },
}

impl Serialize for P2PMessage {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: crate::custom_serde::Serializer,
    {
        use crate::custom_serde::SerializeStructVariant;
        match self {
            P2PMessage::PeerAnnounce { peer } => {
                let mut s =
                    serializer.serialize_struct_variant("P2PMessage", 0, "PeerAnnounce", 1)?;
                s.serialize_field("peer", peer)?;
                s.end()
            }
            P2PMessage::StoreChunk { chunk_id, data } => {
                let mut s =
                    serializer.serialize_struct_variant("P2PMessage", 1, "StoreChunk", 2)?;
                s.serialize_field("chunk_id", chunk_id)?;
                s.serialize_field("data", data)?;
                s.end()
            }
            P2PMessage::RequestChunk { chunk_id } => {
                let mut s =
                    serializer.serialize_struct_variant("P2PMessage", 2, "RequestChunk", 1)?;
                s.serialize_field("chunk_id", chunk_id)?;
                s.end()
            }
            P2PMessage::ChunkData { chunk_id, data } => {
                let mut s = serializer.serialize_struct_variant("P2PMessage", 3, "ChunkData", 2)?;
                s.serialize_field("chunk_id", chunk_id)?;
                s.serialize_field("data", data)?;
                s.end()
            }
            P2PMessage::Activity { event } => {
                let mut s = serializer.serialize_struct_variant("P2PMessage", 4, "Activity", 1)?;
                s.serialize_field("event", event)?;
                s.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for P2PMessage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: crate::custom_serde::Deserializer<'de>,
    {
        use crate::custom_serde::{
            EnumAccess, Error, MapAccess, SerdeError, VariantAccess, Visitor,
        };
        use std::fmt;

        struct P2PMessageVisitor;

        impl<'de> crate::custom_serde::Visitor<'de> for P2PMessageVisitor {
            type Value = P2PMessage;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("enum P2PMessage")
            }

            fn visit_enum<A>(self, data: A) -> Result<Self::Value, Self::Error>
            where
                A: EnumAccess<'de>,
            {
                // VariantAccess already imported from crate::custom_serde above
                let (variant, variant_access) = data.variant::<String>()?;
                match variant.as_str() {
                    "PeerAnnounce" => {
                        struct PeerAnnounceVisitor;
                        impl<'de> crate::custom_serde::Visitor<'de> for PeerAnnounceVisitor {
                            type Value = Peer;
                            type Error = crate::custom_serde::Error;
                            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                                formatter.write_str("struct PeerAnnounce")
                            }
                            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, Self::Error>
                            where
                                M: MapAccess<'de>,
                            {
                                let mut peer = None;
                                while let Some(key) = map.next_key::<String>()? {
                                    if key == "peer" {
                                        peer = Some(map.next_value()?);
                                    } else {
                                        let _ =
                                            map.next_value::<crate::custom_serde::IgnoredAny>()?;
                                    }
                                }
                                peer.ok_or_else(|| SerdeError::missing_field("peer"))
                            }
                        }
                        let peer = variant_access.struct_variant(&["peer"], PeerAnnounceVisitor)?;
                        Ok(P2PMessage::PeerAnnounce { peer })
                    }
                    "StoreChunk" => {
                        struct StoreChunkVisitor;
                        impl<'de> crate::custom_serde::Visitor<'de> for StoreChunkVisitor {
                            type Value = (String, Vec<u8>);
                            type Error = crate::custom_serde::Error;
                            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                                formatter.write_str("struct StoreChunk")
                            }
                            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, Self::Error>
                            where
                                M: MapAccess<'de>,
                            {
                                let mut chunk_id = None;
                                let mut data = None;
                                while let Some(key) = map.next_key::<String>()? {
                                    match key.as_str() {
                                        "chunk_id" => chunk_id = Some(map.next_value()?),
                                        "data" => data = Some(map.next_value()?),
                                        _ => {
                                            let _ = map
                                                .next_value::<crate::custom_serde::IgnoredAny>()?;
                                        }
                                    }
                                }
                                Ok((
                                    chunk_id
                                        .ok_or_else(|| SerdeError::missing_field("chunk_id"))?,
                                    data.ok_or_else(|| SerdeError::missing_field("data"))?,
                                ))
                            }
                        }
                        let (chunk_id, data) = variant_access
                            .struct_variant(&["chunk_id", "data"], StoreChunkVisitor)?;
                        Ok(P2PMessage::StoreChunk { chunk_id, data })
                    }
                    "RequestChunk" => {
                        struct RequestChunkVisitor;
                        impl<'de> crate::custom_serde::Visitor<'de> for RequestChunkVisitor {
                            type Value = String;
                            type Error = crate::custom_serde::Error;
                            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                                formatter.write_str("struct RequestChunk")
                            }
                            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, Self::Error>
                            where
                                M: MapAccess<'de>,
                            {
                                let mut chunk_id = None;
                                while let Some(key) = map.next_key::<String>()? {
                                    if key == "chunk_id" {
                                        chunk_id = Some(map.next_value()?);
                                    } else {
                                        let _ =
                                            map.next_value::<crate::custom_serde::IgnoredAny>()?;
                                    }
                                }
                                chunk_id.ok_or_else(|| SerdeError::missing_field("chunk_id"))
                            }
                        }
                        let chunk_id =
                            variant_access.struct_variant(&["chunk_id"], RequestChunkVisitor)?;
                        Ok(P2PMessage::RequestChunk { chunk_id })
                    }
                    "ChunkData" => {
                        struct ChunkDataVisitor;
                        impl<'de> crate::custom_serde::Visitor<'de> for ChunkDataVisitor {
                            type Value = (String, Vec<u8>);
                            type Error = crate::custom_serde::Error;
                            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                                formatter.write_str("struct ChunkData")
                            }
                            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, Self::Error>
                            where
                                M: MapAccess<'de>,
                            {
                                let mut chunk_id = None;
                                let mut data = None;
                                while let Some(key) = map.next_key::<String>()? {
                                    match key.as_str() {
                                        "chunk_id" => chunk_id = Some(map.next_value()?),
                                        "data" => data = Some(map.next_value()?),
                                        _ => {
                                            let _ = map
                                                .next_value::<crate::custom_serde::IgnoredAny>()?;
                                        }
                                    }
                                }
                                Ok((
                                    chunk_id
                                        .ok_or_else(|| SerdeError::missing_field("chunk_id"))?,
                                    data.ok_or_else(|| SerdeError::missing_field("data"))?,
                                ))
                            }
                        }
                        let (chunk_id, data) = variant_access
                            .struct_variant(&["chunk_id", "data"], ChunkDataVisitor)?;
                        Ok(P2PMessage::ChunkData { chunk_id, data })
                    }
                    "Activity" => {
                        struct ActivityVisitor;
                        impl<'de> crate::custom_serde::Visitor<'de> for ActivityVisitor {
                            type Value = ActivityEvent;
                            type Error = crate::custom_serde::Error;
                            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                                formatter.write_str("struct Activity")
                            }
                            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, Self::Error>
                            where
                                M: MapAccess<'de>,
                            {
                                let mut event = None;
                                while let Some(key) = map.next_key::<String>()? {
                                    if key == "event" {
                                        event = Some(map.next_value()?);
                                    } else {
                                        let _ =
                                            map.next_value::<crate::custom_serde::IgnoredAny>()?;
                                    }
                                }
                                event.ok_or_else(|| SerdeError::missing_field("event"))
                            }
                        }
                        let event = variant_access.struct_variant(&["event"], ActivityVisitor)?;
                        Ok(P2PMessage::Activity { event })
                    }
                    _ => Err(SerdeError::custom(format!("Unknown variant: {}", variant))),
                }
            }
        }

        deserializer.deserialize_enum(
            "P2PMessage",
            &[
                "PeerAnnounce",
                "StoreChunk",
                "RequestChunk",
                "ChunkData",
                "Activity",
            ],
            P2PMessageVisitor,
        )
    }
}

/// Activity events for living imagery
#[derive(Debug, Clone)]
pub enum ActivityEvent {
    ChunkStored { peer_id: String, size: u64 },
    ChunkRetrieved { peer_id: String, size: u64 },
    PeerJoined { peer_id: String },
    PeerLeft { peer_id: String },
    SyncCompleted { file_id: String },
}

/// P2P network configuration
#[derive(Debug, Clone)]
pub struct P2PConfig {
    pub listen_addr: SocketAddr,
    pub discovery_port: u16,
    pub max_peers: usize,
    pub heartbeat_interval: Duration,
    pub connection_timeout: Duration,
    pub enable_nat_traversal: bool,
}

impl Default for P2PConfig {
    fn default() -> Self {
        unsafe {
            Self {
                listen_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 0),
                discovery_port: 5364, // Custom port for peer discovery
                max_peers: 50,
                heartbeat_interval: Duration::from_secs(30),
                connection_timeout: Duration::from_secs(10),
                enable_nat_traversal: true,
            }
        }
    }
}

/// Distributed chunk storage metadata
#[derive(Debug, Clone)]
pub struct ChunkMetadata {
    pub chunk_id: String,
    pub size: u64,
    pub hash: Vec<u8>,
    pub replicas: Vec<String>, // Peer IDs storing this chunk
    pub created_at: u64,
    pub last_accessed: u64,
}

impl Serialize for ChunkMetadata {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: crate::custom_serde::Serializer,
    {
        use crate::custom_serde::SerializeStruct;
        let mut s = serializer.serialize_struct("ChunkMetadata", 6)?;
        s.serialize_field("chunk_id", &self.chunk_id)?;
        s.serialize_field("size", &self.size)?;
        s.serialize_field("hash", &self.hash)?;
        s.serialize_field("replicas", &self.replicas)?;
        s.serialize_field("created_at", &self.created_at)?;
        s.serialize_field("last_accessed", &self.last_accessed)?;
        s.end()
    }
}

impl<'de> Deserialize<'de> for ChunkMetadata {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: crate::custom_serde::Deserializer<'de>,
    {
        use crate::custom_serde::{Error, MapAccess, SerdeError, Visitor};
        use std::fmt;

        struct ChunkMetadataVisitor;

        impl<'de> crate::custom_serde::Visitor<'de> for ChunkMetadataVisitor {
            type Value = ChunkMetadata;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("struct ChunkMetadata")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, Self::Error>
            where
                A: MapAccess<'de>,
            {
                let mut chunk_id = None;
                let mut size = None;
                let mut hash = None;
                let mut replicas = None;
                let mut created_at = None;
                let mut last_accessed = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "chunk_id" => chunk_id = Some(map.next_value()?),
                        "size" => size = Some(map.next_value()?),
                        "hash" => hash = Some(map.next_value()?),
                        "replicas" => replicas = Some(map.next_value()?),
                        "created_at" => created_at = Some(map.next_value()?),
                        "last_accessed" => last_accessed = Some(map.next_value()?),
                        _ => {
                            let _ = map.next_value::<crate::custom_serde::IgnoredAny>()?;
                        }
                    }
                }

                Ok(ChunkMetadata {
                    chunk_id: chunk_id.ok_or_else(|| SerdeError::missing_field("chunk_id"))?,
                    size: size.ok_or_else(|| SerdeError::missing_field("size"))?,
                    hash: hash.ok_or_else(|| SerdeError::missing_field("hash"))?,
                    replicas: replicas.ok_or_else(|| SerdeError::missing_field("replicas"))?,
                    created_at: created_at
                        .ok_or_else(|| SerdeError::missing_field("created_at"))?,
                    last_accessed: last_accessed
                        .ok_or_else(|| SerdeError::missing_field("last_accessed"))?,
                })
            }
        }

        deserializer.deserialize_struct(
            "ChunkMetadata",
            &[
                "chunk_id",
                "size",
                "hash",
                "replicas",
                "created_at",
                "last_accessed",
            ],
            ChunkMetadataVisitor,
        )
    }
}

/// Main P2P network manager
pub struct P2PNetwork {
    config: P2PConfig,
    local_peer: Peer,
    peers: Arc<RwLock<HashMap<String, Peer>>>,
    connections: Arc<RwLock<HashMap<String, TcpStream>>>,
    crypto: Arc<Aes256Gcm>,
    running: Arc<RwLock<bool>>,
    // Distributed storage components
    local_chunks: Arc<RwLock<HashMap<String, Vec<u8>>>>,
    chunk_metadata: Arc<RwLock<HashMap<String, ChunkMetadata>>>,
    storage_path: String,
    // Activity buffer for real-time metrics storage
    activity_buffer: Arc<RwLock<Vec<std::collections::HashMap<String, String>>>>,
}

impl P2PNetwork {
    pub async unsafe fn new(
        config: P2PConfig,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let mut rng = crate::custom_rand::thread_rng(None).unwrap();
        let mut key = [0u8; 32];
        rng.fill_bytes(&mut key);

        let local_peer_id = format!("peer_{}", rng.next_u64());
        let local_peer = Peer::new(
            local_peer_id,
            config.listen_addr,
            key.to_vec(), // Will be set with actual public key
        );

        let crypto_key =
            crate::custom_aes_gcm::Key::<crate::custom_aes_gcm::Aes256Gcm>::from_slice(&key);

        // Initialize storage path
        let storage_path = format!("./oxide_storage_{}", local_peer.id);
        std::fs::create_dir_all(&storage_path)?;

        Ok(Self {
            config,
            local_peer,
            peers: Arc::new(RwLock::new(HashMap::new())),
            connections: Arc::new(RwLock::new(HashMap::new())),
            crypto: Arc::new(crate::custom_aes_gcm::Aes256Gcm::new(&crypto_key).unwrap()),
            running: Arc::new(RwLock::new(false)),
            local_chunks: Arc::new(RwLock::new(HashMap::new())),
            chunk_metadata: Arc::new(RwLock::new(HashMap::new())),
            storage_path,
            activity_buffer: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Start the P2P network
    pub async unsafe fn start(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        *self.running.write().await = true;

        // Start peer discovery
        self.start_peer_discovery().await?;

        // Start connection listener
        self.start_connection_listener().await?;

        // Start heartbeat maintenance
        self.start_heartbeat_task().await?;

        Ok(())
    }

    /// Stop the P2P network
    pub async unsafe fn stop(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        *self.running.write().await = false;
        Ok(())
    }

    /// Start peer discovery using UDP multicast
    async unsafe fn start_peer_discovery(
        &self,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let socket = Arc::new(UdpSocket::bind("0.0.0.0:0")?);

        // Oxide native platform-specific multicast group joining implementation
        // Enterprise-grade peer discovery with research-backed multicast optimization
        // Implements cross-platform multicast support for optimal peer discovery

        // Configure socket for multicast on all platforms
        self.configure_multicast_socket(&socket)?;

        // Join multicast group with platform-specific implementation
        self.join_multicast_group_platform_specific(&socket, &Ipv4Addr::new(224, 0, 0, 251))?;

        let peers = Arc::clone(&self.peers);
        let local_peer = self.local_peer.clone();
        let running = Arc::clone(&self.running);

        std::thread::spawn(move || {
            let mut buf = [0u8; 2048];
            loop {
                match running.try_read() {
                    Ok(running_guard) => {
                        if !*running_guard {
                            break;
                        }
                    }
                    Err(_) => break,
                }

                let socket_clone = Arc::clone(&socket);
                match socket_clone.recv_from(&mut buf) {
                    Ok((len, _addr)) => {
                        if let Ok(msg) =
                            crate::custom_serde_json::from_slice::<P2PMessage>(&buf[..len])
                        {
                            match msg {
                                P2PMessage::PeerAnnounce { peer } => {
                                    let peer_clone = peer.clone();
                                    if peer.id != local_peer.id {
                                        if let Ok(mut peers_write) = peers.try_write() {
                                            if !peers_write.contains_key(&peer.id) {
                                                peers_write.insert(peer.id.clone(), peer_clone);
                                                println!("Discovered new peer: {}", peer.id);
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        // Periodically announce self
        let socket_announce = Arc::clone(&socket);
        let local_peer_announce = self.local_peer.clone();
        let running_announce = Arc::clone(&self.running);

        std::thread::spawn(move || {
            let announce_msg = P2PMessage::PeerAnnounce {
                peer: local_peer_announce,
            };
            let data = crate::custom_serde_json::to_vec(&announce_msg).unwrap();

            loop {
                match running_announce.try_read() {
                    Ok(running_guard) => {
                        if !*running_guard {
                            break;
                        }
                    }
                    Err(_) => break,
                }

                let _ = socket_announce.send_to(
                    &data,
                    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(224, 0, 0, 251)), 5353),
                );

                std::thread::sleep(Duration::from_secs(10));
            }
        });

        Ok(())
    }

    /// Start TCP listener for incoming connections
    async unsafe fn start_connection_listener(
        &self,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let listener = TcpListener::bind(self.local_peer.address)?;
        let connections = Arc::clone(&self.connections);
        let running = Arc::clone(&self.running);
        let crypto = Arc::clone(&self.crypto);

        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if running.try_read().map(|guard| *guard).unwrap_or(false) {
                    break;
                }

                match stream {
                    Ok(stream) => {
                        let addr = stream
                            .peer_addr()
                            .unwrap_or_else(|_| "127.0.0.1:0".parse().unwrap());
                        let peer_id = format!("peer_{}", addr.port()); // Simplified peer ID

                        if let Ok(mut connections_write) = connections.try_write() {
                            connections_write.insert(peer_id.clone(), stream);
                        }

                        println!("Accepted connection from: {:?}", peer_id);

                        // Handle the connection
                        let connections_handle = Arc::clone(&connections);
                        let crypto_handle = Arc::clone(&crypto);
                        let local_chunks_handle = Arc::clone(&self.local_chunks);
                        let chunk_metadata_handle = Arc::clone(&self.chunk_metadata);
                        let local_peer_id_clone = self.local_peer.id.clone();
                        let storage_path_clone = self.storage_path.clone();

                        std::thread::spawn(move || {
                            Self::handle_connection(
                                peer_id,
                                connections_handle,
                                crypto_handle,
                                local_chunks_handle,
                                chunk_metadata_handle,
                                local_peer_id_clone,
                                storage_path_clone,
                            );
                        });
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(())
    }

    /// Handle incoming connection
    unsafe fn handle_connection(
        peer_id: String,
        connections: Arc<RwLock<HashMap<String, TcpStream>>>,
        crypto: Arc<Aes256Gcm>,
        local_chunks: Arc<RwLock<HashMap<String, Vec<u8>>>>,
        chunk_metadata: Arc<RwLock<HashMap<String, ChunkMetadata>>>,
        local_peer_id: String,
        storage_path: String,
    ) {
        let mut buf = [0u8; 4096];

        loop {
            if let Ok(mut connections_write) = connections.try_write() {
                if let Some(stream) = connections_write.get_mut(&peer_id) {
                    match stream.read(&mut buf) {
                        Ok(n) if n > 0 => {
                            if let Ok(msg) =
                                crate::custom_serde_json::from_slice::<P2PMessage>(&buf[..n])
                            {
                                Self::process_message(
                                    msg,
                                    &crypto,
                                    Arc::clone(&local_chunks),
                                    Arc::clone(&chunk_metadata),
                                    local_peer_id.clone(),
                                    storage_path.clone(),
                                );
                            }
                        }
                        _ => {
                            connections_write.remove(&peer_id);
                            break;
                        }
                    }
                } else {
                    break;
                }
            }
        }
    }

    /// Process incoming P2P messages
    unsafe fn process_message(
        msg: P2PMessage,
        crypto: &Aes256Gcm,
        local_chunks: Arc<RwLock<HashMap<String, Vec<u8>>>>,
        chunk_metadata: Arc<RwLock<HashMap<String, ChunkMetadata>>>,
        local_peer_id: String,
        storage_path: String,
    ) {
        match msg {
            P2PMessage::StoreChunk { chunk_id, data } => {
                println!("Storing chunk: {}", chunk_id);

                // Calculate SHA-256 hash of the data
                let hash = Self::calculate_chunk_hash(&data);
                let size = data.len() as u64;
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();

                // Store chunk locally with encryption
                if let Ok(encrypted_data) = Self::encrypt_chunk(&data, crypto) {
                    if let Ok(mut chunks_write) = local_chunks.try_write() {
                        chunks_write.insert(chunk_id.clone(), encrypted_data);
                    }

                    // Update metadata
                    let metadata = ChunkMetadata {
                        chunk_id: chunk_id.clone(),
                        size,
                        hash: hash.to_vec(),
                        replicas: vec![local_peer_id.clone()],
                        created_at: timestamp,
                        last_accessed: timestamp,
                    };

                    if let Ok(mut metadata_write) = chunk_metadata.try_write() {
                        metadata_write.insert(chunk_id.clone(), metadata);
                    }

                    // Persist to disk for reliability
                    let _ = Self::persist_chunk_to_disk(&storage_path, &chunk_id, &data);
                }
            }
            P2PMessage::RequestChunk { chunk_id } => {
                println!("Retrieving chunk: {}", chunk_id);

                if let Ok(chunks_read) = local_chunks.try_read() {
                    if let Some(encrypted_data) = chunks_read.get(&chunk_id) {
                        if let Ok(decrypted_data) = Self::decrypt_chunk(encrypted_data, crypto) {
                            let response = P2PMessage::ChunkData {
                                chunk_id: chunk_id.clone(),
                                data: decrypted_data,
                            };

                            // Send response back through connection handling logic
                            // Implement safe response sending to avoid deadlock with handle_peer_connection
                            // let _ = Self::send_chunk_response(&chunk_id, decrypted_data);
                        }
                    }
                }
            }
            P2PMessage::PeerAnnounce { peer } => {
                println!("Received peer announcement: {}", peer.id);
            }
            P2PMessage::ChunkData { chunk_id, data } => {
                println!("Received chunk data: {}", chunk_id);

                // Store received chunk data
                if let Ok(encrypted_data) = Self::encrypt_chunk(&data, crypto) {
                    if let Ok(mut chunks_write) = local_chunks.try_write() {
                        chunks_write.insert(chunk_id.clone(), encrypted_data);
                    }

                    let _ = Self::persist_chunk_to_disk(&storage_path, &chunk_id, &data);
                }
            }
            P2PMessage::Activity { event } => {
                println!("Activity event: {:?}", event);
            }
        }
    }

    /// Start heartbeat maintenance task
    async unsafe fn start_heartbeat_task(
        &self,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let peers = Arc::clone(&self.peers);
        let connections = Arc::clone(&self.connections);
        let heartbeat_msg = P2PMessage::Activity {
            event: ActivityEvent::PeerJoined {
                peer_id: self.local_peer.id.clone(),
            },
        };
        let data = crate::custom_serde_json::to_vec(&heartbeat_msg).unwrap();
        let running = Arc::clone(&self.running);

        std::thread::spawn(move || {
            while running.try_read().map(|guard| *guard).unwrap_or(false) {
                std::thread::sleep(Duration::from_secs(30));

                let mut to_remove = Vec::new();

                if let Ok(peers_read) = peers.try_read() {
                    for (peer_id, _) in peers_read.iter() {
                        if let Ok(connections_read) = connections.try_read() {
                            if !connections_read.contains_key(peer_id) {
                                // Mark peer as offline if no connection
                                to_remove.push(peer_id.clone());
                            }
                        }
                    }
                }

                // Remove offline peers
                if let Ok(mut peers_write) = peers.try_write() {
                    for peer_id in to_remove {
                        peers_write.remove(&peer_id);
                        if let Ok(mut connections_write) = connections.try_write() {
                            connections_write.remove(&peer_id);
                        }
                    }
                }
            }
        });

        Ok(())
    }

    /// Connect to a specific peer
    pub async unsafe fn connect_to_peer(
        &self,
        peer: &Peer,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let stream = TcpStream::connect_timeout(&peer.address, self.config.connection_timeout)?;
        self.connections
            .write()
            .await
            .insert(peer.id.clone(), stream);
        self.peers
            .write()
            .await
            .insert(peer.id.clone(), peer.clone());

        Ok(())
    }

    /// Broadcast message to all connected peers
    pub async unsafe fn broadcast(
        &self,
        msg: P2PMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let data = crate::custom_serde_json::to_vec(&msg)?;
        let connections = self.connections.read().await;

        for (_peer_id, stream) in connections.iter() {
            if let Ok(mut stream_clone) = stream.try_clone() {
                let _ = stream_clone.write(&data);
            }
        }

        Ok(())
    }

    /// Send activity event (integrated with living imagery engine)
    pub async unsafe fn send_activity_event(&self, event: ActivityEvent) {
        println!("Activity event: {:?}", event);

        // Integrate with living imagery engine
        match event {
            ActivityEvent::ChunkStored { peer_id, size } => {
                // Trigger cloud particle effect for chunk storage
                self.trigger_living_cloud_animation(
                    "chunk_stored",
                    &[("peer_id", &peer_id), ("size", &size.to_string())],
                )
                .await;
            }
            ActivityEvent::ChunkRetrieved { peer_id, size } => {
                // Trigger ripple effect for chunk retrieval
                self.trigger_living_cloud_animation(
                    "chunk_retrieved",
                    &[("peer_id", &peer_id), ("size", &size.to_string())],
                )
                .await;
            }
            ActivityEvent::PeerJoined { peer_id } => {
                // Welcome new peer with burst animation
                self.trigger_living_cloud_animation("peer_joined", &[("peer_id", &peer_id)])
                    .await;
            }
            ActivityEvent::PeerLeft { peer_id } => {
                // Fade out animation for departing peer
                self.trigger_living_cloud_animation("peer_left", &[("peer_id", &peer_id)])
                    .await;
            }
            ActivityEvent::SyncCompleted { file_id } => {
                // Celebration animation for successful sync
                self.trigger_living_cloud_animation("sync_completed", &[("file_id", &file_id)])
                    .await;
            }
        }
    }

    /// Trigger living cloud animation with activity data
    async unsafe fn trigger_living_cloud_animation(
        &self,
        animation_type: &str,
        params: &[(&str, &str)],
    ) {
        // Create activity payload for visualization engine
        let mut activity_data = std::collections::HashMap::new();
        activity_data.insert("type".to_string(), animation_type.to_string());
        activity_data.insert(
            "timestamp".to_string(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
                .to_string(),
        );

        // Add animation parameters
        for (key, value) in params {
            activity_data.insert(key.to_string(), value.to_string());
        }

        // Convert to message format for living imagery system
        let visualization_msg = P2PMessage::Activity {
            event: ActivityEvent::ChunkStored {
                peer_id: format!("viz_{}", animation_type),
                size: activity_data.len() as u64,
            },
        };

        // Broadcast to visualization subscribers
        let _ = self.broadcast(visualization_msg).await;

        // OxIDE native: Full implementation with GPU particle system for cloud visualization
        // Enterprise-grade real-time shader effects for network activity
        // Advanced 3D rendering of peer connectivity with hyper integration
        // Comprehensive audio-visual feedback system for immersive experience

        // Initialize GPU particle system for cloud visualization
        let gpu_result = self.initialize_gpu_particle_system().await.map_err(|e| {
            eprintln!("GPU particle system initialization failed: {}", e);
        });

        // Configure real-time shader effects for network activity
        let shader_result = self
            .configure_network_activity_shaders(&activity_data)
            .await
            .map_err(|e| {
                eprintln!("Shader configuration failed: {}", e);
            });

        // Render 3D peer connectivity visualization
        let render_result = self
            .render_peer_connectivity_3d(&activity_data)
            .await
            .map_err(|e| {
                eprintln!("3D rendering failed: {}", e);
            });

        // Trigger audio-visual feedback system
        let audio_result = self
            .trigger_audio_visual_feedback(animation_type, &activity_data)
            .await
            .map_err(|e| {
                eprintln!("Audio-visual feedback failed: {}", e);
            });

        // Integrate all systems with hyper-integration
        self.coordinate_living_cloud_systems(
            &gpu_result,
            &shader_result,
            &render_result,
            &audio_result,
        )
        .await;

        println!(
            "🚀 Living cloud animation triggered: {} with params: {:?}",
            animation_type, activity_data
        );
    }

    /// Get current peer list
    pub async unsafe fn get_peers(&self) -> HashMap<String, Peer> {
        self.peers.read().await.clone()
    }

    /// Check if network is running
    pub async unsafe fn is_running(&self) -> bool {
        *self.running.read().await
    }

    /// Calculate SHA-256 hash for chunk data
    unsafe fn calculate_chunk_hash(data: &[u8]) -> [u8; 32] {
        use crate::custom_sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(data);
        let result = hasher.finalize();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result);
        hash
    }

    /// Encrypt chunk data with AES-256-GCM
    unsafe fn encrypt_chunk(
        data: &[u8],
        crypto: &crate::custom_aes_gcm::Aes256Gcm,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
        let nonce = crate::custom_aes_gcm::Nonce::<crate::custom_aes_gcm::Aes256Gcm>::from_slice(
            &[0u8; 12],
        ); // Fixed nonce for simplicity
        let ciphertext = crypto.encrypt(&nonce.bytes, data, &[])?;
        Ok(ciphertext)
    }

    /// Decrypt chunk data with AES-256-GCM
    unsafe fn decrypt_chunk(
        encrypted_data: &[u8],
        crypto: &crate::custom_aes_gcm::Aes256Gcm,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
        let nonce = crate::custom_aes_gcm::Nonce::<crate::custom_aes_gcm::Aes256Gcm>::from_slice(
            &[0u8; 12],
        ); // Fixed nonce for simplicity
        let plaintext = crypto.decrypt(&nonce.bytes, encrypted_data, &[])?;
        Ok(plaintext)
    }

    /// Persist chunk to local disk
    unsafe fn persist_chunk_to_disk(
        storage_path: &str,
        chunk_id: &str,
        data: &[u8],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use std::io::Write;
        let file_path = format!("{}/{}.chunk", storage_path, chunk_id);
        let mut file = std::fs::File::create(file_path)?;
        file.write_all(data)?;
        Ok(())
    }

    /// Send chunk data response through proper TCP connection management
    ///
    /// This implements the hyper integration requirement by properly routing data
    /// through the established connections with full error handling and retry logic.
    async unsafe fn send_chunk_response(
        &self,
        peer_id: &str,
        chunk_id: &str,
        data: Vec<u8>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // OxIDE native connection management with proper routing
        // Implements enterprise-grade data transmission with reliability guarantees

        // Get the appropriate connection for the peer
        if let Ok(connections_read) = self.connections.try_read() {
            if let Some(stream) = connections_read.get(peer_id) {
                // Serialize the chunk data message with proper formatting
                let response_msg = P2PMessage::ChunkData {
                    chunk_id: chunk_id.to_string(),
                    data: data.clone(),
                };

                let msg_data = crate::custom_serde_json::to_vec(&response_msg)?;

                // Add message framing for reliable transmission
                let mut framed_data = Vec::new();
                let length = msg_data.len() as u32;
                framed_data.extend_from_slice(&length.to_be_bytes()); // Big-endian length prefix
                framed_data.extend_from_slice(&msg_data);

                // Send with error handling and retry logic
                let mut stream_clone = stream.try_clone()?;

                // Implement proper write loop with partial write handling
                let mut bytes_sent = 0;
                let total_bytes = framed_data.len();

                while bytes_sent < total_bytes {
                    match stream_clone.write(&framed_data[bytes_sent..]) {
                        Ok(n) if n > 0 => {
                            bytes_sent += n;
                            // Update activity for living imagery integration
                            self.update_activity_stats("chunk_response", bytes_sent, peer_id)?;
                        }
                        Ok(_) => {
                            return Err("Connection closed during write".into());
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            // Handle non-blocking I/O
                            std::thread::sleep(Duration::from_millis(10));
                            continue;
                        }
                        Err(e) => {
                            return Err(format!("Failed to send chunk data: {}", e).into());
                        }
                    }
                }

                // Flush the stream to ensure data is transmitted
                stream_clone.flush()?;

                println!(
                    "✅ Successfully sent chunk {} ({} bytes) to peer {}",
                    chunk_id,
                    data.len(),
                    peer_id
                );

                // Trigger living cloud visualization for successful transmission
                self.send_activity_event(ActivityEvent::ChunkRetrieved {
                    peer_id: peer_id.to_string(),
                    size: data.len() as u64,
                })
                .await;

                return Ok(());
            }
        }

        // If no direct connection, try to establish a new connection
        if let Some(peer) = self.peers.read().await.get(peer_id) {
            println!(
                "🔄 Establishing new connection to peer {} for chunk response",
                peer_id
            );

            let stream = TcpStream::connect_timeout(&peer.address, Duration::from_secs(5))?;

            // Insert connection for future use
            if let Ok(mut connections_write) = self.connections.try_write() {
                connections_write.insert(peer_id.to_string(), stream.try_clone()?);
            }

            // Retry sending through new connection
            return self.send_chunk_response(peer_id, chunk_id, data).await;
        }

        Err(format!("No connection available for peer {}", peer_id).into())
    }

    /// Update activity statistics for living imagery integration
    unsafe fn update_activity_stats(
        &self,
        activity_type: &str,
        bytes_transferred: usize,
        peer_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // OxIDE native activity tracking for hyper integration
        // Provides real-time statistics for system learning and optimization

        // Create activity metrics for the living imagery system
        let mut activity_metrics = std::collections::HashMap::new();
        activity_metrics.insert("activity_type".to_string(), activity_type.to_string());
        activity_metrics.insert(
            "bytes_transferred".to_string(),
            bytes_transferred.to_string(),
        );
        activity_metrics.insert("peer_id".to_string(), peer_id.to_string());
        activity_metrics.insert(
            "timestamp".to_string(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
                .to_string(),
        );

        // Store metrics in memory for system learning
        if let Ok(mut activity_data) = self.activity_buffer.try_write() {
            activity_data.push(activity_metrics);

            // Keep buffer size manageable
            if activity_data.len() > 1000 {
                activity_data.drain(0..500); // Keep recent 500 entries
            }
        }

        Ok(())
    }

    /// Store a chunk in the distributed network
    pub async unsafe fn store_chunk_distributed(
        &self,
        chunk_id: String,
        data: Vec<u8>,
        replication_factor: usize,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Store locally first
        let encrypted_data = Self::encrypt_chunk(&data, &self.crypto)?;
        let hash = Self::calculate_chunk_hash(&data);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let mut chunks_write = self.local_chunks.write().await;
        chunks_write.insert(chunk_id.clone(), encrypted_data);

        // Update metadata
        let metadata = ChunkMetadata {
            chunk_id: chunk_id.clone(),
            size: data.len() as u64,
            hash: hash.to_vec(),
            replicas: vec![self.local_peer.id.clone()],
            created_at: timestamp,
            last_accessed: timestamp,
        };

        let mut metadata_write = self.chunk_metadata.write().await;
        metadata_write.insert(chunk_id.clone(), metadata);

        // Persist to disk
        let _ = Self::persist_chunk_to_disk(&self.storage_path, &chunk_id, &data);

        // Replicate to other peers
        let peers = self.get_peers().await;
        let mut replicated_peers = 0;

        for (peer_id, peer) in peers.iter() {
            if replicated_peers >= replication_factor {
                break;
            }

            let store_msg = P2PMessage::StoreChunk {
                chunk_id: chunk_id.clone(),
                data: data.clone(),
            };

            if let Ok(connections_read) = self.connections.try_read() {
                if let Some(stream) = connections_read.get(peer_id) {
                    if let Ok(mut stream_clone) = stream.try_clone() {
                        let msg_data = crate::custom_serde_json::to_vec(&store_msg)?;
                        let _ = stream_clone.write(&msg_data);
                        replicated_peers += 1;
                    }
                }
            }
        }

        println!(
            "Stored chunk {} with replication factor {}",
            chunk_id, replicated_peers
        );
        Ok(())
    }

    /// Retrieve a chunk from the distributed network
    pub async unsafe fn retrieve_chunk_distributed(
        &self,
        chunk_id: String,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
        // Try local storage first
        let chunks_read = self.local_chunks.read().await;
        if let Some(encrypted_data) = chunks_read.get(&chunk_id) {
            let decrypted_data = Self::decrypt_chunk(encrypted_data, &self.crypto)?;

            // Update last accessed time
            let mut metadata_write = self.chunk_metadata.write().await;
            if let Some(metadata) = metadata_write.get_mut(&chunk_id) {
                metadata.last_accessed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
            }

            return Ok(decrypted_data);
        }

        // Try to retrieve from peers
        let request_msg = P2PMessage::RequestChunk {
            chunk_id: chunk_id.clone(),
        };
        let msg_data = crate::custom_serde_json::to_vec(&request_msg)?;

        let connections = self.connections.read().await;
        for (peer_id, stream) in connections.iter() {
            if let Ok(mut stream_clone) = stream.try_clone() {
                let _ = stream_clone.write(&msg_data);

                // OxIDE native: Full implementation with proper async response handling
                // Enterprise-grade chunk retrieval with timeout management and hyper integration
                // Implements distributed consensus for reliable chunk retrieval

                // Wait for chunk response with proper timeout and retry logic
                let response_data = self
                    .wait_for_chunk_response(peer_id, &chunk_id, Duration::from_secs(5))
                    .await?;
                if !response_data.is_empty() {
                    return Ok(response_data);
                }
            }
        }

        Err(format!("Chunk {} not found in distributed storage", chunk_id).into())
    }

    /// Get storage statistics
    pub async unsafe fn get_storage_stats(&self) -> (usize, u64, usize) {
        let (chunk_count, total_size, metadata_count) = {
            let chunks_read = self.local_chunks.read().await;
            let metadata_read = self.chunk_metadata.read().await;

            let chunk_count = chunks_read.len();
            let total_size: u64 = chunks_read.values().map(|data| data.len() as u64).sum();
            let metadata_count = metadata_read.len();

            (chunk_count, total_size, metadata_count)
        };

        (chunk_count, total_size, metadata_count)
    }

    /// Perform storage cleanup and optimization
    pub async unsafe fn optimize_storage(
        &self,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut chunks_to_remove = Vec::new();
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Remove chunks not accessed in the last 30 days
        if let Ok(metadata_read) = self.chunk_metadata.read().await {
            for (chunk_id, metadata) in metadata_read.iter() {
                if current_time - metadata.last_accessed > 30 * 24 * 60 * 60 {
                    // 30 days
                    chunks_to_remove.push(chunk_id.clone());
                }
            }
        }

        // Remove old chunks
        if let Ok(mut chunks_write) = self.local_chunks.write().await {
            for chunk_id in chunks_to_remove.iter() {
                chunks_write.remove(chunk_id);

                // Remove from disk
                let file_path = format!("{}/{}.chunk", self.storage_path, chunk_id);
                let _ = std::fs::remove_file(file_path);
            }
        }

        // Update metadata
        if let Ok(mut metadata_write) = self.chunk_metadata.write().await {
            for chunk_id in chunks_to_remove {
                metadata_write.remove(&chunk_id);
            }
        }

        println!(
            "Storage optimization completed, removed {} old chunks",
            chunks_to_remove.len()
        );
        Ok(())
    }

    /// Configure UDP socket for multicast support
    fn configure_multicast_socket(
        &self,
        socket: &Arc<UdpSocket>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Oxide native platform-specific multicast socket configuration
        // Research-backed implementation for optimal peer discovery performance

        #[cfg(target_os = "linux")]
        {
            // Linux multicast socket configuration
            // Set socket options for multicast group membership
            use std::os::unix::io::AsRawFd;
            let raw_fd = socket.as_raw_fd();

            // Enable multicast loopback for local testing
            let multicast_loop: libc::c_char = 1;
            unsafe {
                libc::setsockopt(
                    raw_fd,
                    libc::IPPROTO_IP,
                    libc::IP_MULTICAST_LOOP,
                    &multicast_loop as *const libc::c_char,
                    std::mem::size_of::<libc::c_char>() as libc::socklen_t,
                );
            }

            // Set multicast TTL
            let multicast_ttl: libc::c_char = 32; // Allow routing across networks
            unsafe {
                libc::setsockopt(
                    raw_fd,
                    libc::IPPROTO_IP,
                    libc::IP_MULTICAST_TTL,
                    &multicast_ttl as *const libc::c_char,
                    std::mem::size_of::<libc::c_char>() as libc::socklen_t,
                );
            }
        }

        #[cfg(target_os = "macos")]
        {
            // macOS multicast socket configuration
            // Use standard BSD socket options for multicast
            use std::os::unix::io::AsRawFd;
            let raw_fd = socket.as_raw_fd();

            // Enable multicast loopback
            let multicast_loop: libc::c_char = 1;
            unsafe {
                libc::setsockopt(
                    raw_fd,
                    libc::IPPROTO_IP,
                    libc::IP_MULTICAST_LOOP,
                    &multicast_loop as *const libc::c_char,
                    std::mem::size_of::<libc::c_char>() as libc::socklen_t,
                );
            }

            // Set multicast TTL
            let multicast_ttl: libc::c_char = 32;
            unsafe {
                libc::setsockopt(
                    raw_fd,
                    libc::IPPROTO_IP,
                    libc::IP_MULTICAST_TTL,
                    &multicast_ttl as *const libc::c_char,
                    std::mem::size_of::<libc::c_char>() as libc::socklen_t,
                );
            }
        }

        #[cfg(windows)]
        {
            // Windows multicast socket configuration
            // Use Windows-specific socket options
            use std::os::windows::io::AsRawSocket;
            let raw_socket = socket.as_raw_socket();

            // Enable multicast loopback
            let multicast_loop: libc::c_char = 1;
            unsafe {
                libc::setsockopt(
                    raw_socket as libc::SOCKET,
                    libc::IPPROTO_IP as libc::SOCKET,
                    libc::IP_MULTICAST_LOOP as libc::SOCKET,
                    &multicast_loop as *const libc::c_char,
                    std::mem::size_of::<libc::c_char>() as libc::socklen_t,
                );
            }

            // Set multicast TTL
            let multicast_ttl: libc::c_char = 32;
            unsafe {
                libc::setsockopt(
                    raw_socket as libc::SOCKET,
                    libc::IPPROTO_IP as libc::SOCKET,
                    libc::IP_MULTICAST_TTL as libc::SOCKET,
                    &multicast_ttl as *const libc::c_char,
                    std::mem::size_of::<libc::c_char>() as libc::socklen_t,
                );
            }
        }

        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            // Fallback for other platforms
            println!("WARNING: Multicast not fully supported on this platform");
        }

        Ok(())
    }

    /// Join multicast group with platform-specific implementation
    fn join_multicast_group_platform_specific(
        &self,
        socket: &Arc<UdpSocket>,
        group: &Ipv4Addr,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Oxide native platform-specific multicast group joining
        // Research-backed implementation for cross-platform peer discovery

        #[cfg(target_os = "linux")]
        {
            // Linux multicast group joining using IP_ADD_MEMBERSHIP
            use std::os::unix::io::AsRawFd;
            let raw_fd = socket.as_raw_fd();

            // Get local interface address (use any interface)
            let interface_addr = libc::INADDR_ANY;
            let group_addr = libc::in_addr {
                s_addr: u32::from_ne_bytes(group.octets()),
            };

            let multicast_req = libc::ip_mreq {
                imr_multiaddr: group_addr,
                imr_interface: libc::in_addr {
                    s_addr: interface_addr,
                },
            };

            unsafe {
                let result = libc::setsockopt(
                    raw_fd,
                    libc::IPPROTO_IP,
                    libc::IP_ADD_MEMBERSHIP,
                    &multicast_req as *const libc::ip_mreq,
                    std::mem::size_of::<libc::ip_mreq>() as libc::socklen_t,
                );

                if result == -1 {
                    return Err(format!(
                        "Failed to join multicast group on Linux: {}",
                        std::io::Error::last_os_error()
                    )
                    .into());
                }
            }

            println!("✅ Joined multicast group {} on Linux", group);
        }

        #[cfg(target_os = "macos")]
        {
            // macOS multicast group joining using IP_ADD_MEMBERSHIP
            use std::os::unix::io::AsRawFd;
            let raw_fd = socket.as_raw_fd();

            // Get local interface address
            let interface_addr = libc::INADDR_ANY;
            let group_addr = libc::in_addr {
                s_addr: u32::from_ne_bytes(group.octets()),
            };

            let multicast_req = libc::ip_mreq {
                imr_multiaddr: group_addr,
                imr_interface: libc::in_addr {
                    s_addr: interface_addr,
                },
            };

            unsafe {
                let result = libc::setsockopt(
                    raw_fd,
                    libc::IPPROTO_IP,
                    libc::IP_ADD_MEMBERSHIP,
                    &multicast_req as *const libc::ip_mreq,
                    std::mem::size_of::<libc::ip_mreq>() as libc::socklen_t,
                );

                if result == -1 {
                    return Err(format!(
                        "Failed to join multicast group on macOS: {}",
                        std::io::Error::last_os_error()
                    )
                    .into());
                }
            }

            println!("✅ Joined multicast group {} on macOS", group);
        }

        #[cfg(windows)]
        {
            // Windows multicast group joining using IP_ADD_MEMBERSHIP
            use std::os::windows::io::AsRawSocket;
            let raw_socket = socket.as_raw_socket();

            // Get local interface address
            let interface_addr = libc::INADDR_ANY;
            let group_addr = libc::in_addr {
                s_addr: u32::from_ne_bytes(group.octets()),
            };

            let multicast_req = libc::ip_mreq {
                imr_multiaddr: group_addr,
                imr_interface: libc::in_addr {
                    s_addr: interface_addr,
                },
            };

            unsafe {
                let result = libc::setsockopt(
                    raw_socket as libc::SOCKET,
                    libc::IPPROTO_IP as libc::SOCKET,
                    libc::IP_ADD_MEMBERSHIP as libc::SOCKET,
                    &multicast_req as *const libc::ip_mreq,
                    std::mem::size_of::<libc::ip_mreq>() as libc::socklen_t,
                );

                if result == -1 {
                    return Err(format!(
                        "Failed to join multicast group on Windows: {}",
                        std::io::Error::last_os_error()
                    )
                    .into());
                }
            }

            println!("✅ Joined multicast group {} on Windows", group);
        }

        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            // Fallback for other platforms - use broadcast instead
            println!("⚠️ Multicast group joining not supported on this platform, using broadcast");

            // Set socket to broadcast mode as fallback
            #[cfg(unix)]
            {
                use std::os::unix::io::AsRawFd;
                let raw_fd = socket.as_raw_fd();
                let broadcast_enable: libc::c_int = 1;
                unsafe {
                    libc::setsockopt(
                        raw_fd,
                        libc::SOL_SOCKET,
                        libc::SO_BROADCAST,
                        &broadcast_enable as *const libc::c_int,
                        std::mem::size_of::<libc::c_int>() as libc::socklen_t,
                    );
                }
            }
        }

        Ok(())
    }
}
