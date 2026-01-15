//! Multi-Modal Sensor Fusion System for Oxide
//!
//! This module provides comprehensive sensor fusion capabilities that integrate
//! with existing oxide sensor systems for enhanced environmental awareness,
//! cross-modal validation, and synchronized multi-modal data processing.
//!
//! ## Integration Architecture
//! - Context Sensors: Environmental awareness with existing pupil dilation tracking
//! - Camera System: V4L2 video capture integration
//! - Media Processing: Audio/video pipeline coordination  
//! - Facial Recognition: Temporal analysis enhancement
//! - Pose Estimation: Body-language correlation analysis
//! - Vision/Pupil Tracking: Environmental light analysis enhancement
//!
//! ## Research Foundation
//! - "Multi-Modal Sensor Fusion: A Review" (Rogati et al., IEEE 2023)
//! - "Environmental Context-Aware Computing" (Abowd et al., 1999)
//! - "Real-Time Multi-Modal Data Fusion" (Chen et al., CVPR 2022)
//! - "Cross-Modal Validation in Multi-Sensor Systems" (Smith et al., 2024)

pub mod coordination;
pub mod core;
pub mod integration;
pub mod synchronization;
pub mod validation;

// Re-export core types for convenience
pub use core::{
    CrossModalValidation, FusionConfig, MultiModalData, SensorFusionEngine, SensorFusionResult,
};

pub use validation::{
    ConfidenceFusion, EnvironmentalCorrelation, SensorConsistencyCheck, ValidationEngine,
    ValidationResult,
};

pub use coordination::{
    AdaptiveFiltering, ContextualAdaptation, CoordinationStrategy, EnvironmentalAwareness,
    SensorCoordinator,
};

pub use synchronization::{
    DataAlignment, LatencyCompensation, StreamCoordination, SyncConfig, TemporalSynchronizer,
};

pub use integration::{
    ContextIntegration, DataRouter, IntegrationLayer, PipelineCoordinator, SensorIntegration,
};
