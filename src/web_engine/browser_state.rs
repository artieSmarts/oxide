//! Browser state management module
//! Contains all browser state structs, navigation, security, and AI context types

use crate::dom::Document;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::{Duration, SystemTime};

/// Complete browser state and configuration
#[derive(Debug, Clone)]
pub struct BrowserState {
    pub current_document: Option<Document>,
    pub current_url: Option<String>,
    pub navigation_history: VecDeque<NavigationEntry>,
    pub security_context: SecurityContext,
    pub performance_metrics: PerformanceMetrics,
    pub ai_context: AiContext,
    pub render_cache: RenderCache,
}

/// Navigation entry with metadata
#[derive(Debug, Clone)]
pub struct NavigationEntry {
    pub url: String,
    pub title: String,
    pub timestamp: SystemTime,
    pub security_level: SecurityLevel,
    pub load_time: Duration,
    pub document_hash: String,
}

/// Security context for browsing
#[derive(Debug, Clone)]
pub struct SecurityContext {
    pub secure_browsing: bool,
    pub certificate_validation: bool,
    pub content_filtering: bool,
    pub tracking_protection: bool,
    pub privacy_level: PrivacyLevel,
}

/// Privacy levels for browsing
#[derive(Debug, Clone, PartialEq)]
pub enum PrivacyLevel {
    Strict,
    Balanced,
    Permissive,
}

/// Security levels for content
#[derive(Debug, Clone, PartialEq)]
pub enum SecurityLevel {
    Trusted,
    Secure,
    Warning,
    Blocked,
}

/// Performance metrics for optimization
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub page_load_time: Option<Duration>,
    pub render_time: Option<Duration>,
    pub memory_usage: usize,
    pub dom_size: usize,
    pub resource_count: usize,
    pub cache_hit_rate: f64,
}

/// AI context for intelligent features
#[derive(Debug, Clone)]
pub struct AiContext {
    pub content_analysis: Option<ContentAnalysis>,
    pub user_preferences: UserPreferences,
    pub browsing_intelligence: BrowsingIntelligence,
    pub personalization_data: PersonalizationData,
}

/// Content analysis from AI processing
#[derive(Debug, Clone)]
pub struct ContentAnalysis {
    pub content_type: ContentType,
    pub sentiment: SentimentAnalysis,
    pub complexity_score: f64,
    pub accessibility_issues: Vec<AccessibilityIssue>,
    pub suggested_improvements: Vec<String>,
}

/// Content types for AI processing
#[derive(Debug, Clone, PartialEq)]
pub enum ContentType {
    Article,
    Documentation,
    News,
    Blog,
    Ecommerce,
    SocialMedia,
    Educational,
    Entertainment,
    Other,
}

/// Sentiment analysis results
#[derive(Debug, Clone)]
pub struct SentimentAnalysis {
    pub overall_sentiment: f64, // -1.0 to 1.0
    pub confidence: f64,
    pub emotional_markers: Vec<String>,
}

/// User browsing preferences
#[derive(Debug, Clone)]
pub struct UserPreferences {
    pub preferred_theme: Theme,
    pub font_size: FontSize,
    pub accessibility_mode: bool,
    pub privacy_settings: PrivacySettings,
    pub ai_assistance_level: AiAssistanceLevel,
}

/// UI theme preferences
#[derive(Debug, Clone, PartialEq)]
pub enum Theme {
    Light,
    Dark,
    Auto,
}

/// Font size preferences
#[derive(Debug, Clone, PartialEq)]
pub enum FontSize {
    Small,
    Medium,
    Large,
    ExtraLarge,
}

/// Privacy settings
#[derive(Debug, Clone)]
pub struct PrivacySettings {
    pub block_trackers: bool,
    pub block_ads: bool,
    pub secure_dns: bool,
    pub clear_history_on_exit: bool,
}

/// AI assistance levels
#[derive(Debug, Clone, PartialEq)]
pub enum AiAssistanceLevel {
    Off,
    Minimal,
    Balanced,
    Maximum,
}

/// Browsing intelligence features
#[derive(Debug, Clone)]
pub struct BrowsingIntelligence {
    pub content_prediction: Vec<ContentPrediction>,
    pub smart_suggestions: Vec<NavigationSuggestion>,
    pub adaptive_interface: AdaptiveInterface,
}

/// Content prediction
#[derive(Debug, Clone)]
pub struct ContentPrediction {
    pub predicted_content: String,
    pub confidence: f64,
    pub source_url: String,
}

/// Navigation suggestions
#[derive(Debug, Clone)]
pub struct NavigationSuggestion {
    pub suggestion_type: SuggestionType,
    pub target_url: String,
    pub reason: String,
    pub priority: f64,
}

/// Suggestion types
#[derive(Debug, Clone, PartialEq)]
pub enum SuggestionType {
    RelatedContent,
    NextStep,
    QuickAccess,
    SecurityCheck,
    Performance,
}

/// Adaptive interface configuration
#[derive(Debug, Clone)]
pub struct AdaptiveInterface {
    pub layout_adjustments: LayoutAdjustments,
    pub color_scheme: ColorScheme,
    pub interaction_hints: InteractionHints,
}

/// Layout adjustments based on AI
#[derive(Debug, Clone)]
pub struct LayoutAdjustments {
    pub optimize_spacing: bool,
    pub highlight_important: bool,
    pub collapse_irrelevant: bool,
}

/// Color scheme adaptation
#[derive(Debug, Clone)]
pub struct ColorScheme {
    pub base_colors: BaseColors,
    pub accent_colors: AccentColors,
    pub accessibility_colors: AccessibilityColors,
}

/// Base color scheme
#[derive(Debug, Clone)]
pub struct BaseColors {
    pub background: String,
    pub text: String,
    pub border: String,
}

/// Accent colors for highlights
#[derive(Debug, Clone)]
pub struct AccentColors {
    pub links: String,
    pub buttons: String,
    pub warnings: String,
}

/// Accessibility-focused colors
#[derive(Debug, Clone)]
pub struct AccessibilityColors {
    pub high_contrast: bool,
    pub color_blind_friendly: bool,
}

/// Interaction hints for users
#[derive(Debug, Clone)]
pub struct InteractionHints {
    pub show_keyboard_shortcuts: bool,
    pub suggest_time_savers: bool,
    pub highlight_accessibility: bool,
}

/// Personalization data
#[derive(Debug, Clone)]
pub struct PersonalizationData {
    pub browsing_patterns: BrowsingPatterns,
    pub content_preferences: ContentPreferences,
    pub performance_history: PerformanceHistory,
}

/// User browsing patterns
#[derive(Debug, Clone)]
pub struct BrowsingPatterns {
    pub time_spent_per_site: HashMap<String, Duration>,
    pub common_paths: Vec<NavigationPath>,
    pub peak_usage_hours: Vec<u8>,
}

/// Navigation path patterns
#[derive(Debug, Clone)]
pub struct NavigationPath {
    pub path: Vec<String>,
    pub frequency: usize,
    pub avg_time: Duration,
}

/// Content preferences
#[derive(Debug, Clone)]
pub struct ContentPreferences {
    pub preferred_topics: Vec<String>,
    pub avoided_content: Vec<String>,
    pub language_preference: String,
    pub content_complexity: f64,
}

/// Performance history
#[derive(Debug, Clone)]
pub struct PerformanceHistory {
    pub page_load_times: BTreeMap<String, Duration>,
    pub optimization_suggestions: Vec<PerformanceSuggestion>,
}

/// Performance optimization suggestions
#[derive(Debug, Clone)]
pub struct PerformanceSuggestion {
    pub suggestion_type: PerformanceSuggestionType,
    pub target_url: String,
    pub expected_improvement: f64,
    pub implementation_difficulty: Difficulty,
}

/// Performance suggestion types
#[derive(Debug, Clone, PartialEq)]
pub enum PerformanceSuggestionType {
    Caching,
    ImageOptimization,
    ScriptOptimization,
    ContentDelivery,
    ResourceLoading,
}

/// Implementation difficulty
#[derive(Debug, Clone, PartialEq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

/// Render cache for performance
#[derive(Debug, Clone)]
pub struct RenderCache {
    pub cached_pages: HashMap<String, CachedPage>,
    pub cache_size: usize,
    pub max_cache_size: usize,
}

/// Cached page information
#[derive(Debug, Clone)]
pub struct CachedPage {
    pub document: Document,
    pub render_tree: crate::rendering::LayoutTree,
    pub metadata: CacheMetadata,
    pub timestamp: SystemTime,
}

/// Cache metadata
#[derive(Debug, Clone)]
pub struct CacheMetadata {
    pub size_bytes: usize,
    pub access_count: usize,
    pub last_access: SystemTime,
}

/// Accessibility issues
#[derive(Debug, Clone)]
pub struct AccessibilityIssue {
    pub severity: AccessibilitySeverity,
    pub description: String,
    pub recommendation: String,
    pub element_path: String,
}

/// Accessibility severity levels
#[derive(Debug, Clone, PartialEq)]
pub enum AccessibilitySeverity {
    Critical,
    High,
    Medium,
    Low,
}

/// System preference data from APIs
#[derive(Debug, Clone)]
pub struct SystemPreferenceData {
    pub dark_score: f64,
    pub light_score: f64,
    pub confidence: f64,
    pub source: String,
    pub timestamp: SystemTime,
}

/// Hardware sensor data
#[derive(Debug, Clone)]
pub struct HardwareSensorData {
    pub ambient_light_lux: f64,
    pub time_of_day: f64,
    pub geographic_location: GeographicLocation,
    pub system_performance: SystemPerformanceData,
    pub environmental_preference: EnvironmentalPreference,
    pub confidence: f64,
    pub timestamp: SystemTime,
}

/// Geographic location for environmental analysis
#[derive(Debug, Clone)]
pub struct GeographicLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub region: String,
}

/// System performance metrics
#[derive(Debug, Clone)]
pub struct SystemPerformanceData {
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub gpu_usage: f64,
    pub thermal_state: ThermalState,
}

/// System thermal state
#[derive(Debug, Clone)]
pub enum ThermalState {
    Normal,
    Warm,
    Hot,
    Critical,
}

/// Environmental preference derived from sensors
#[derive(Debug, Clone)]
pub struct EnvironmentalPreference {
    pub brightness_preference: f64,
    pub color_temperature: f64,
    pub contrast_preference: f64,
}

/// User preference data
#[derive(Debug, Clone)]
pub struct UserPreferenceData {
    pub browser_theme: BrowserThemeData,
    pub application_themes: Vec<ApplicationThemeData>,
    pub accessibility_settings: AccessibilitySettingsData,
    pub confidence: f64,
    pub timestamp: SystemTime,
}

/// Browser theme preferences
#[derive(Debug, Clone)]
pub struct BrowserThemeData {
    pub preferred_scheme: String,
    pub custom_colors: HashMap<String, String>,
    pub high_contrast: bool,
    pub reduced_motion: bool,
}

/// Application theme data
#[derive(Debug, Clone)]
pub struct ApplicationThemeData {
    pub application_name: String,
    pub theme_preference: String,
    pub custom_settings: HashMap<String, String>,
}

/// Accessibility settings
#[derive(Debug, Clone)]
pub struct AccessibilitySettingsData {
    pub screen_reader: bool,
    pub high_contrast: bool,
    pub large_text: bool,
    pub voice_control: bool,
    pub switch_control: bool,
}

/// Application context data
#[derive(Debug, Clone)]
pub struct ApplicationContextData {
    pub active_application: ActiveApplicationData,
    pub system_state: SystemStateData,
    pub user_activity_patterns: UserActivityData,
    pub confidence: f64,
    pub timestamp: SystemTime,
}

/// Active application information
#[derive(Debug, Clone)]
pub struct ActiveApplicationData {
    pub application_name: String,
    pub window_title: String,
    pub window_class: String,
    pub is_fullscreen: bool,
    pub focus_duration: Duration,
}

/// System state information
#[derive(Debug, Clone)]
pub struct SystemStateData {
    pub power_source: PowerSource,
    pub battery_level: Option<f64>,
    pub network_status: NetworkStatus,
    pub sound_level: f64,
    pub notification_state: NotificationState,
}

/// Power source information
#[derive(Debug, Clone)]
pub enum PowerSource {
    Battery,
    AC,
    UPS,
    Unknown,
}

/// Network status
#[derive(Debug, Clone)]
pub struct NetworkStatus {
    pub is_connected: bool,
    pub connection_type: String,
    pub signal_strength: f64,
}

/// Notification state
#[derive(Debug, Clone)]
pub struct NotificationState {
    pub do_not_disturb: bool,
    pub notification_count: usize,
    pub silent_mode: bool,
}

/// User activity patterns
#[derive(Debug, Clone)]
pub struct UserActivityData {
    pub recent_interactions: Vec<InteractionEvent>,
    pub usage_patterns: HashMap<String, f64>,
    pub time_spent_per_app: HashMap<String, Duration>,
}

/// User interaction event
#[derive(Debug, Clone)]
pub struct InteractionEvent {
    pub event_type: String,
    pub timestamp: SystemTime,
    pub application: String,
    pub element_focused: Option<String>,
}

/// Combined system preference result
#[derive(Debug, Clone)]
pub struct CombinedPreferenceResult {
    pub dark_score: f64,
    pub light_score: f64,
    pub confidence: f64,
    pub contributing_factors: Vec<String>,
}
