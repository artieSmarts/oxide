

pub mod networking;
pub mod rendering;
pub mod js_engine;
pub mod js_runtime;
pub mod ui;
pub mod ai_assistant;
pub mod security;
pub mod pattern_matcher;
pub mod extensions;
pub mod html_parser;
pub mod css_parser;
pub mod layout;
pub mod dom;
pub mod storage;
pub mod event_loop;
pub mod camera;
pub mod media;
pub mod ml;
#[cfg(feature = "custom_ocr")]
pub mod ocr;
#[cfg(feature = "custom_speech")]
pub mod speech;
#[cfg(feature = "custom_ui")]
pub mod ui_framework;
pub mod tls;