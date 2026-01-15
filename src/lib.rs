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
pub mod custom_video;
pub mod custom_video_player;
pub mod custom_wasm_runtime;
pub mod custom_webpki;
pub mod custom_whisper;
pub mod custom_wide;
pub mod decentralized_omni_modal;
pub mod distributed_consensus;
pub mod dom;
pub mod emotion_aware_ai;
pub mod enhanced_ml;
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
pub mod math;
pub mod media;
pub mod missing_types;
pub mod ml;
pub mod ml_consolidated;
pub mod networking;
pub mod physics;
pub mod pose_estimation;
pub mod regex;
pub mod rendering;
pub mod security;
pub mod security_automation;
pub mod security_integration_enhanced;
pub mod security_integration_standalone;
pub mod security_monitoring;
pub mod security_traits;
pub mod setup;
pub mod simd;
pub mod simd_mandatory;
pub mod storage;
pub mod threat_detection;
pub mod ui;
pub mod ui_framework;
pub mod unified;
pub mod universal_model_concept_id_gen;
pub mod universal_model_concept_template;
pub mod universal_model_evolution;
pub mod universal_model_sciences_knowledge_graph;
pub mod universal_model_triangle_example;
pub mod utils;
pub mod video_player;
pub mod vision;
pub mod web_content_integration;
pub mod zero_trust;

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
pub mod ai_security;
pub mod ai_ui_bridge;
pub mod artie_avatar;
pub mod autonomous_optimization_engine;
pub mod autonomous_ui_optimizer;
pub mod autonomy_engine;
pub mod autonomy_engine_enhanced;

// Behavior and context
pub mod behavior_analyzer;
pub mod biometric_security_system;
pub mod browser_detection;
pub mod connection_discovery;
pub mod content_clustering;
pub mod context_memory;
pub mod conversational_ai;
pub mod conversational_demo;
pub mod conversational_navigation;

// Data and computation
pub mod allocator;
pub mod audio;
pub mod big_int_simd;
pub mod cache;
pub mod climate_change_system;
pub mod compression;
pub mod constraint_solver;
pub mod data_import_engine;
pub mod data_pattern_analysis;
pub mod desktop_capture;
pub mod distributed_storage;

// ML and inference
pub mod advanced_zkp;
pub mod ai_ml;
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
pub mod p2p_cloud;
pub mod p2p_cloud_system;

// Privacy
pub mod privacy_enforcement;
pub mod privacy_enforcement_unified;
pub mod privacy_enhanced;
pub mod privacy_safe_import;

// Sensors
pub mod sensor_fusion;
pub mod sensors;

// Social and interaction
pub mod interaction_analyzer;
pub mod safety_boundaries;
pub mod social_engine;
pub mod task_orchestrator;
pub mod trust_circles;

// User feedback and profiles
pub mod user_feedback;
pub mod user_profile_store;

// Monitoring and metrics
pub mod monitoring;

// System resources
pub mod research_grade_data_structures;
pub mod system_resource_scoring;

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
pub mod custom_log;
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
pub mod memory_system_compilation_test;
pub mod memory_system_test;

// Comprehensive security
pub mod comprehensive_security_tests;
pub mod connection_engine_tests;
pub mod conversational_ai_tests;
pub mod critical_security_tests;
pub mod crypto_validation_test;
pub mod crypto_validation_test_standalone;
pub mod gui_tests;
pub mod import_tests;
pub mod integration_test_suite;
pub mod security_integration_tests;
pub mod setup_integration_test;
pub mod test_crypto;
pub mod test_framework_compat;
