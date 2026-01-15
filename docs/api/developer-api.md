# OXIDE Browser Developer API Documentation

Complete API reference for developers extending and integrating with OXIDE Browser.

## Table of Contents

- [API Overview](#api-overview)
- [Core Browser API](#core-browser-api)
- [Security API](#security-api)
- [AI/ML API](#aiml-api)
- [Graphics API](#graphics-api)
- [Physics API](#physics-api)
- [Network API](#network-api)
- [Storage API](#storage-api)
- [Plugin API](#plugin-api)
- [Extension API](#extension-api)
- [Event System API](#event-system-api)
- [Configuration API](#configuration-api)

## API Overview

### API Design Principles

OXIDE Browser APIs are designed with the following principles:

1. **Type Safety**: All APIs use Rust's strong typing system
2. **Error Handling**: Comprehensive error handling with detailed error types
3. **Async Support**: Full async/await support for non-blocking operations
4. **Security**: All APIs respect OXIDE's security model and permissions
5. **Performance**: Optimized for minimal overhead and maximum performance
6. **Cross-Platform**: Consistent API across all supported platforms

### API Versioning

OXIDE Browser uses semantic versioning for its APIs:

- **Major Version**: Breaking changes that require migration
- **Minor Version**: New features, backwards compatible
- **Patch Version**: Bug fixes, backwards compatible

Current API Version: `1.0.0`

### Authentication and Permissions

Most OXIDE Browser APIs require proper authentication and permissions:

```rust
// Check if API has required permissions
fn require_permissions(api: &BrowserAPI, permissions: &[Permission]) -> Result<(), PermissionError> {
    for permission in permissions {
        if !api.has_permission(permission) {
            return Err(PermissionError::Missing(permission.clone()));
        }
    }
    Ok(())
}
```

## Core Browser API

### Browser Instance

The main entry point for interacting with OXIDE Browser.

```rust
pub struct BrowserAPI {
    tabs: TabManager,
    windows: WindowManager,
    navigation: NavigationAPI,
    history: HistoryAPI,
    bookmarks: BookmarkAPI,
    downloads: DownloadManager,
}

impl BrowserAPI {
    /// Create a new browser instance
    pub fn new() -> Result<Self, BrowserError>;
    
    /// Get current active tab
    pub fn active_tab(&self) -> Option<TabId>;
    
    /// Open a new tab with specified URL
    pub async fn open_tab(&self, url: &str) -> Result<TabId, BrowserError>;
    
    /// Close a specific tab
    pub async fn close_tab(&self, tab_id: TabId) -> Result<(), BrowserError>;
    
    /// Navigate to a URL in a tab
    pub async fn navigate(&self, tab_id: TabId, url: &str) -> Result<(), BrowserError>;
}
```

### Tab Management

```rust
pub trait TabManager {
    /// Create a new tab
    async fn create_tab(&self) -> Result<TabId, TabError>;
    
    /// Create a tab with specific URL
    async fn create_tab_with_url(&self, url: &str) -> Result<TabId, TabError>;
    
    /// Close a tab
    async fn close_tab(&self, tab_id: TabId) -> Result<(), TabError>;
    
    /// Get tab information
    fn get_tab_info(&self, tab_id: TabId) -> Result<TabInfo, TabError>;
    
    /// List all tabs
    fn list_tabs(&self) -> Vec<TabInfo>;
    
    /// Switch to a different tab
    fn switch_to_tab(&self, tab_id: TabId) -> Result<(), TabError>;
}

#[derive(Debug, Clone)]
pub struct TabInfo {
    pub id: TabId,
    pub title: String,
    pub url: String,
    pub is_active: bool,
    pub is_loading: bool,
    pub favicon: Option<Vec<u8>>,
}
```

### Window Management

```rust
pub trait WindowManager {
    /// Create a new window
    async fn create_window(&self) -> Result<WindowId, WindowError>;
    
    /// Create a window with specific size
    async fn create_window_with_size(&self, width: u32, height: u32) -> Result<WindowId, WindowError>;
    
    /// Close a window
    async fn close_window(&self, window_id: WindowId) -> Result<(), WindowError>;
    
    /// Get window information
    fn get_window_info(&self, window_id: WindowId) -> Result<WindowInfo, WindowError>;
    
    /// List all windows
    fn list_windows(&self) -> Vec<WindowInfo>;
    
    /// Set window title
    fn set_window_title(&self, window_id: WindowId, title: &str) -> Result<(), WindowError>;
}

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub id: WindowId,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub is_focused: bool,
    pub tabs: Vec<TabId>,
}
```

### Navigation API

```rust
pub trait NavigationAPI {
    /// Navigate to URL
    async fn navigate(&self, tab_id: TabId, url: &str) -> Result<(), NavigationError>;
    
    /// Go back in history
    async fn go_back(&self, tab_id: TabId) -> Result<(), NavigationError>;
    
    /// Go forward in history
    async fn go_forward(&self, tab_id: TabId) -> Result<(), NavigationError>;
    
    /// Reload current page
    async fn reload(&self, tab_id: TabId) -> Result<(), NavigationError>;
    
    /// Stop loading
    async fn stop(&self, tab_id: TabId) -> Result<(), NavigationError>;
    
    /// Get current URL
    fn get_current_url(&self, tab_id: TabId) -> Result<String, NavigationError>;
    
    /// Get page title
    fn get_page_title(&self, tab_id: TabId) -> Result<String, NavigationError>;
}
```

## Security API

### Security Context

```rust
pub struct SecurityContext {
    pub origin: Origin,
    pub permissions: HashSet<Permission>,
    pub sandbox: bool,
    pub csp_enabled: bool,
}

pub trait SecurityAPI {
    /// Check if operation is allowed
    fn is_allowed(&self, operation: SecurityOperation, context: &SecurityContext) -> bool;
    
    /// Request permission
    async fn request_permission(&self, permission: Permission) -> Result<bool, SecurityError>;
    
    /// Get security context for origin
    fn get_security_context(&self, origin: &str) -> Option<SecurityContext>;
    
    /// Set content security policy
    fn set_csp(&self, tab_id: TabId, csp: &str) -> Result<(), SecurityError>;
    
    /// Validate URL
    fn validate_url(&self, url: &str) -> Result<ValidatedUrl, SecurityError>;
}
```

### Content Security Policy

```rust
pub struct CSPManager {
    policies: HashMap<TabId, ContentSecurityPolicy>,
}

impl CSPManager {
    /// Apply CSP policy to tab
    pub fn apply_policy(&mut self, tab_id: TabId, policy: ContentSecurityPolicy) -> Result<(), CSPError>;
    
    /// Remove CSP policy from tab
    pub fn remove_policy(&mut self, tab_id: TabId) -> Result<(), CSPError>;
    
    /// Validate resource against CSP
    pub fn validate_resource(&self, tab_id: TabId, resource: &Resource) -> Result<(), CSPViolation>;
}

#[derive(Debug, Clone)]
pub struct ContentSecurityPolicy {
    pub default_src: Vec<Source>,
    pub script_src: Vec<Source>,
    pub style_src: Vec<Source>,
    pub img_src: Vec<Source>,
    pub connect_src: Vec<Source>,
    pub frame_src: Vec<Source>,
}
```

## AI/ML API

### AI Assistant

```rust
pub struct AIAssistant {
    model_manager: ModelManager,
    inference_engine: InferenceEngine,
    conversation_manager: ConversationManager,
}

impl AIAssistant {
    /// Process text query
    pub async fn process_text(&self, query: &str, context: &AIContext) -> Result<AIResponse, AIError>;
    
    /// Process image with AI
    pub async fn process_image(&self, image: &[u8], context: &AIContext) -> Result<AIResponse, AIError>;
    
    /// Start conversation session
    pub async fn start_conversation(&self) -> Result<ConversationId, AIError>;
    
    /// Continue conversation
    pub async fn continue_conversation(&self, conversation_id: ConversationId, message: &str) -> Result<AIResponse, AIError>;
    
    /// Get conversation history
    fn get_conversation_history(&self, conversation_id: ConversationId) -> Result<Vec<ConversationMessage>, AIError>;
}

#[derive(Debug, Clone)]
pub struct AIContext {
    pub tab_id: Option<TabId>,
    pub url: Option<String>,
    pub language: String,
    pub preferences: AIPreferences,
    pub privacy_level: PrivacyLevel,
}

#[derive(Debug, Clone)]
pub struct AIResponse {
    pub text: String,
    pub confidence: f32,
    pub sources: Vec<String>,
    pub suggestions: Vec<String>,
    pub metadata: HashMap<String, String>,
}
```

### Model Management

```rust
pub trait ModelManager {
    /// Load AI model
    async fn load_model(&self, model_id: &str) -> Result<ModelHandle, ModelError>;
    
    /// Unload AI model
    async fn unload_model(&self, handle: ModelHandle) -> Result<(), ModelError>;
    
    /// Get model information
    fn get_model_info(&self, handle: ModelHandle) -> Result<ModelInfo, ModelError>;
    
    /// List available models
    fn list_models(&self) -> Vec<ModelInfo>;
    
    /// Update model
    async fn update_model(&self, model_id: &str) -> Result<(), ModelError>;
}

#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub size: u64,
    pub capabilities: Vec<ModelCapability>,
    pub privacy_level: PrivacyLevel,
    pub local_only: bool,
}
```

## Graphics API

### Rendering Context

```rust
pub struct GraphicsContext {
    device: Arc<dyn GraphicsDevice>,
    queue: CommandQueue,
    resources: ResourceManager,
}

pub trait GraphicsAPI {
    /// Create rendering context
    fn create_context(&self, window: &Window) -> Result<GraphicsContext, GraphicsError>;
    
    /// Create texture
    fn create_texture(&self, context: &GraphicsContext, desc: &TextureDesc) -> Result<Texture, GraphicsError>;
    
    /// Create buffer
    fn create_buffer(&self, context: &GraphicsContext, desc: &BufferDesc) -> Result<Buffer, GraphicsError>;
    
    /// Create shader
    fn create_shader(&self, context: &GraphicsContext, desc: &ShaderDesc) -> Result<Shader, GraphicsError>;
    
    /// Submit rendering commands
    fn submit_commands(&self, context: &GraphicsContext, commands: &[Command]) -> Result<(), GraphicsError>;
}

#[derive(Debug, Clone)]
pub struct TextureDesc {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub usage: TextureUsage,
    pub samples: u8,
}

#[derive(Debug, Clone)]
pub struct BufferDesc {
    pub size: usize,
    pub usage: BufferUsage,
    pub format: BufferFormat,
}
```

### Canvas API

```rust
pub struct Canvas2D {
    context: GraphicsContext,
    width: u32,
    height: u32,
    current_transform: Transform2D,
}

impl Canvas2D {
    /// Create new canvas
    pub fn new(context: GraphicsContext, width: u32, height: u32) -> Result<Self, CanvasError>;
    
    /// Clear canvas
    pub fn clear(&mut self, color: Color) -> Result<(), CanvasError>;
    
    /// Draw rectangle
    pub fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Color) -> Result<(), CanvasError>;
    
    /// Draw text
    pub fn draw_text(&mut self, text: &str, x: f32, y: f32, font: &Font, color: Color) -> Result<(), CanvasError>;
    
    /// Draw image
    pub fn draw_image(&mut self, image: &Texture, x: f32, y: f32, width: f32, height: f32) -> Result<(), CanvasError>;
    
    /// Apply transformation
    pub fn transform(&mut self, transform: Transform2D) -> Result<(), CanvasError>;
}
```

## Physics API

### Physics World

```rust
pub struct PhysicsWorld {
    bodies: HashMap<BodyId, RigidBody>,
    constraints: HashMap<ConstraintId, Constraint>,
    collision_detector: CollisionDetector,
    integrator: Integrator,
}

pub trait PhysicsAPI {
    /// Create physics world
    fn create_world(&self) -> Result<PhysicsWorld, PhysicsError>;
    
    /// Add rigid body
    fn add_body(&mut self, world: &mut PhysicsWorld, body: RigidBody) -> Result<BodyId, PhysicsError>;
    
    /// Add constraint
    fn add_constraint(&mut self, world: &mut PhysicsWorld, constraint: Constraint) -> Result<ConstraintId, PhysicsError>;
    
    /// Step simulation
    fn step(&mut self, world: &mut PhysicsWorld, delta_time: f32) -> Result<(), PhysicsError>;
    
    /// Raycast
    fn raycast(&self, world: &PhysicsWorld, ray: &Ray) -> Option<RaycastHit>;
    
    /// Remove body
    fn remove_body(&mut self, world: &mut PhysicsWorld, body_id: BodyId) -> Result<(), PhysicsError>;
}

#[derive(Debug, Clone)]
pub struct RigidBody {
    pub id: BodyId,
    pub position: Vector3<f32>,
    pub rotation: Quaternion<f32>,
    pub velocity: Vector3<f32>,
    pub angular_velocity: Vector3<f32>,
    pub mass: f32,
    pub shape: CollisionShape,
    pub material: Material,
}
```

## Network API

### HTTP Client

```rust
pub struct HttpClient {
    connection_pool: ConnectionPool,
    tls_manager: TlsManager,
    cache: CacheManager,
}

impl HttpClient {
    /// Create new HTTP client
    pub fn new() -> Result<Self, HttpError>;
    
    /// Send GET request
    pub async fn get(&self, url: &str) -> Result<HttpResponse, HttpError>;
    
    /// Send POST request
    pub async fn post(&self, url: &str, body: &[u8]) -> Result<HttpResponse, HttpError>;
    
    /// Send custom request
    pub async fn request(&self, method: HttpMethod, url: &str, headers: &HashMap<String, String>, body: Option<&[u8]>) -> Result<HttpResponse, HttpError>;
    
    /// Download file
    pub async fn download(&self, url: &str, path: &Path) -> Result<(), DownloadError>;
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status_code: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub url: String,
}
```

### WebSocket

```rust
pub struct WebSocket {
    connection: WebSocketConnection,
    event_handler: Box<dyn WebSocketEventHandler>,
}

impl WebSocket {
    /// Connect to WebSocket server
    pub async fn connect(url: &str) -> Result<Self, WebSocketError>;
    
    /// Send message
    pub async fn send(&self, message: &WebSocketMessage) -> Result<(), WebSocketError>;
    
    /// Receive message
    pub async fn receive(&self) -> Result<WebSocketMessage, WebSocketError>;
    
    /// Close connection
    pub async fn close(&self, code: u16, reason: &str) -> Result<(), WebSocketError>;
}

#[derive(Debug, Clone)]
pub enum WebSocketMessage {
    Text(String),
    Binary(Vec<u8>),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
}
```

## Storage API

### Local Storage

```rust
pub struct LocalStorage {
    database: SQLite,
    encryption: EncryptionManager,
}

impl LocalStorage {
    /// Store data
    pub async fn set(&self, key: &str, value: &[u8]) -> Result<(), StorageError>;
    
    /// Retrieve data
    pub async fn get(&self, key: &str) -> Result<Vec<u8>, StorageError>;
    
    /// Delete data
    pub async fn delete(&self, key: &str) -> Result<(), StorageError>;
    
    /// Check if key exists
    pub async fn exists(&self, key: &str) -> Result<bool, StorageError>;
    
    /// List all keys
    pub async fn keys(&self) -> Result<Vec<String>, StorageError>;
    
    /// Clear all data
    pub async fn clear(&self) -> Result<(), StorageError>;
}
```

### Sync Engine

```rust
pub struct SyncEngine {
    local_storage: LocalStorage,
    cloud_sync: CloudSync,
    conflict_resolver: ConflictResolver,
}

impl SyncEngine {
    /// Enable sync for data type
    pub async fn enable_sync(&self, data_type: DataType) -> Result<(), SyncError>;
    
    /// Disable sync for data type
    pub async fn disable_sync(&self, data_type: DataType) -> Result<(), SyncError>;
    
    /// Sync data with cloud
    pub async fn sync(&self) -> Result<SyncResult, SyncError>;
    
    /// Get sync status
    pub fn get_sync_status(&self) -> SyncStatus;
    
    /// Resolve sync conflict
    pub async fn resolve_conflict(&self, conflict_id: ConflictId, resolution: ConflictResolution) -> Result<(), SyncError>;
}

#[derive(Debug, Clone)]
pub enum DataType {
    Bookmarks,
    History,
    Passwords,
    Settings,
    Extensions,
}
```

## Plugin API

### Plugin Manager

```rust
pub struct PluginManager {
    plugins: HashMap<PluginId, PluginInstance>,
    sandbox: PluginSandbox,
    api_registry: APIRegistry,
}

pub trait PluginManager {
    /// Load plugin
    async fn load_plugin(&self, plugin_path: &Path) -> Result<PluginId, PluginError>;
    
    /// Unload plugin
    async fn unload_plugin(&self, plugin_id: PluginId) -> Result<(), PluginError>;
    
    /// Get plugin information
    fn get_plugin_info(&self, plugin_id: PluginId) -> Result<PluginInfo, PluginError>;
    
    /// List all loaded plugins
    fn list_plugins(&self) -> Vec<PluginInfo>;
    
    /// Reload plugin
    async fn reload_plugin(&self, plugin_id: PluginId) -> Result<(), PluginError>;
}

#[derive(Debug, Clone)]
pub struct PluginInfo {
    pub id: PluginId,
    pub name: String,
    pub version: String,
    pub description: String,
    pub permissions: Vec<Permission>,
    pub api_version: String,
}
```

### Plugin Context

```rust
pub struct PluginContext {
    pub id: PluginId,
    pub permissions: HashSet<Permission>,
    pub storage: PluginStorage,
    pub network: NetworkAPI,
    pub ui: UIAPI,
    pub events: EventAPI,
}

pub trait PluginAPI {
    /// Get plugin context
    fn get_context(&self) -> &PluginContext;
    
    /// Register event handler
    fn register_event_handler(&self, event_type: EventType, handler: Box<dyn EventHandler>) -> Result<(), PluginError>;
    
    /// Create UI element
    fn create_ui_element(&self, element_type: UIElementType) -> Result<UIElement, PluginError>;
    
    /// Make HTTP request
    async fn http_request(&self, request: HttpRequest) -> Result<HttpResponse, PluginError>;
    
    /// Store data
    async fn store_data(&self, key: &str, data: &[u8]) -> Result<(), PluginError>;
    
    /// Retrieve data
    async fn get_data(&self, key: &str) -> Result<Vec<u8>, PluginError>;
}
```

## Extension API

### Content Scripts

```rust
pub trait ContentScript {
    /// Script name
    fn name(&self) -> &str;
    
    /// Match patterns for URLs
    fn match_patterns(&self) -> Vec<String>;
    
    /// Run on document load
    fn on_document_load(&self, context: &DocumentContext) -> Result<(), ExtensionError>;
    
    /// Run on page navigation
    fn on_page_navigate(&self, context: &NavigationContext) -> Result<(), ExtensionError>;
    
    /// Handle messages
    fn on_message(&self, message: &Message, context: &ExtensionContext) -> Result<Option<Message>, ExtensionError>;
}

pub struct DocumentContext {
    pub url: String,
    pub title: String,
    pub dom_root: Arc<DomNode>,
    pub event_target: EventTarget,
}
```

### Background Scripts

```rust
pub trait BackgroundScript {
    /// Script name
    fn name(&self) -> &str;
    
    /// On startup
    fn on_startup(&self) -> Result<(), ExtensionError>;
    
    /// On shutdown
    fn on_shutdown(&self) -> Result<(), ExtensionError>;
    
    /// Handle browser action
    fn on_browser_action(&self, tab: TabId, context: &ExtensionContext) -> Result<(), ExtensionError>;
    
    /// Handle messages from content scripts
    fn on_message(&self, message: &Message, context: &ExtensionContext) -> Result<Option<Message>, ExtensionError>;
}
```

## Event System API

### Event Types

```rust
#[derive(Debug, Clone)]
pub enum BrowserEvent {
    TabCreated(TabId),
    TabClosed(TabId),
    TabActivated(TabId),
    NavigationStarted(TabId, String),
    NavigationCompleted(TabId, String),
    PageLoaded(TabId),
    DownloadStarted(DownloadId),
    DownloadCompleted(DownloadId),
    SecurityWarning(SecurityWarning),
    AIResponse(ConversationId, AIResponse),
    PerformanceAlert(PerformanceAlert),
}

pub trait EventHandler {
    fn handle_event(&self, event: &BrowserEvent) -> Result<(), EventError>;
    fn event_types(&self) -> Vec<EventType>;
    fn priority(&self) -> EventPriority;
}
```

### Event Dispatcher

```rust
pub struct EventDispatcher {
    handlers: HashMap<EventType, Vec<Box<dyn EventHandler>>>,
    queue: Arc<crossbeam::queue::SegQueue<BrowserEvent>>,
    priority_queue: PriorityQueue<BrowserEvent, EventPriority>,
}

impl EventDispatcher {
    /// Register event handler
    pub fn register_handler(&mut self, event_type: EventType, handler: Box<dyn EventHandler>) -> Result<(), EventError>;
    
    /// Unregister event handler
    pub fn unregister_handler(&mut self, event_type: EventType, handler_id: HandlerId) -> Result<(), EventError>;
    
    /// Dispatch event
    pub fn dispatch(&self, event: BrowserEvent) -> Result<(), EventError>;
    
    /// Start event processing
    pub async fn start_processing(&self);
}
```

## Configuration API

### Settings Management

```rust
pub struct SettingsManager {
    settings: Arc<RwLock<Settings>>,
    storage: SettingsStorage,
    notifier: SettingsNotifier,
}

impl SettingsManager {
    /// Get setting value
    pub fn get<T>(&self, key: &str) -> Result<T, SettingsError>
    where
        T: serde::de::DeserializeOwned;
    
    /// Set setting value
    pub fn set<T>(&self, key: &str, value: &T) -> Result<(), SettingsError>
    where
        T: serde::Serialize;
    
    /// Watch setting changes
    pub fn watch<T>(&self, key: &str) -> Result<SettingsWatcher<T>, SettingsError>
    where
        T: serde::de::DeserializeOwned + Clone;
    
    /// Reset to defaults
    pub fn reset(&self, key: Option<&str>) -> Result<(), SettingsError>;
    
    /// Export settings
    pub async fn export(&self) -> Result<SettingsExport, SettingsError>;
    
    /// Import settings
    pub async fn import(&self, export: &SettingsExport) -> Result<(), SettingsError>;
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub privacy: PrivacySettings,
    pub security: SecuritySettings,
    pub performance: PerformanceSettings,
    pub ai: AISettings,
    pub graphics: GraphicsSettings,
    pub network: NetworkSettings,
}
```

---

This API documentation provides developers with comprehensive access to OXIDE Browser's capabilities. All APIs are designed to be secure, performant, and easy to use while maintaining OXIDE's core principles of privacy and security.