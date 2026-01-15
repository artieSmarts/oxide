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

pub mod core;
pub mod validation;
pub mod coordination;
pub mod synchronization;
pub mod integration;

// Re-export core types for convenience
pub use core::{
    SensorFusionEngine, MultiModalData, FusionConfig, 
    SensorFusionResult, CrossModalValidation
};

pub use validation::{
    ValidationEngine, ValidationResult, SensorConsistencyCheck,
    EnvironmentalCorrelation, ConfidenceFusion
};

pub use coordination::{
    SensorCoordinator, CoordinationStrategy, EnvironmentalAwareness,
    ContextualAdaptation, AdaptiveFiltering
};

pub use synchronization::{
    TemporalSynchronizer, SyncConfig, DataAlignment, 
    LatencyCompensation, StreamCoordination
};

pub use integration::{
    IntegrationLayer, SensorIntegration, ContextIntegration,
    DataRouter, PipelineCoordinator
};