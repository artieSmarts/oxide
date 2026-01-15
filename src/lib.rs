// OXIDE Browser - Core Library
// Auto-generated module declarations

// Core modules - these must be declared first
#[macro_use]
pub mod custom_log;
pub mod ai_assistant;
pub mod big_int;
pub mod camera;
pub mod common_types;
pub mod crypto;
pub mod css_parser;
pub mod custom_aes_gcm;
pub mod custom_argon2;
pub mod custom_blake3;
pub mod custom_bytemuck;
pub mod custom_bytes;
pub mod custom_cpal;
pub mod custom_crossbeam;
pub mod custom_ecc;
pub mod custom_futures;
pub mod custom_getrandom;
pub mod custom_graphics;
pub mod custom_h3;
pub mod custom_hex;
pub mod custom_hmac;
pub mod custom_hpke;
pub mod custom_image;
pub mod custom_ndarray;
pub mod custom_num_cpus;
pub mod custom_num_integer;
pub mod custom_num_traits;
pub mod custom_openh264;
pub mod custom_quinn;
pub mod custom_quinn_proto;
pub mod custom_rand;
pub mod custom_rand_distr;
pub mod custom_rand_enhanced;
pub mod custom_rate_limiter;
pub mod custom_reqwest;
pub mod custom_ring;
pub mod custom_rustfft;
pub mod custom_rustls;
pub mod custom_secure_memory;
pub mod custom_serde;
pub mod custom_serde_json;
pub mod custom_sha2;
pub mod custom_sha3;
pub mod custom_tesseract;
pub mod custom_threshold_sharing;
pub mod custom_tokio;
pub mod custom_tract;
pub mod custom_url;
pub mod custom_uuid;
pub mod custom_video;
pub mod custom_video_player;
pub mod custom_wasm_runtime;
pub mod custom_webpki;
pub mod custom_whisper;
pub mod custom_wide;
pub mod decentralized_omni_modal;
pub mod distributed_consensus;
pub mod dom;
pub mod enhanced_ml;
pub mod error_handling;
pub mod error_unified;
pub mod event_loop;
pub mod facial_recognition;
pub mod graphics;
pub mod html_parser;
pub mod js_compiler;
pub mod js_engine;
pub mod js_parser;
pub mod js_runtime;
pub mod layout;
pub mod libc;
pub mod living_imagery;
pub mod math;
pub mod media;
pub mod missing_types;
pub mod ml;
pub mod ml_consolidated;
pub mod networking;
pub mod p2p_cloud;
pub mod privacy_enforcement;
pub mod privacy_enforcement_unified;
pub mod privacy_enhanced;
pub mod privacy_safe_import;
pub mod research_grade_data_structures;
pub mod sensors;
pub mod setup;
pub mod simd;
pub mod simd_mandatory;
pub mod social_engine;
pub mod storage;
pub mod sync_protocol;
pub mod system_resource_scoring;
pub mod threat_detection;
pub mod utils;
pub mod video_player;
pub mod vision;
pub mod web_engine;
pub mod zero_trust;

pub mod physics;

// Adaptation and AI modules
pub mod adaptation_engine;
pub mod adaptive_segment_placement_engine;
pub mod adaptive_storytelling;
pub mod advanced_ai_ml_framework;
pub mod advanced_ml_pipeline;
pub mod ai_assistant_integrated;
pub mod ai_ml;
pub mod ai_navigation_system;
pub mod ai_security;
pub mod ai_ui_bridge;
pub mod artie_avatar;
pub mod autonomous_optimization_engine;
pub mod autonomous_ui_optimizer;
pub mod autonomy_engine;
pub mod autonomy_engine_enhanced;

// Additional modules
pub mod adaptive_video;
pub mod adaptive_video_processing;
pub mod async_gats;
pub mod data_import_engine;
pub mod data_pattern_analysis;
pub mod distributed_storage;
pub mod emotion_aware_ai;
pub mod first_time_setup;
pub mod gui_integration;
pub mod gui_launcher;
pub mod gui_window;
pub mod import_integration;
pub mod intelligent_connections;
pub mod intelligent_segment_distribution;
pub mod interaction_analyzer;
pub mod monitoring;
pub mod navigation_assistant;
pub mod nlp_engine;
pub mod omni_modal_inference;
pub mod omni_modal_inference_optimized;
pub mod p2p_cloud_system;
pub mod regex;
pub mod rendering;
pub mod safety_boundaries;
pub mod sandbox;
pub mod secure_compute_sharing;
pub mod security;
pub mod security_integration_enhanced;
pub mod security_monitoring;
pub mod task_orchestrator;
pub mod trust_circles;
pub mod ui_framework;
pub mod unified;
pub mod universal_model_concept_id_gen;
pub mod universal_model_concept_template;
pub mod universal_model_evolution;
pub mod user_feedback;
pub mod user_profile_store;
pub mod web_content_integration;

// Advanced AI modules
pub mod fact_checking;
pub mod input_validation_framework;
pub mod modeling_studio;

// Re-export common types
pub use custom_serde_json::json;
pub use custom_tokio::Runtime;
pub use custom_tokio::select;
pub use custom_tokio::spawn;
pub use custom_tokio::sync::{Mutex, RwLock};

// Environmental
pub mod ecological_ecosystem_advocacy;
pub mod environmental_impact_layer;

// Utilities
pub mod custom_base64;
pub mod custom_dashmap;
pub mod custom_fontdue;
pub mod custom_html_parser;
pub mod custom_libloading;
pub mod custom_libvpx;
pub mod custom_lru;
pub mod custom_once_cell;
pub mod custom_reqwest_compression;
pub mod custom_reqwest_config;
pub mod custom_reqwest_core;
pub mod custom_reqwest_huffman;
pub mod custom_reqwest_network;
pub mod custom_reqwest_pool;
pub mod custom_reqwest_security;
pub mod custom_reqwest_streaming;
pub mod custom_typed_arena;
pub mod safe_cast;
pub mod urlencoding;

// Memory systems
pub mod memory_system;
#[cfg(test)]
pub mod memory_system_compilation_test;
#[cfg(test)]
pub mod memory_system_test;

// Behavior and context
pub mod behavior_analyzer;
pub mod biometric_security_system;
pub mod browser_detection;
pub mod connection_discovery;
pub mod connection_integration;
pub mod content_clustering;
pub mod context_memory;
pub mod conversational_ai;
pub mod conversational_demo;
pub mod conversational_navigation;

// Comprehensive security
#[cfg(test)]
pub mod comprehensive_security_tests;
#[cfg(test)]
pub mod connection_engine_tests;
#[cfg(test)]
pub mod conversational_ai_tests;
#[cfg(test)]
pub mod critical_security_tests;
#[cfg(test)]
pub mod crypto_validation_test;
#[cfg(test)]
pub mod crypto_validation_test_standalone;
#[cfg(test)]
pub mod gui_tests;
#[cfg(test)]
pub mod import_tests;
#[cfg(test)]
pub mod integration_test_suite;
#[cfg(test)]
pub mod security_integration_tests;
#[cfg(test)]
pub mod setup_integration_test;
#[cfg(test)]
pub mod test_crypto;
#[cfg(test)]
pub mod test_framework_compat;
