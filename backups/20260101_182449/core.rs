//! # Core Sensor Data Types
//!
//! Core data structures and types used across all sensor modules

use crate::custom_serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Core context data structure with comprehensive sensor integration
#[derive(Debug, Clone)]
pub struct ContextData {
    pub timestamp: u64,
    pub location: Option<Location>,
    pub time_of_day: f64,   // 0-24 hours as fraction
    pub day_of_week: u8,    // 0-6
    pub ambient_light: f64, // 0-1 (normalized)
    pub noise_level: f64,   // 0-1 (normalized)
    pub user_activity: UserActivity,
    pub device_state: DeviceState,
    pub environmental_factors: HashMap<String, f64>,
    pub user_attention: Option<AttentionMetrics>,
    pub non_verbal_reactions: Option<NonVerbalReactions>,
    pub physiological_responses: Option<PhysiologicalResponses>,
    pub keystroke_data: Vec<KeystrokeData>, // Individual keystroke events
    pub metadata: HashMap<String, String>,
}

impl Serialize for ContextData {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(14))?;
        seq.serialize_element(&self.timestamp)?;
        seq.serialize_element(&self.location)?;
        seq.serialize_element(&self.time_of_day)?;
        seq.serialize_element(&self.day_of_week)?;
        seq.serialize_element(&self.ambient_light)?;
        seq.serialize_element(&self.noise_level)?;
        seq.serialize_element(&self.user_activity)?;
        seq.serialize_element(&self.device_state)?;
        seq.serialize_element(&self.environmental_factors)?;
        seq.serialize_element(&self.user_attention)?;
        seq.serialize_element(&self.non_verbal_reactions)?;
        seq.serialize_element(&self.physiological_responses)?;
        seq.serialize_element(&self.keystroke_data)?;
        seq.serialize_element(&self.metadata)?;
        seq.end()
    }
}

impl<'de> Deserialize<'de> for ContextData {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Visitor;

        impl<'de> crate::custom_serde::Visitor<'de> for Visitor {
            type Value = ContextData;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("ContextData sequence")
            }

            fn visit_seq<A>(self, mut seq: A) -> std::result::Result<Self::Value, A::Error>
            where
                A: crate::custom_serde::SeqAccess<'de>,
            {
                let timestamp = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("timestamp"))?;
                let location = seq
                    .next_element()?;
                let time_of_day = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("time_of_day"))?;
                let day_of_week = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("day_of_week"))?;
                let ambient_light = seq
                    .next_element()?;
                let noise_level = seq
                    .next_element()?;
                let user_activity = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("user_activity"))?;
                let device_state = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("device_state"))?;
                let environmental_factors = seq.next_element()?.ok_or_else(|| {
                    crate::custom_serde::Error::missing_field("environmental_factors")
                })?;
                let user_attention = seq
                    .next_element()?;
                let non_verbal_reactions = seq.next_element()?.ok_or_else(|| {
                    crate::custom_serde::Error::missing_field("non_verbal_reactions")
                })?;
                let physiological_responses = seq.next_element()?.ok_or_else(|| {
                    crate::custom_serde::Error::missing_field("physiological_responses")
                })?;
                let metadata = seq.next_element()?.ok_or_else(|| {
                    crate::custom_serde::Error::missing_field("metadata")
                })?;

                Ok(ContextData {
                    timestamp,
                    location,
                    time_of_day,
                    day_of_week,
                    ambient_light,
                    noise_level,
                    user_activity,
                    device_state,
                    environmental_factors,
                    user_attention,
                    non_verbal_reactions,
                    physiological_responses,
                    keystroke_data: seq.next_element()?.unwrap_or_default(),
                    metadata,
                })
            }
        }

        deserializer.deserialize_seq(Visitor)
    }
}

impl Default for ContextData {
    fn default() -> Self {
        ContextData {
            timestamp: 0,
            location: None,
            time_of_day: 12.0f64,
            day_of_week: 1,
            ambient_light: 0.5f64,
            noise_level: 0.2f64,
            user_activity: UserActivity {
                motion_level: 0.0f64,
                typing_speed: None,
                mouse_movement: None,
                attention_focus: None,
                activity_confidence: 0.0f64,
                behavioral_state: BehavioralState::Idle,
            },
            device_state: DeviceState {
                battery_level: None,
                network_type: "wifi".to_string(),
                screen_brightness: 0.8,
                volume_level: 0.5,
                orientation: DeviceOrientation::Portrait,
                thermal_state: ThermalState::Nominal,
                connection_quality: ConnectionQuality {
                    signal_strength: 1.0,
                    latency: None,
                    bandwidth: None,
                    stability_score: 1.0,
                },
            },
            environmental_factors: HashMap::new(),
            user_attention: None,
            non_verbal_reactions: None,
            physiological_responses: None,
            keystroke_data: Vec::new(),
            metadata: HashMap::new(),
        }
    }
}

/// Location context information with enhanced precision
#[derive(Debug, Clone, PartialEq)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
    pub accuracy: f64,
    pub context_type: LocationContext,
    pub velocity: Option<f64>, // m/s
    pub heading: Option<f64>,  // degrees
}

impl Serialize for Location {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(7))?;
        seq.serialize_element(&self.latitude)?;
        seq.serialize_element(&self.longitude)?;
        seq.serialize_element(&self.altitude)?;
        seq.serialize_element(&self.accuracy)?;
        seq.serialize_element(&self.context_type)?;
        seq.serialize_element(&self.velocity)?;
        seq.serialize_element(&self.heading)?;
        seq.end()
    }
}

impl<'de> Deserialize<'de> for Location {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Visitor;

        impl<'de> crate::custom_serde::Visitor<'de> for Visitor {
            type Value = Location;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("Location sequence")
            }

            fn visit_seq<A>(self, mut seq: A) -> std::result::Result<Self::Value, A::Error>
            where
                A: crate::custom_serde::SeqAccess<'de>,
            {
                let latitude = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("latitude"))?;
                let longitude = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("longitude"))?;
                let altitude = seq.next_element()?;
                let accuracy = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("accuracy"))?;
                let context_type = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("context_type"))?;
                let velocity = seq.next_element()?;
                let heading = seq.next_element()?;

                Ok(Location {
                    latitude,
                    longitude,
                    altitude,
                    accuracy,
                    context_type,
                    velocity,
                    heading,
                })
            }
        }

        deserializer.deserialize_seq(Visitor)
    }
}

/// Location context types with activity classification
#[derive(Debug, Clone, PartialEq)]
pub enum LocationContext {
    Stationary,
    Walking,
    Running,
    Driving,
    Cycling,
    PublicTransport,
    Flying,
    Public,  // Public spaces
    Private, // Home/office
    Home,    // Home location
    Unknown,
}

impl Serialize for LocationContext {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        match self {
            LocationContext::Stationary => serializer.serialize_str("Stationary"),
            LocationContext::Walking => serializer.serialize_str("Walking"),
            LocationContext::Running => serializer.serialize_str("Running"),
            LocationContext::Driving => serializer.serialize_str("Driving"),
            LocationContext::Cycling => serializer.serialize_str("Cycling"),
            LocationContext::PublicTransport => serializer.serialize_str("PublicTransport"),
            LocationContext::Flying => serializer.serialize_str("Flying"),
            LocationContext::Public => serializer.serialize_str("Public"),
            LocationContext::Private => serializer.serialize_str("Private"),
            LocationContext::Home => serializer.serialize_str("Home"),
            LocationContext::Unknown => serializer.serialize_str("Unknown"),
        }
    }
}

impl<'de> Deserialize<'de> for LocationContext {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Visitor;

        impl<'de> crate::custom_serde::Visitor<'de> for Visitor {
            type Value = LocationContext;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Formatter {
                formatter.write_str("LocationContext string")
            }

            fn visit_str<E: crate::custom_serde::Error>(self, value: &str) -> Result<Self::Value, E> {
                match value {
                    "Stationary" => Ok(LocationContext::Stationary),
                    "Walking" => Ok(LocationContext::Walking),
                    "Running" => Ok(LocationContext::Running),
                    "Driving" => Ok(LocationContext::Driving),
                    "Cycling" => Ok(LocationContext::Cycling),
                    "PublicTransport" => Ok(LocationContext::PublicTransport),
                    "Flying" => Ok(LocationContext::Flying),
                    "Public" => Ok(LocationContext::Public),
                    "Private" => Ok(LocationContext::Private),
                    "Home" => Ok(LocationContext::Home),
                    "Unknown" => Ok(LocationContext::Unknown),
                    _ => Err(crate::custom_serde::Error::invalid_value(
                        value,
                        "unresolved",
                    )),
                }
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// User activity metrics with enhanced behavioral tracking
#[derive(Debug, Clone, PartialEq)]
pub struct UserActivity {
    pub motion_level: f64, // 0-3 scale (0=stationary, 3=high activity)
    pub typing_speed: Option<f32>,
    pub mouse_movement: Option<f32>,
    pub attention_focus: Option<f32>,
    pub activity_confidence: f64, // 0-1 confidence in activity detection
    pub behavioral_state: BehavioralState,
}

impl Serialize for UserActivity {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(6))?;
        seq.serialize_element(&self.motion_level)?;
        seq.serialize_element(&self.typing_speed)?;
        seq.serialize_element(&self.mouse_movement)?;
        seq.serialize_element(&self.attention_focus)?;
        seq.serialize_element(&self.activity_confidence)?;
        seq.serialize_element(&self.behavioral_state)?;
        seq.end()
    }
}

impl<'de> Deserialize<'de> for UserActivity {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Visitor;

        impl<'de> crate::custom_serde::Visitor<'de> for Visitor {
            type Value = UserActivity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("UserActivity sequence")
            }

            fn visit_seq<A>(self, mut seq: A) -> std::result::Result<Self::Value, A::Error>
            where
                A: crate::custom_serde::SeqAccess<'de>,
            {
                let motion_level = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("motion_level"))?;
                let typing_speed = seq.next_element()?;
                let mouse_movement = seq.next_element()?;
                let attention_focus = seq.next_element()?;
                let activity_confidence = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("activity_confidence"))?;
                let behavioral_state = seq
                    .next_element()?
                    .ok_or_else(|| crate::custom_serde::Error::missing_field("behavioral_state"))?;

                Ok(UserActivity {
                    motion_level,
                    typing_speed,
                    mouse_movement,
                    attention_focus,
                    activity_confidence,
                    behavioral_state,
                })
            }
        }

        deserializer.deserialize_seq(Visitor)
    }
}

/// Behavioral states for activity classification
#[derive(Debug, Clone, PartialEq)]
pub enum BehavioralState {
    Active,
    Idle,
    Focused,
    Distracted,
    Engaged,
    Disengaged,
}

impl Serialize for BehavioralState {
    fn serialize<S: crate::custom_serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        match self {
            BehavioralState::Active => serializer.serialize_str("Active"),
            BehavioralState::Idle => serializer.serialize_str("Idle"),
            BehavioralState::Focused => serializer.serialize_str("Focused"),
            BehavioralState::Distracted => serializer.serialize_str("Distracted"),
            BehavioralState::Engaged => serializer.serialize_str("Engaged"),
            BehavioralState::Disengaged => serializer.serialize_str("Disengaged"),
        }
    }
}

impl<'de> Deserialize<'de> for BehavioralState {
    fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Visitor;

        impl<'de> crate::custom_serde::Visitor<'de> for Visitor {
            type Value = BehavioralState;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("BehavioralState string")
            }

            fn visit_str<E: crate::custom_serde::Error>(self, value: &str) -> Result<Self::Value, E> {
                match value {
                    "Active" => Ok(BehavioralState::Active),
                    "Idle" => Ok(BehavioralState::Idle),
                    "Focused" => Ok(BehavioralState::Focused),
                    "Distracted" => Ok(BehavioralState::Distracted),
                    "Engaged" => Ok(BehavioralState::Engaged),
                    "Disengaged" => Ok(BehavioralState::Disengaged),
                    _ => Err(crate::custom_serde::Error::invalid_value(
                        value,
                        "unresolved",
                    )),
                }
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// Device state information with sensor integration
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceState {
    pub battery_level: Option<f32>,
    pub network_type: String,
    pub screen_brightness: f32,
    pub volume_level: f32,
    pub orientation: DeviceOrientation,
    pub thermal_state: ThermalState,
    pub connection_quality: ConnectionQuality,
}

/// Device orientation with enhanced tracking
#[derive(Debug, Clone, PartialEq)]
pub enum DeviceOrientation {
    Portrait,
    PortraitUpsideDown,
    LandscapeLeft,
    LandscapeRight,
    FaceUp,
    FaceDown,
}

/// Thermal state for device performance optimization
#[derive(Debug, Clone, PartialEq)]
pub enum ThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
}

/// Connection quality metrics
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionQuality {
    pub signal_strength: f64,   // 0-1 scale
    pub latency: Option<u64>,   // milliseconds
    pub bandwidth: Option<f64>, // Mbps
    pub stability_score: f64,   // 0-1 scale
}

/// Attention metrics with cognitive load assessment
#[derive(Debug, Clone, PartialEq)]
pub struct AttentionMetrics {
    pub gaze_direction: Option<GazeDirection>, // Optional gaze tracking data
    pub focus_level: f64,                      // 0-1 scale
    pub distraction_level: f64,                // 0-1 scale
    pub engagement_score: f64,                 // 0-1 scale
    pub reaction_time: Option<u64>,            // milliseconds
    pub cognitive_load: f64,                   // 0-1 scale (1 = high cognitive load)
    pub mental_state: MentalState,
}

/// Mental state classification
#[derive(Debug, Clone, PartialEq)]
pub enum MentalState {
    Alert,
    Focused,
    Drowsy,
    Stressed,
    Relaxed,
    Confused,
}

/// Keystroke data for keyboard pattern analysis
#[derive(Debug, Clone, PartialEq)]
pub struct KeystrokeData {
    pub key: char,
    pub timestamp: u64,
    pub duration: Option<u64>, // Key press duration in milliseconds
    pub is_modifier: bool,
    pub key_code: Option<u32>,
}

/// Non-verbal reactions detected from user behavior with multi-modal tracking
#[derive(Debug, Clone, PartialEq)]
pub struct NonVerbalReactions {
    pub facial_expressions: Vec<FacialExpressionMetrics>,
    pub body_language: Vec<BodyLanguageMetrics>,
    pub behavioral_indicators: Vec<BehavioralIndicators>,
    pub physiological_responses: Vec<PhysiologicalResponses>,
    pub eye_tracking: Vec<EyeTrackingMetrics>,
    pub timestamp: u64,
    pub confidence_score: f64,
    pub reaction_clusters: Vec<ReactionCluster>,
}

/// Physiological responses from biometric sensors
#[derive(Debug, Clone, PartialEq)]
pub struct PhysiologicalResponses {
    pub heart_rate: Option<f64>,             // BPM
    pub heart_rate_variability: Option<f64>, // RMSSD
    pub skin_conductance: Option<f64>,       // Microsiemens
    pub skin_temperature: Option<f64>,       // Celsius
    pub respiratory_rate: Option<f64>,       // Breaths per minute
    pub stress_level: Option<f64>,           // 0-1 scale
    pub arousal_level: Option<f64>,          // 0-1 scale
    pub valence: Option<f64>,                // -1 to 1 scale (negative = unpleasant)
    pub timestamp: u64,
}

/// Types of facial expressions
#[derive(Debug, Clone, PartialEq)]
pub enum FacialExpressionType {
    Happy,
    Sad,
    Angry,
    Surprised,
    Disgusted,
    Fearful,
    Neutral,
    Confused,
    Interested,
    Bored,
    Excited,
    Frustrated,
}

/// 2D point for facial landmarks
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

/// Facial expression metrics using 2025 computer vision standards with const generics
#[derive(Debug, Clone, PartialEq)]
pub struct FacialExpressionMetrics<const N: usize = 68> {
    pub expression_type: FacialExpressionType,
    pub intensity: f64,          // 0-1 scale
    pub confidence: f64,         // 0-1 scale
    pub landmarks: [Point2D; N], // 68-point facial landmarks with const generics
    pub head_pose: Option<HeadPose>,
    pub eye_gaze: Option<GazeDirection>,
    pub micro_expressions: Vec<MicroExpression>,
    pub action_units: [f64; 27], // Facial Action Coding System units
    pub timestamp: u64,
}

/// Head pose estimation data
#[derive(Debug, Clone, PartialEq)]
pub struct HeadPose {
    pub pitch: f32, // Rotation around X-axis (degrees)
    pub yaw: f32,   // Rotation around Y-axis (degrees)
    pub roll: f32,  // Rotation around Z-axis (degrees)
    pub confidence: f32,
}

/// Gaze direction for eye tracking with enhanced precision
#[derive(Debug, Clone, PartialEq)]
pub struct GazeDirection {
    pub pitch: f32,                     // Up/down angle in radians
    pub yaw: f32,                       // Left/right angle in radians
    pub confidence: f32,                // 0-1 confidence score
    pub pupil_dilation: Option<f32>,    // Normalized pupil dilation
    pub blink_rate: Option<f32>,        // Blinks per minute
    pub fixation_duration: Option<f64>, // Duration of current fixation in ms
}

/// Micro-expression detection for subtle emotional indicators
#[derive(Debug, Clone, PartialEq)]
pub struct MicroExpression {
    pub action_unit: u8, // AU number (1-27)
    pub intensity: f64,  // 0-1 scale
    pub duration: u64,   // Duration in milliseconds
    pub onset_time: u64,
}

/// Body language metrics
#[derive(Debug, Clone, PartialEq)]
pub struct BodyLanguageMetrics {
    pub posture: PostureType,
    pub gesture_intensity: f64,          // 0-1 scale
    pub movement_velocity: f64,          // 0-1 scale
    pub proxemics_distance: Option<f64>, // Distance to screen/camera
    pub body_orientation: Option<BodyOrientation>,
    pub hand_gestures: Vec<HandGesture>,
    pub timestamp: u64,
}

/// Types of posture detected
#[derive(Debug, Clone, PartialEq)]
pub enum PostureType {
    Upright,
    LeaningForward,
    LeaningBack,
    Slouched,
    CrossedArms,
    Open,
    Closed,
    Relaxed,
    Tense,
}

/// Body orientation relative to screen/camera
#[derive(Debug, Clone, PartialEq)]
pub struct BodyOrientation {
    pub angle: f32,    // Degrees from center
    pub distance: f32, // Normalized distance
    pub facing_direction: FacingDirection,
}

/// Direction user is facing
#[derive(Debug, Clone, PartialEq)]
pub struct FacingDirection {
    pub azimuth: f32,    // Horizontal angle in degrees (0-360)
    pub elevation: f32,  // Vertical angle in degrees (-90 to 90)
    pub confidence: f32, // 0-1 confidence score
}

/// Hand gesture recognition
#[derive(Debug, Clone, PartialEq)]
pub struct HandGesture {
    pub gesture_type: GestureType,
    pub confidence: f64,
    pub hand_side: HandSide,
    pub position: (f32, f32), // Screen coordinates
    pub velocity: Option<(f32, f32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GestureType {
    Pointing,
    Waving,
    ThumbsUp,
    ThumbsDown,
    Fist,
    OpenHand,
    PeaceSign,
    OKSign,
    CoveringFace,
    TouchingChin,
    CrossedFingers,
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HandSide {
    Left,
    Right,
    Both,
}

/// Behavioral indicators from interaction patterns
#[derive(Debug, Clone, PartialEq)]
pub struct BehavioralIndicators {
    pub interaction_frequency: f64, // Interactions per minute
    pub response_time: f64,         // Average response time in ms
    pub typing_patterns: TypingPattern,
    pub mouse_behavior: MouseBehavior,
    pub scrolling_behavior: ScrollingPattern,
    pub attention_span: f64, // Estimated attention span in seconds
    pub engagement_level: EngagementLevel,
    pub timestamp: u64,
}

/// Typing pattern analysis
#[derive(Debug, Clone, PartialEq)]
pub struct TypingPattern {
    pub words_per_minute: f64,
    pub error_rate: f64,      // 0-1 scale
    pub pause_frequency: f64, // Pauses per minute
    pub typing_rhythm: TypingRhythm,
    pub backspace_usage: f64, // Backspaces per character
}

/// Typing rhythm patterns
#[derive(Debug, Clone, PartialEq)]
pub enum TypingRhythm {
    Steady,
    Erratic,
    Burst,
    Slow,
    Fast,
    Hesitant,
}

/// Mouse behavior analysis
#[derive(Debug, Clone, PartialEq)]
pub struct MouseBehavior {
    pub movement_smoothness: f64, // 0-1 scale (1 = very smooth)
    pub click_frequency: f64,     // Clicks per minute
    pub cursor_speed: f64,        // Average cursor speed
    pub hover_duration: f64,      // Average hover time in ms
    pub precision_score: f64,     // 0-1 scale (1 = very precise)
}

/// Scrolling behavior patterns
#[derive(Debug, Clone, PartialEq)]
pub struct ScrollingPattern {
    pub scroll_speed: f64,             // Lines per second
    pub scroll_direction_changes: f64, // Direction changes per minute
    pub scroll_pause_frequency: f64,   // Pauses per minute
    pub scroll_smoothness: f64,        // 0-1 scale (1 = very smooth)
    pub reading_pattern: ReadingPattern,
}

/// Reading pattern detection
#[derive(Debug, Clone, PartialEq)]
pub enum ReadingPattern {
    Skimming,
    DeepReading,
    Scanning,
    Searching,
    CasualBrowsing,
}

/// Engagement level assessment
#[derive(Debug, Clone, PartialEq)]
pub enum EngagementLevel {
    HighlyEngaged,
    ModeratelyEngaged,
    Disengaged,
    ActivelyDisengaged,
    Neutral,
}

/// Eye tracking data with 2025 computer vision standards
#[derive(Debug, Clone, PartialEq)]
pub struct EyeTrackingMetrics {
    pub gaze_direction: GazeDirection,
    pub eye_openness: (f32, f32), // (left, right) eye openness 0-1
    pub pupil_positions: Option<((f32, f32), (f32, f32))>, // ((left_x, left_y), (right_x, right_y))
    pub saccade_velocity: Option<f32>, // Eye movement velocity
    pub fixation_stability: f32,  // 0-1 stability score
    pub visual_attention_map: Vec<f32>, // Attention heatmap data
    pub timestamp: u64,
}

/// Reaction clustering for pattern analysis
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionCluster {
    pub cluster_id: u64,
    pub reaction_types: Vec<String>,
    pub intensity: f64,
    pub frequency: u32,
    pub temporal_pattern: TemporalPattern,
}

/// Sensor types for multi-modal processing
#[derive(Debug, Clone, PartialEq)]
pub enum SensorType {
    Facial,
    Body,
    Interaction,
    Physiological,
    Environmental,
}

/// Emotional states for physiological processing
#[derive(Debug, Clone, PartialEq)]
pub enum EmotionalState {
    Neutral,
    Happy,
    Sad,
    Angry,
    Surprised,
    Disgusted,
    Fearful,
    Excited,
    Stressed,
    Relaxed,
    Confused,
}

/// State types for physiological assessment
#[derive(Debug, Clone, PartialEq)]
pub enum StateType {
    Normal,
    Elevated,
    Stressed,
    Relaxed,
    Fatigued,
    Alert,
    Calm,
}

/// Performance metrics for sensor processing
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub processing_latency_ms: f32,
    pub accuracy_score: f32,
    pub throughput_fps: f32,
    pub memory_usage_mb: f32,
}

/// Learning opportunity types for AI systems
#[derive(Debug, Clone)]
pub enum LearningOpportunity {
    BehavioralPattern(String),
    EnvironmentalAdaptation(String),
    PerformanceOptimization(String),
    SecurityEnhancement(String),
    PrivacyImprovement(String),
    UserExperienceEnhancement(String),
}

/// Connection type for network status
#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionType {
    WiFi,
    Cellular,
    Ethernet,
    Bluetooth,
    None,
}

/// Context sensor manager
#[derive(Debug)]
pub struct ContextSensorManager {
    current_context: ContextData,
    context_history: Vec<ContextData>,
    max_history_size: usize,
    sensors_enabled: bool,
}

impl ContextSensorManager {
    pub unsafe fn new() -> Self {
        ContextSensorManager {
            current_context: ContextData::default(),
            context_history: Vec::new(),
            max_history_size: 1000,
            sensors_enabled: true,
        }
    }

    /// Get current context data
    pub unsafe fn get_current_context(&self) -> &ContextData {
        &self.current_context
    }

    /// Update context data
    pub unsafe fn update_context(&mut self, new_context: ContextData) {
        self.current_context = new_context.clone();
        self.context_history.push(new_context);

        if self.context_history.len() > self.max_history_size {
            self.context_history.remove(0);
        }
    }

    /// Get context history
    pub unsafe fn get_context_history(&self) -> &[ContextData] {
        &self.context_history
    }

    /// Enable/disable sensors
    pub unsafe fn set_sensors_enabled(&mut self, enabled: bool) {
        self.sensors_enabled = enabled;
    }

    /// Check if sensors are enabled
    pub unsafe fn sensors_enabled(&self) -> bool {
        self.sensors_enabled
    }
}

impl Default for ContextSensorManager {
    fn default() -> Self {
        unsafe { Self::new() }
    }
}

/// ContextSensors struct and methods implementation
#[derive(Debug)]
pub struct ContextSensors {
    pub manager: ContextSensorManager,
}

impl ContextSensors {
    pub fn new() -> Self {
        ContextSensors {
            manager: unsafe { ContextSensorManager::new() },
        }
    }

    pub fn get_current_context(&self) -> &ContextData {
        unsafe { self.manager.get_current_context() }
    }

    pub fn update_context(&mut self, new_context: ContextData) {
        unsafe {
            self.manager.update_context(new_context);
        }
    }

    pub fn get_context_history(&self) -> &[ContextData] {
        unsafe { self.manager.get_context_history() }
    }

    pub fn set_sensors_enabled(&mut self, enabled: bool) {
        unsafe {
            self.manager.set_sensors_enabled(enabled);
        }
    }
    
    pub fn sensors_enabled(&self) -> bool {
        unsafe { self.manager.sensors_enabled() }
    }
}

impl Default for ContextSensors {
    fn default() -> Self {
        Self::new()
    }
}