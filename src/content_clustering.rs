//! Content Clustering System for File Relationship Analysis
//!
//! This module analyzes file relationships and creates clusters similar to molecular structures,
//! enabling intelligent file grouping for the living cloud visualization.

use crate::custom_serde::{Deserialize, Error, Serialize, SerializeSeq};
use crate::distributed_storage::DistributedFile;
use crate::p2p_cloud::{ActivityEvent, P2PNetwork};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::SystemTime;

/// File relationship types
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RelationshipType {
    /// Files created/modified around the same time
    Temporal,
    /// Files with similar content patterns
    ContentSimilarity,
    /// Files accessed together frequently
    AccessPattern,
    /// Files with similar metadata (type, size, etc.)
    MetadataSimilarity,
    /// Files that are part of the same project or workflow
    ProjectRelated,
    /// Files that reference each other
    Referential,
}

impl crate::custom_serde::Serialize for RelationshipType {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let discriminant = match self {
            RelationshipType::Temporal => 0u8,
            RelationshipType::ContentSimilarity => 1u8,
            RelationshipType::AccessPattern => 2u8,
            RelationshipType::MetadataSimilarity => 3u8,
            RelationshipType::ProjectRelated => 4u8,
            RelationshipType::Referential => 5u8,
        };
        serializer.serialize_u8(discriminant)
    }
}

impl<'de> Deserialize<'de> for RelationshipType {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Visitor;

        impl<'de> crate::custom_serde::Visitor<'de> for Visitor {
            type Value = RelationshipType;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("RelationshipType")
            }

            fn visit_u8(self, v: u8) -> Result<Self::Value, Self::Error> {
                match v {
                    0 => Ok(RelationshipType::Temporal),
                    1 => Ok(RelationshipType::ContentSimilarity),
                    2 => Ok(RelationshipType::AccessPattern),
                    3 => Ok(RelationshipType::MetadataSimilarity),
                    4 => Ok(RelationshipType::ProjectRelated),
                    5 => Ok(RelationshipType::Referential),
                    _ => Err(Self::Error::custom("Invalid RelationshipType")),
                }
            }

            fn visit_none(self) -> Result<Self::Value, Self::Error> {
                Err(Self::Error::custom("unexpected none"))
            }

            fn visit_some<D>(self, _deserializer: D) -> Result<Self::Value, Self::Error>
            where
                D: crate::custom_serde::Deserializer<'de>,
            {
                unreachable!()
            }

            fn visit_newtype_struct<T>(self, _t: &T) -> Result<Self::Value, Self::Error>
            where
                T: ?Sized,
            {
                Err(Self::Error::custom("unexpected newtype_struct"))
            }

            fn visit_enum<A>(self, _data: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::EnumAccess<'de>,
            {
                Err(A::Error::custom("unexpected enum"))
            }

            fn visit_map<A>(self, _map: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::MapAccess<'de>,
            {
                unreachable!()
            }
            fn visit_bool(self, _v: bool) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i8(self, _v: i8) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i16(self, _v: i16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i32(self, _v: i32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i64(self, _v: i64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u16(self, _v: u16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u32(self, _v: u32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u64(self, _v: u64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f32(self, _v: f32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f64(self, _v: f64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_str(self, _v: &str) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_bytes(self, _v: &[u8]) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
        }
        deserializer.deserialize_u8(Visitor)
    }
}

/// File relationship edge
#[derive(Debug, Clone)]
pub struct FileRelationship {
    pub file_a: String,
    pub file_b: String,
    pub relationship_type: RelationshipType,
    pub strength: f64, // 0.0 to 1.0
    pub last_updated: u64,
}

/// File cluster (molecular structure)
#[derive(Debug, Clone)]
pub struct FileCluster {
    pub id: String,
    pub name: String,
    pub files: HashSet<String>,
    pub centroid: Vec<f64>, // Feature vector centroid
    pub relationships: Vec<FileRelationship>,
    pub cluster_type: ClusterType,
    pub created_at: u64,
    pub last_updated: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClusterType {
    /// Project-based clusters
    Project,
    /// Time-based clusters (daily, weekly)
    Temporal,
    /// Content-based clusters
    Content,
    /// Access pattern clusters
    Usage,
    /// Custom user-defined clusters
    Custom,
}

/// Clustering configuration
#[derive(Debug, Clone)]
pub struct ClusteringConfig {
    pub similarity_threshold: f64,
    pub max_cluster_size: usize,
    pub temporal_window_days: u64,
    pub enable_auto_clustering: bool,
    pub feature_dimensions: usize,
    pub min_relationship_strength: f64,
}

impl Default for ClusteringConfig {
    fn default() -> Self {
        Self {
            similarity_threshold: 0.7,
            max_cluster_size: 100,
            temporal_window_days: 7,
            enable_auto_clustering: true,
            feature_dimensions: 128,
            min_relationship_strength: 0.3,
        }
    }
}

/// Content clustering engine
pub struct ContentClustering {
    config: ClusteringConfig,
    files: Arc<std::sync::RwLock<HashMap<String, DistributedFile>>>,
    clusters: Arc<std::sync::RwLock<HashMap<String, FileCluster>>>,
    relationships: Arc<std::sync::RwLock<Vec<FileRelationship>>>,
    feature_extractor: FeatureExtractor,
    p2p_network: Arc<P2PNetwork>,
}

impl ContentClustering {
    pub async fn new(
        config: ClusteringConfig,
        p2p_network: Arc<P2PNetwork>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let feature_dimensions = config.feature_dimensions;
        Ok(Self {
            config,
            files: Arc::new(std::sync::RwLock::new(HashMap::new())),
            clusters: Arc::new(std::sync::RwLock::new(HashMap::new())),
            relationships: Arc::new(std::sync::RwLock::new(Vec::new())),
            feature_extractor: FeatureExtractor::new(feature_dimensions),
            p2p_network,
        })
    }

    /// Add a file to the clustering system
    pub async fn add_file(
        &self,
        file: DistributedFile,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let file_id = file.id.clone();
        let features = self.feature_extractor.extract_features(&file);

        // Store file
        {
            let mut files = self.files.write().unwrap();
            files.insert(file_id.clone(), file);
        }

        // Find relationships with existing files
        self.update_relationships(&file_id, &features).await?;

        // Auto-cluster if enabled
        if self.config.enable_auto_clustering {
            self.auto_cluster_file(&file_id, &features).await?;
        }

        // Send activity event
        unsafe {
            self.p2p_network
                .send_activity_event(ActivityEvent::PeerJoined {
                    peer_id: file_id.clone(),
                })
                .await;
        }

        Ok(())
    }

    /// Update relationships for a new file
    async fn update_relationships(
        &self,
        file_id: &str,
        features: &[f64],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let files = self.files.read().unwrap().clone();
        let mut new_relationships = Vec::new();

        for (existing_id, existing_file) in files.iter() {
            if existing_id == file_id {
                continue;
            }

            let existing_features = self.feature_extractor.extract_features(existing_file);
            let similarity = self.calculate_similarity(features, &existing_features);

            if similarity >= self.config.min_relationship_strength {
                let relationship_type =
                    self.determine_relationship_type(&files[file_id], existing_file, similarity);

                let relationship = FileRelationship {
                    file_a: file_id.to_string(),
                    file_b: existing_id.clone(),
                    relationship_type,
                    strength: similarity,
                    last_updated: SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)?
                        .as_secs(),
                };

                new_relationships.push(relationship);
            }
        }

        // Add relationships
        {
            let mut relationships = self.relationships.write().unwrap();
            relationships.extend(new_relationships);
        }

        Ok(())
    }

    /// Auto-cluster a file based on relationships
    async fn auto_cluster_file(
        &self,
        file_id: &str,
        features: &[f64],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let relationships = self.relationships.read().unwrap().clone();
        let file_relationships: Vec<_> = relationships
            .iter()
            .filter(|r| r.file_a == file_id || r.file_b == file_id)
            .collect();

        if file_relationships.is_empty() {
            // Create new singleton cluster
            self.create_singleton_cluster(file_id, features).await?;
        } else {
            // Find best cluster to join
            let best_cluster = self.find_best_cluster(file_id, &file_relationships).await?;

            if let Some(cluster_id) = best_cluster {
                self.add_to_cluster(&cluster_id, file_id, features).await?;
            } else {
                self.create_singleton_cluster(file_id, features).await?;
            }
        }

        Ok(())
    }

    /// Create a singleton cluster for a file
    async fn create_singleton_cluster(
        &self,
        file_id: &str,
        features: &[f64],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cluster_id = format!("cluster_{}", file_id);
        let files = self.files.read().unwrap();
        let file = &files[file_id];

        let cluster = FileCluster {
            id: cluster_id.clone(),
            name: format!("Cluster for {}", file.name),
            files: HashSet::from([file_id.to_string()]),
            centroid: features.to_vec(),
            relationships: Vec::new(),
            cluster_type: ClusterType::Content,
            created_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)?
                .as_secs(),
            last_updated: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)?
                .as_secs(),
        };

        let mut clusters = self.clusters.write().unwrap();
        clusters.insert(cluster_id, cluster);

        Ok(())
    }

    /// Find the best cluster for a file
    async fn find_best_cluster(
        &self,
        file_id: &str,
        relationships: &[&FileRelationship],
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        let clusters = self.clusters.read().unwrap();
        let mut best_cluster = None;
        let mut best_score = 0.0;

        for (cluster_id, cluster) in clusters.iter() {
            if cluster.files.contains(file_id) {
                continue; // Already in this cluster
            }

            let score = self.calculate_cluster_fit(file_id, cluster, relationships);
            if score > best_score && score > self.config.similarity_threshold {
                best_score = score;
                best_cluster = Some(cluster_id.clone());
            }
        }

        Ok(best_cluster)
    }

    /// Add file to existing cluster
    async fn add_to_cluster(
        &self,
        cluster_id: &str,
        file_id: &str,
        features: &[f64],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut clusters = self.clusters.write().unwrap();

        if let Some(cluster) = clusters.get_mut(cluster_id) {
            cluster.files.insert(file_id.to_string());

            // Update centroid
            cluster.centroid = self.recalculate_centroid(cluster, features);

            cluster.last_updated = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)?
                .as_secs();
        }

        Ok(())
    }

    /// Calculate how well a file fits into a cluster
    fn calculate_cluster_fit(
        &self,
        file_id: &str,
        cluster: &FileCluster,
        relationships: &[&FileRelationship],
    ) -> f64 {
        let mut total_strength = 0.0;
        let mut connection_count = 0;

        for relationship in relationships {
            let other_file = if relationship.file_a == file_id {
                &relationship.file_b
            } else {
                &relationship.file_a
            };

            if cluster.files.contains(other_file) {
                total_strength += relationship.strength;
                connection_count += 1;
            }
        }

        if connection_count == 0 {
            return 0.0;
        }

        // Average relationship strength within cluster
        total_strength / connection_count as f64
    }

    /// Recalculate cluster centroid after adding a file
    fn recalculate_centroid(&self, cluster: &FileCluster, new_features: &[f64]) -> Vec<f64> {
        let mut all_features = Vec::new();

        // Collect features from all files in cluster
        let files = self.files.read().unwrap();
        for file_id in &cluster.files {
            if let Some(file) = files.get(file_id) {
                let features = self.feature_extractor.extract_features(file);
                all_features.push(features);
            }
        }

        // Add new file features
        all_features.push(new_features.to_vec());

        // Calculate mean of all features
        if all_features.is_empty() {
            return new_features.to_vec();
        }

        let dimensions = all_features[0].len();
        let mut centroid = vec![0.0; dimensions];

        for features in &all_features {
            for (i, &value) in features.iter().enumerate() {
                centroid[i] += value;
            }
        }

        for value in &mut centroid {
            *value /= all_features.len() as f64;
        }

        centroid
    }

    /// Determine relationship type between two files
    fn determine_relationship_type(
        &self,
        file_a: &DistributedFile,
        file_b: &DistributedFile,
        similarity: f64,
    ) -> RelationshipType {
        // Check temporal proximity
        let time_diff = (file_a.created_at as i64 - file_b.created_at as i64).abs();
        let temporal_window = self.config.temporal_window_days * 24 * 60 * 60; // Convert to seconds

        if time_diff < temporal_window as i64 {
            return RelationshipType::Temporal;
        }

        // Check content similarity
        if similarity > 0.8 {
            return RelationshipType::ContentSimilarity;
        }

        // Check metadata similarity
        if self.metadata_similarity(file_a, file_b) > 0.7 {
            return RelationshipType::MetadataSimilarity;
        }

        RelationshipType::ContentSimilarity
    }

    /// Calculate metadata similarity
    fn metadata_similarity(&self, file_a: &DistributedFile, file_b: &DistributedFile) -> f64 {
        let mut similarity = 0.0;
        let mut factors = 0.0;

        // Size similarity (inverse of relative difference)
        let size_ratio = file_a.size.min(file_b.size) as f64 / file_a.size.max(file_b.size) as f64;
        similarity += size_ratio;
        factors += 1.0;

        // Chunk count similarity
        let chunk_ratio = file_a.total_chunks.min(file_b.total_chunks) as f64
            / file_a.total_chunks.max(file_b.total_chunks) as f64;
        similarity += chunk_ratio;
        factors += 1.0;

        similarity / factors
    }

    /// Calculate feature vector similarity (cosine similarity)
    fn calculate_similarity(&self, features_a: &[f64], features_b: &[f64]) -> f64 {
        let mut dot_product = 0.0;
        let mut norm_a = 0.0;
        let mut norm_b = 0.0;

        for i in 0..features_a.len().min(features_b.len()) {
            dot_product += features_a[i] * features_b[i];
            norm_a += features_a[i] * features_a[i];
            norm_b += features_b[i] * features_b[i];
        }

        if norm_a == 0.0 || norm_b == 0.0 {
            return 0.0;
        }

        dot_product / (norm_a.sqrt() * norm_b.sqrt())
    }

    /// Get clusters for visualization
    pub async fn get_clusters(&self) -> HashMap<String, FileCluster> {
        self.clusters.read().unwrap().clone()
    }

    /// Get relationships for a file
    pub async fn get_file_relationships(&self, file_id: &str) -> Vec<FileRelationship> {
        let relationships = self.relationships.read().unwrap();
        relationships
            .iter()
            .filter(|r| r.file_a == file_id || r.file_b == file_id)
            .cloned()
            .collect()
    }

    /// Force reclustering of all files
    pub async fn reclustering(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Clear existing clusters
        {
            let mut clusters = self.clusters.write().unwrap();
            clusters.clear();
        }

        // Re-cluster all files
        let files = self.files.read().unwrap().clone();
        for (file_id, file) in files {
            let features = self.feature_extractor.extract_features(&file);
            self.auto_cluster_file(&file_id, &features).await?;
        }

        Ok(())
    }

    /// Get clustering statistics
    pub async fn get_stats(&self) -> HashMap<String, u64> {
        let mut stats = HashMap::new();

        let clusters = self.clusters.read().unwrap();
        let relationships = self.relationships.read().unwrap();
        let files = self.files.read().unwrap();

        stats.insert("total_files".to_string(), files.len() as u64);
        stats.insert("total_clusters".to_string(), clusters.len() as u64);
        stats.insert(
            "total_relationships".to_string(),
            relationships.len() as u64,
        );

        let total_clustered_files: usize = clusters.values().map(|c| c.files.len()).sum();
        stats.insert("clustered_files".to_string(), total_clustered_files as u64);

        stats
    }
}

/// Feature extractor for files
pub struct FeatureExtractor {
    dimensions: usize,
}

impl FeatureExtractor {
    pub fn new(dimensions: usize) -> Self {
        Self { dimensions }
    }

    /// Extract feature vector from file metadata
    pub fn extract_features(&self, file: &DistributedFile) -> Vec<f64> {
        let mut features = Vec::with_capacity(self.dimensions);

        // Size-based features
        features.push((file.size as f64).log2().max(0.0) / 50.0); // Normalized log size
        features.push((file.total_chunks as f64).log2().max(0.0) / 10.0); // Normalized log chunks

        // Time-based features
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let age_days = (now - file.created_at) as f64 / (24.0 * 60.0 * 60.0);
        features.push(age_days.min(365.0) / 365.0); // Normalized age in years

        // Content-based features (simplified)
        let hash_string: String = file.hash.iter().map(|b| format!("{:02x}", b)).collect();
        let hash_bytes = unsafe { crate::custom_hex::decode(&hash_string).unwrap_or_default() };
        for byte in hash_bytes.iter().take(16) {
            features.push(*byte as f64 / 255.0);
        }

        // Pad or truncate to required dimensions
        while features.len() < self.dimensions {
            features.push(0.0);
        }
        features.truncate(self.dimensions);

        features
    }
}

// Custom serialization implementations for zero-external-dependencies
impl crate::custom_serde::Serialize for FileRelationship {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(5))?;
        seq.serialize_element(&self.file_a)?;
        seq.serialize_element(&self.file_b)?;
        seq.serialize_element(&self.relationship_type)?;
        seq.serialize_element(&self.strength)?;
        seq.serialize_element(&self.last_updated)?;
        seq.end()
    }
}

impl<'de> crate::custom_serde::Deserialize<'de> for FileRelationship {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct VisitorImpl;

        impl<'de> crate::custom_serde::Visitor<'de> for VisitorImpl {
            type Value = FileRelationship;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("FileRelationship sequence")
            }
            fn visit_seq<A: crate::custom_serde::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, Self::Error> {
                let file_a = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("file_a"))?;
                let file_b = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("file_b"))?;
                let relationship_type = seq.next_element()?.ok_or_else(|| {
                    crate::custom_serde::Error::missing_field("relationship_type")
                })?;
                let strength = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("strength"))?;
                let last_updated = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("last_updated"))?;
                Ok(FileRelationship {
                    file_a,
                    file_b,
                    relationship_type,
                    strength,
                    last_updated,
                })
            }
            fn visit_bool(self, _v: bool) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i8(self, _v: i8) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i16(self, _v: i16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i32(self, _v: i32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i64(self, _v: i64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u8(self, v: u8) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u16(self, _v: u16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u32(self, _v: u32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u64(self, _v: u64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f32(self, _v: f32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f64(self, _v: f64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_str(self, _v: &str) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_bytes(self, _v: &[u8]) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_none(self) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, Self::Error>
            where
                D: crate::custom_serde::Deserializer<'de>,
            {
                unreachable!()
            }
            fn visit_newtype_struct<T>(self, _t: &T) -> Result<Self::Value, Self::Error>
            where
                T: ?Sized,
            {
                unreachable!()
            }
            fn visit_enum<A>(self, _data: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::EnumAccess<'de>,
            {
                unreachable!()
            }
            fn visit_map<A>(self, _map: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::MapAccess<'de>,
            {
                unreachable!()
            }
            fn visit_char(self, _v: char) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_borrowed_str(self, _v: &'de str) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_borrowed_bytes(self, _v: &'de [u8]) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_byte_buf(self, _v: Vec<u8>) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_unit(self) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
        }

        deserializer.deserialize_seq(VisitorImpl)
    }
}

impl crate::custom_serde::Serialize for FileCluster {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(8))?;
        seq.serialize_element(&self.id)?;
        seq.serialize_element(&self.name)?;
        seq.serialize_element(&self.files)?;
        seq.serialize_element(&self.centroid)?;
        seq.serialize_element(&self.relationships)?;
        seq.serialize_element(&self.cluster_type)?;
        seq.serialize_element(&self.created_at)?;
        seq.serialize_element(&self.last_updated)?;
        seq.end()
    }
}

impl<'de> crate::custom_serde::Deserialize<'de> for FileCluster {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct VisitorImpl;

        impl<'de> crate::custom_serde::Visitor<'de> for VisitorImpl {
            type Value = FileCluster;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("FileCluster sequence")
            }
            fn visit_seq<A: crate::custom_serde::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, Self::Error> {
                let id = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("id"))?;
                let name = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("name"))?;
                let files = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("files"))?;
                let centroid = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("centroid"))?;
                let relationships = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("relationships"))?;
                let cluster_type = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("cluster_type"))?;
                let created_at = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("created_at"))?;
                let last_updated = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("last_updated"))?;
                Ok(FileCluster {
                    id,
                    name,
                    files,
                    centroid,
                    relationships,
                    cluster_type,
                    created_at,
                    last_updated,
                })
            }
            fn visit_bool(self, _v: bool) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i8(self, _v: i8) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i16(self, _v: i16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i32(self, _v: i32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i64(self, _v: i64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u8(self, v: u8) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u16(self, _v: u16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u32(self, _v: u32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u64(self, _v: u64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f32(self, _v: f32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f64(self, _v: f64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_str(self, _v: &str) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_bytes(self, _v: &[u8]) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_none(self) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, Self::Error>
            where
                D: crate::custom_serde::Deserializer<'de>,
            {
                unreachable!()
            }
            fn visit_newtype_struct<T>(self, _t: &T) -> Result<Self::Value, Self::Error>
            where
                T: ?Sized,
            {
                unreachable!()
            }
            fn visit_enum<A>(self, _data: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::EnumAccess<'de>,
            {
                unreachable!()
            }
            fn visit_map<A>(self, _map: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::MapAccess<'de>,
            {
                unreachable!()
            }
        }

        deserializer.deserialize_seq(VisitorImpl)
    }
}

impl crate::custom_serde::Serialize for ClusterType {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let discriminant = match self {
            ClusterType::Project => 0u8,
            ClusterType::Temporal => 1u8,
            ClusterType::Content => 2u8,
            ClusterType::Usage => 3u8,
            ClusterType::Custom => 4u8,
        };
        serializer.serialize_u8(discriminant)
    }
}

impl<'de> crate::custom_serde::Deserialize<'de> for ClusterType {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct VisitorImpl;

        impl<'de> crate::custom_serde::Visitor<'de> for VisitorImpl {
            type Value = ClusterType;
            type Error = crate::custom_serde::Error;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("ClusterType discriminant")
            }
            fn visit_u8(self, v: u8) -> Result<Self::Value, Self::Error> {
                match v {
                    0 => Ok(ClusterType::Project),
                    1 => Ok(ClusterType::Temporal),
                    2 => Ok(ClusterType::Content),
                    3 => Ok(ClusterType::Usage),
                    4 => Ok(ClusterType::Custom),
                    _ => Err(Self::Error::custom("invalid discriminant")),
                }
            }
            fn visit_u32(self, value: u32) -> Result<Self::Value, Self::Error> {
                match value {
                    0 => Ok(ClusterType::Project),
                    1 => Ok(ClusterType::Temporal),
                    2 => Ok(ClusterType::Content),
                    3 => Ok(ClusterType::Usage),
                    4 => Ok(ClusterType::Custom),
                    _ => Err(Self::Error::custom("invalid discriminant")),
                }
            }
            fn visit_none(self) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_some<D>(self, _deserializer: D) -> Result<Self::Value, Self::Error>
            where
                D: crate::custom_serde::Deserializer<'de>,
            {
                unreachable!()
            }
            fn visit_newtype_struct<T>(self, _t: &T) -> Result<Self::Value, Self::Error>
            where
                T: ?Sized,
            {
                unreachable!()
            }
            fn visit_seq<A>(self, _seq: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::SeqAccess<'de>,
            {
                unreachable!()
            }
            fn visit_enum<A>(self, _data: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::EnumAccess<'de>,
            {
                unreachable!()
            }
            fn visit_bool(self, _v: bool) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i8(self, _v: i8) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i16(self, _v: i16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i32(self, _v: i32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_i64(self, _v: i64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u16(self, _v: u16) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_u64(self, _v: u64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f32(self, _v: f32) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_f64(self, _v: f64) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_str(self, _v: &str) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_bytes(self, _v: &[u8]) -> Result<Self::Value, Self::Error> {
                unreachable!()
            }
            fn visit_map<A>(self, _map: A) -> Result<Self::Value, Self::Error>
            where
                A: crate::custom_serde::MapAccess<'de>,
            {
                unreachable!()
            }
        }

        deserializer.deserialize_u8(VisitorImpl)
    }
}
