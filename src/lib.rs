// OXIDE Browser - Core Library
// Auto-generated module declarations

// Core modules - these must be declared first
pub mod ai_assistant;
pub mod big_int;
pub mod camera;
pub mod common_types;
pub mod crypto;
pub mod css_parser;
pub mod custom_aes_gcm;
pub mod custom_getrandom;
pub mod custom_graphics;
pub mod custom_hmac;
pub mod custom_image;
pub mod custom_ndarray;
pub mod custom_num_traits;
pub mod custom_rand;
pub mod custom_rand_enhanced;
pub mod custom_ring;
pub mod custom_secure_memory;
pub mod custom_serde;
pub mod custom_serde_json;
pub mod custom_sha2;
pub mod custom_tokio;
pub mod custom_threshold_sharing;
pub mod decentralized_omni_modal;
pub mod distributed_consensus;
pub mod dom;
pub mod emotion_aware_ai;
pub mod enhanced_ml;
pub mod event_loop;
pub mod graphics;
pub mod html_parser;
pub mod js_engine;
pub mod js_runtime;
pub mod layout;
pub mod libc;
pub mod missing_types;
pub mod media;
pub mod ml;
pub mod ml_consolidated;
pub mod math;
pub mod networking;
pub mod rendering;
pub mod security;
pub mod security_traits;
pub mod setup;
pub mod storage;
pub mod tls;
pub mod tls_cert;
pub mod tls_core;
pub mod tls_crypto;
pub mod tls_revocation;
pub mod ui;
pub mod ui_framework;
pub mod unified;
pub mod universal_model_sciences_knowledge_graph;
pub mod utils;
pub mod vision;

// Re-export tokio types
pub use custom_tokio::Runtime;
pub use custom_tokio::spawn;
pub use custom_tokio::sync::RwLock;
pub use custom_tokio::task::spawn as task_spawn;
pub use custom_tokio::{
    Mutex, Receiver, Sender, UnboundedReceiver, UnboundedSender, channel, unbounded_channel,
};

// Adaptation and AI modules
pub mod adaptation_engine;
pub mod adaptive_segment_placement_engine;
pub mod adaptive_storytelling;
pub mod adaptive_video;
pub mod adaptive_video_processing;
pub mod advanced_ai_ml_framework;
pub mod advanced_ml_pipeline;
pub mod ai_assistant_integrated;
pub mod ai_navigation_system;
pub mod ai_ui_bridge;
pub mod autonomous_optimization_engine;
pub mod autonomous_ui_optimizer;
pub mod autonomy_engine;
pub mod autonomy_engine_enhanced;

// Behavior and context
pub mod behavior_analyzer;
pub mod browser_detection;
pub mod connection_discovery;
pub mod content_clustering;
pub mod context_memory;
pub mod conversational_ai;
pub mod conversational_navigation;

// Data and computation
pub mod allocator;
pub mod audio;
pub mod big_int_simd;
pub mod biometric_security_system;
pub mod climate_change_system;
pub mod compression;
pub mod constraint_solver;

// ML and inference
pub mod advanced_zkp;
pub mod artie_avatar;
pub mod async_gats;

// Error handling
pub mod error_handling;
pub mod error_unified;
pub mod extensions;

// Fact checking
pub mod fact_checking;

// First time setup
pub mod first_time_setup;

// GUI modules
pub mod gui_integration;
pub mod gui_launcher;
pub mod gui_window;

// Intelligent connections
pub mod intelligent_connections;
pub mod intelligent_segment_distribution;

// Living imagery
pub mod living_imagery;
pub mod memory_management;

// Navigation
pub mod navigation_assistant;
pub mod nlp_engine;

// Omni-modal
pub mod omni_modal_inference;
pub mod omni_modal_inference_optimized;

// P2P and distributed
pub mod distributed_storage;
pub mod p2p_cloud;
pub mod p2p_cloud_system;

// Privacy
pub mod privacy_enhanced;

// Security
pub mod security_automation;
pub mod security_monitoring;
pub mod threat_detection;
pub mod zero_trust;

// AI Security
pub mod ai_security;

// Memory systems

// Privacy
pub mod privacy_enforcement;
pub mod privacy_enforcement_unified;
pub mod privacy_safe_import;

// Social
pub mod social_engine;
pub mod sync_protocol;

// System
pub mod system_resource_scoring;
pub mod task_orchestrator;

// User
pub mod user_feedback;
pub mod user_profile_store;

// Web content
pub mod web_content_integration;
pub mod web_engine;

// Video
pub mod custom_video;
pub mod custom_video_player;
pub mod video_player;

// Other
pub mod cache;
pub mod code_mapping;
pub mod compliance_incident;
pub mod connection_integration;
pub mod const_generics;
pub mod custom_aes;
pub mod custom_argon2;
pub mod custom_async_trait;
pub mod custom_base64;
pub mod custom_blake3;
pub mod custom_bytemuck;
pub mod custom_bytes;
pub mod custom_cpal;
pub mod custom_crossbeam;
pub mod custom_dashmap;
pub mod custom_ecc;
pub mod custom_fontdue;
pub mod custom_futures;
pub mod custom_h3;
pub mod custom_hex;
pub mod custom_hpke;
pub mod custom_html_parser;
pub mod custom_js_engine;
pub mod custom_libloading;
pub mod custom_libvpx;
pub mod custom_log;
pub mod custom_lru;
pub mod custom_num_cpus;
pub mod custom_num_integer;
pub mod custom_once_cell;
pub mod custom_openh264;
pub mod custom_platform;
pub mod custom_quinn;
pub mod custom_quinn_proto;
pub mod custom_rand_distr;
pub mod custom_rate_limiter;
pub mod custom_rayon;
pub mod custom_reqwest;
pub mod custom_reqwest_compression;
pub mod custom_reqwest_config;
pub mod custom_reqwest_core;

// Networking
pub mod custom_reqwest_network;
pub mod custom_reqwest_pool;
pub mod custom_reqwest_security;
pub mod custom_reqwest_streaming;
pub mod custom_url;
pub mod urlencoding;

// Pattern matching
pub mod data_import_engine;
pub mod data_pattern_analysis;
pub mod pattern_matcher;

// Regex
pub mod regex;

// Research grade
pub mod research_grade_data_structures;

// Safe casting
pub mod safe_cast;
pub mod safety_boundaries;

// SIMD
pub mod simd;
pub mod simd_mandatory;

// WebAssembly
pub mod custom_wasm_runtime;

// Missing modules - auto-added
pub mod chromium_database_research_parser;
pub mod conversational_demo;
pub mod custom_reqwest_huffman;
pub mod custom_reqwest_integration_test;
pub mod custom_reqwest_ml;
pub mod custom_rustfft;
pub mod custom_serde_json_backup;
pub mod custom_serde_json_value;
pub mod custom_sha3;
pub mod custom_typed_arena;
pub mod custom_webpki;
pub mod custom_zstd;
pub mod desktop_capture;
pub mod ecological_ecosystem_advocacy;
pub mod ecosystem_state_change_detector;
pub mod encrypted_pipeline;
pub mod environmental_dna_system;
pub mod environmental_impact_layer;
pub mod error_optimization;
pub mod facial_recognition;
pub mod features;
pub mod firefox_places_research_parser;
pub mod he;
pub mod homepage;
pub mod image_processing;
pub mod import_integration;
pub mod input_validation_framework;
pub mod integration_demo;
pub mod interaction_analyzer;
pub mod js_compiler;
pub mod js_parser;
pub mod memory_system_compilation_test;
pub mod micro_environmental_awareness;
pub mod modern_async_runtime;
pub mod modern_error_handling;
pub mod modern_module_organization;
pub mod monitoring;
pub mod mpc;
pub mod native_gui;
pub mod native_macOS_browser;
pub mod omni_modal_performance_benchmark;
pub mod pattern_analysis;
pub mod personalization_wizard;
pub mod pixel_accumulator;
pub mod pose_estimation;
pub mod privacy_enforcement_2025;
pub mod quic;
pub mod resource_adaptation_integration;
pub mod resource_sharing_optimizer;
pub mod ripple_effect;
pub mod runtime;
pub mod safari_plist_research_parser;
pub mod safe_constructors;
pub mod safe_wrappers;
pub mod safety_gate;
pub mod sandbox;
pub mod sdf_text;
pub mod secure_compute_sharing;
pub mod security_integration_enhanced;
pub mod security_integration_standalone;
pub mod singularity_effect;
pub mod singularity_transition;
pub mod soap_bubble_manager;
pub mod social_networking;
pub mod standalone_integration_demo;
pub mod telemetry;
pub mod test_security_validation;
pub mod test_security_validation1;
pub mod tests_privacy;
pub mod text_renderer;
pub mod timeout;
pub mod tls_rsa_helpers;
pub mod tls_security;
pub mod trust_circles;
pub mod unified_performance_integration;
pub mod universal_model_basic_rust_test;
pub mod universal_model_concept_id_gen;
pub mod universal_model_concept_template;
pub mod universal_model_evolution;
pub mod universal_model_minimal_debug;
pub mod universal_model_minimal_test;
pub mod universal_model_sciences_simple_test;
pub mod universal_model_triangle_example;
pub mod universal_model_validation_standalone;
pub mod urlencoding_test;
pub mod ux_validation_system;
pub mod variable_framerate;
pub mod video_integration;
pub mod video_player_tests;
pub mod visual_adaptation;
pub mod visual_pipeline;
pub mod web_engine_test;
pub mod zero_cost_abstractions;

// Wide characters
pub mod custom_wide;

// Sensors and context
pub mod sensors;

// OCR
#[cfg(feature = "custom_ocr")]
pub mod custom_tesseract;
#[cfg(feature = "custom_ocr")]
pub mod ocr;

// Speech
#[cfg(feature = "custom_speech")]
pub mod custom_whisper;
#[cfg(feature = "custom_speech")]
pub mod speech;

// ML features
#[cfg(feature = "custom_ml")]
pub mod custom_tract;
#[cfg(feature = "custom_ml")]
pub mod ml_consolidated;
#[cfg(feature = "custom_ml")]
pub mod modeling_studio;
#[cfg(feature = "custom_ml")]
pub mod rustfft;

// Storage features
#[cfg(feature = "custom_storage")]
pub mod custom_tokio;

// Comprehensive security
pub mod comprehensive_security_tests;
pub mod connection_engine_tests;
pub mod conversational_ai_tests;
pub mod critical_security_tests;
pub mod crypto_validation_test;
pub mod crypto_validation_test_standalone;
pub mod custom_rustls;
pub mod gui_tests;
pub mod import_tests;
pub mod integration_test_suite;
pub mod memory_system_test;
pub mod security_integration_tests;
pub mod setup_integration_test;
pub mod test_crypto;
pub mod test_framework_compat;
