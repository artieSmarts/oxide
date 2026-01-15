# Security Module API

The Security module provides comprehensive security management, component isolation, capability-based access control, and security auditing for the Oxide Component System.

## SecurityManager

The main security management interface for the component system.

```rust
#[derive(Debug)]
pub struct SecurityManager {
    // Security configuration and state
}

impl SecurityManager {
    /// Create a new security manager
    pub fn new() -> Self;
    
    /// Check if a component has access to a capability
    pub async fn check_capability(&self, component_id: &ComponentId, capability: &str) -> OxideResult<bool>;
    
    /// Get security statistics
    pub fn get_stats(&self) -> SecurityStats;
}
```

**Example:**
```rust
let security_manager = SecurityManager::new();

// Check if component has capability access
let has_access = security_manager.check_capability(&component_id, "data.processing").await?;
```

## Security Context

### SecurityContext

Security context for component execution.

```rust
#[derive(Debug, Clone)]
pub struct SecurityContext {
    pub component_id: ComponentId,
    pub permissions: Permissions,
    pub resource_limits: ResourceLimits,
    pub isolation_level: IsolationLevel,
    pub audit_trail: Arc<Mutex<Vec<SecurityEvent>>>,
}
```

## Permissions System

### Permissions

Component permissions for various operations.

```rust
#[derive(Debug, Clone, Default)]
pub struct Permissions {
    pub can_access_network: bool,
    pub can_access_filesystem: bool,
    pub can_create_processes: bool,
    pub can_modify_system_state: bool,
    pub custom_permissions: HashMap<String, bool>,
}
```

**Example:**
```rust
let mut permissions = Permissions::default();
permissions.can_access_network = true;
permissions.can_access_filesystem = true;
permissions.custom_permissions.insert("custom.feature".to_string(), true);
```

### Permission Checking

```rust
impl Permissions {
    /// Check if component has a specific permission
    pub fn has_permission(&self, permission: &str) -> bool {
        match permission {
            "network.access" => self.can_access_network,
            "filesystem.access" => self.can_access_filesystem,
            "process.create" => self.can_create_processes,
            "system.state.modify" => self.can_modify_system_state,
            _ => self.custom_permissions.get(permission).copied().unwrap_or(false),
        }
    }
    
    /// Grant a permission
    pub fn grant_permission(&mut self, permission: &str) {
        match permission {
            "network.access" => self.can_access_network = true,
            "filesystem.access" => self.can_access_filesystem = true,
            "process.create" => self.can_create_processes = true,
            "system.state.modify" => self.can_modify_system_state = true,
            _ => { self.custom_permissions.insert(permission.to_string(), true); }
        }
    }
    
    /// Revoke a permission
    pub fn revoke_permission(&mut self, permission: &str) {
        match permission {
            "network.access" => self.can_access_network = false,
            "filesystem.access" => self.can_access_filesystem = false,
            "process.create" => self.can_create_processes = false,
            "system.state.modify" => self.can_modify_system_state = false,
            _ => { self.custom_permissions.insert(permission.to_string(), false); }
        }
    }
}
```

**Example:**
```rust
let mut permissions = Permissions::default();

// Check permissions
if permissions.has_permission("network.access") {
    println!("Component can access network");
}

// Grant permissions
permissions.grant_permission("network.access");
permissions.grant_permission("custom.feature");

// Revoke permissions
permissions.revoke_permission("filesystem.access");
```

## Resource Limits

### ResourceLimits

Resource usage limits for components.

```rust
#[derive(Debug, Clone)]
pub struct ResourceLimits {
    pub max_memory: u64,
    pub max_cpu_percent: f32,
    pub max_file_descriptors: u32,
    pub max_network_connections: u32,
}
```

**Example:**
```rust
let limits = ResourceLimits {
    max_memory: 1024 * 1024 * 1024, // 1GB
    max_cpu_percent: 80.0,
    max_file_descriptors: 100,
    max_network_connections: 50,
};
```

### Resource Monitoring

```rust
impl ResourceLimits {
    /// Check if current usage exceeds limits
    pub fn is_exceeded(&self, current_memory: u64, current_cpu: f32, 
                      current_fds: u32, current_connections: u32) -> bool {
        current_memory > self.max_memory ||
        current_cpu > self.max_cpu_percent ||
        current_fds > self.max_file_descriptors ||
        current_connections > self.max_network_connections
    }
    
    /// Get usage percentage
    pub fn usage_percentage(&self, current_memory: u64, current_cpu: f32, 
                          current_fds: u32, current_connections: u32) -> f64 {
        let memory_pct = (current_memory as f64 / self.max_memory as f64) * 100.0;
        let cpu_pct = (current_cpu / self.max_cpu_percent) * 100.0;
        let fd_pct = (current_fds as f64 / self.max_file_descriptors as f64) * 100.0;
        let conn_pct = (current_connections as f64 / self.max_network_connections as f64) * 100.0;
        
        (memory_pct + cpu_pct + fd_pct + conn_pct) / 4.0
    }
}
```

**Example:**
```rust
let limits = ResourceLimits::default();

// Check if usage exceeds limits
if limits.is_exceeded(2_000_000_000, 90.0, 120, 60) {
    println!("Component exceeded resource limits");
}

// Get usage percentage
let usage = limits.usage_percentage(500_000_000, 25.0, 20, 10);
println!("Resource usage: {:.1}%", usage);
```

## Isolation Levels

### IsolationLevel

Component isolation strategies.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    None,        // No isolation - same process, no restrictions
    Thread,      // Thread-level isolation - separate threads
    Process,     // Process-level isolation - separate processes  
    Container,   // Container-level isolation - sandboxed environment
}
```

**Example:**
```rust
let isolation_level = IsolationLevel::Thread;

match isolation_level {
    IsolationLevel::None => println!("No isolation"),
    IsolationLevel::Thread => println!("Thread-level isolation"),
    IsolationLevel::Process => println!("Process-level isolation"),
    IsolationLevel::Container => println!("Container-level isolation"),
}
```

## Security Auditing

### SecurityEvent

Security event for audit trail.

```rust
#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub timestamp: std::time::Instant,
    pub event_type: SecurityEventType,
    pub description: String,
    pub allowed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityEventType {
    CapabilityAccess,
    ResourceAccess,
    NetworkAccess,
    FilesystemAccess,
    ProcessCreation,
}
```

### Audit Trail Management

```rust
impl SecurityContext {
    /// Record a security event
    pub fn record_event(&mut self, event_type: SecurityEventType, description: String, allowed: bool) {
        let event = SecurityEvent {
            timestamp: std::time::Instant::now(),
            event_type,
            description,
            allowed,
        };
        
        self.audit_trail.lock().push(event);
    }
    
    /// Get audit trail
    pub fn get_audit_trail(&self) -> Vec<SecurityEvent> {
        self.audit_trail.lock().clone()
    }
    
    /// Clear audit trail
    pub fn clear_audit_trail(&self) {
        self.audit_trail.lock().clear();
    }
}
```

**Example:**
```rust
let mut security_context = SecurityContext::new(
    component_id.clone(),
    Permissions::default(),
    ResourceLimits::default(),
    IsolationLevel::Thread,
    Arc::new(Mutex::new(Vec::new())),
);

// Record security events
security_context.record_event(
    SecurityEventType::CapabilityAccess,
    "Accessed data.processing capability".to_string(),
    true,
);

security_context.record_event(
    SecurityEventType::NetworkAccess,
    "Attempted network connection to external API".to_string(),
    false, // Denied
);

// Get audit trail
let audit_trail = security_context.get_audit_trail();
for event in &audit_trail {
    println!("{}: {} - {}", 
             match event.event_type {
                 SecurityEventType::CapabilityAccess => "Capability",
                 SecurityEventType::NetworkAccess => "Network",
                 _ => "Other",
             },
             event.description,
             if event.allowed { "Allowed" } else { "Denied" });
}
```

## Security Statistics

### SecurityStats

Security monitoring statistics.

```rust
#[derive(Debug, Clone, Default)]
pub struct SecurityStats {
    pub total_checks: u64,
    pub denied_access: u64,
    pub active_components: u64,
    pub violations_detected: u32,
    pub capabilities_checked: u64,
    pub isolation_violations: u32,
}
```

**Example:**
```rust
let stats = security_manager.get_stats();

println!("Total security checks: {}", stats.total_checks);
println!("Access denied: {}", stats.denied_access);
println!("Security violations: {}", stats.violations_detected);

let denial_rate = if stats.total_checks > 0 {
    (stats.denied_access as f64 / stats.total_checks as f64) * 100.0
} else {
    0.0
};
println!("Denial rate: {:.2}%", denial_rate);
```

## Security Validation

### Component Security Validation

```rust
#[async_trait]
impl Component {
    /// Validate security requirements
    fn validate_security(&self) -> OxideResult<ValidationResult>;
}
```

**Example:**
```rust
impl MyComponent {
    fn validate_security(&self) -> OxideResult<ValidationResult> {
        let mut result = ValidationResult::valid();
        
        // Check required permissions
        let required_permissions = ["network.access", "data.processing"];
        for permission in &required_permissions {
            if !self.has_permission(permission) {
                result = result.with_error(format!("Missing required permission: {}", permission));
            }
        }
        
        // Check resource limits
        if self.memory_requirement > 1024 * 1024 * 1024 { // 1GB
            result = result.with_error("Memory requirement exceeds security limits");
        }
        
        Ok(result)
    }
}
```

## Security Policies

### Policy Enforcement

```rust
pub struct SecurityPolicy {
    pub name: String,
    pub rules: Vec<SecurityRule>,
    pub enforcement_level: EnforcementLevel,
}

#[derive(Debug, Clone, Copy)]
pub enum EnforcementLevel {
    Advisory,  // Log violations but allow operation
    Enforced,  // Block operations that violate policy
    Strict,    // Block operations and terminate component
}
```

### Security Rules

```rust
#[derive(Debug, Clone)]
pub struct SecurityRule {
    pub condition: SecurityCondition,
    pub action: SecurityAction,
    pub description: String,
}

#[derive(Debug, Clone)]
pub enum SecurityCondition {
    PermissionRequired(String),
    ResourceLimitExceeded(String),
    IsolationLevelBelow(IsolationLevel),
    Custom(String), // Custom condition logic
}

#[derive(Debug, Clone)]
pub enum SecurityAction {
    Allow,
    Deny,
    Log(String),
    Quarantine,
}
```

**Example:**
```rust
let policy = SecurityPolicy {
    name: "Production Security Policy".to_string(),
    rules: vec![
        SecurityRule {
            condition: SecurityCondition::PermissionRequired("network.access".to_string()),
            action: SecurityAction::Deny,
            description: "Deny network access without explicit permission".to_string(),
        },
        SecurityRule {
            condition: SecurityCondition::ResourceLimitExceeded("memory".to_string()),
            action: SecurityAction::Log("Memory limit exceeded".to_string()),
            description: "Log memory limit violations".to_string(),
        },
        SecurityRule {
            condition: SecurityCondition::IsolationLevelBelow(IsolationLevel::Thread),
            action: SecurityAction::Quarantine,
            description: "Quarantine components without thread isolation".to_string(),
        },
    ],
    enforcement_level: EnforcementLevel::Enforced,
};
```

## Complete Security Example

```rust
use oxide_components::*;
use std::collections::HashMap;
use std::sync::Arc;

#[tokio::main]
async fn main() -> OxideResult<()> {
    // Create security manager
    let security_manager = SecurityManager::new();
    
    // Define component security context
    let component_id = ComponentId::new("secure-processor");
    
    // Set up permissions
    let mut permissions = Permissions::default();
    permissions.can_access_network = true;
    permissions.can_access_filesystem = true;
    permissions.custom_permissions.insert("data.processing".to_string(), true);
    
    // Set up resource limits
    let resource_limits = ResourceLimits {
        max_memory: 512 * 1024 * 1024, // 512MB
        max_cpu_percent: 50.0,
        max_file_descriptors: 50,
        max_network_connections: 10,
    };
    
    // Create security context
    let mut security_context = SecurityContext {
        component_id: component_id.clone(),
        permissions,
        resource_limits,
        isolation_level: IsolationLevel::Thread,
        audit_trail: Arc::new(Mutex::new(Vec::new())),
    };
    
    // Simulate security operations
    let operations = vec![
        ("data.processing", true, "Processing data"),
        ("network.access", true, "Network request"),
        ("filesystem.write", false, "File write attempt"),
    ];
    
    for (capability, expected_allowed, description) in operations {
        // Check capability access
        let allowed = security_manager.check_capability(&component_id, capability).await?;
        
        // Record audit event
        security_context.record_event(
            SecurityEventType::CapabilityAccess,
            format!("{}: {}", description, capability),
            allowed,
        );
        
        // Log result
        if allowed == expected_allowed {
            println!("✓ {} - {} (expected: {}, got: {})", 
                     if allowed { "ALLOWED" } else { "DENIED" }, 
                     description, expected_allowed, allowed);
        } else {
            println!("✗ {} - {} (expected: {}, got: {})", 
                     if allowed { "ALLOWED" } else { "DENIED" }, 
                     description, expected_allowed, allowed);
        }
    }
    
    // Check resource usage
    let current_usage = (256 * 1024 * 1024, 25.0, 20, 5); // memory, cpu, fds, connections
    let usage_exceeded = security_context.resource_limits.is_exceeded(
        current_usage.0, current_usage.1, current_usage.2, current_usage.3
    );
    
    let usage_pct = security_context.resource_limits.usage_percentage(
        current_usage.0, current_usage.1, current_usage.2, current_usage.3
    );
    
    println!("Resource usage: {:.1}%", usage_pct);
    println!("Limits exceeded: {}", usage_exceeded);
    
    // Get audit trail
    let audit_trail = security_context.get_audit_trail();
    println!("\nAudit Trail:");
    for event in &audit_trail {
        println!("  {} - {} ({})", 
                 event.timestamp.elapsed().as_secs(),
                 event.description,
                 if event.allowed { "ALLOWED" } else { "DENIED" });
    }
    
    // Get security statistics
    let stats = security_manager.get_stats();
    println!("\nSecurity Statistics:");
    println!("  Total checks: {}", stats.total_checks);
    println!("  Denied access: {}", stats.denied_access);
    println!("  Active components: {}", stats.active_components);
    
    Ok(())
}
```

## Security Best Practices

### 1. Principle of Least Privilege
Only grant the minimum permissions required:

```rust
// Bad: Too broad permissions
let mut permissions = Permissions::default();
permissions.can_access_network = true;
permissions.can_access_filesystem = true;
permissions.can_create_processes = true;
permissions.can_modify_system_state = true;

// Good: Minimal required permissions
let mut permissions = Permissions::default();
permissions.can_access_network = true; // Only if network access is needed
```

### 2. Resource Limits
Set appropriate resource limits based on component requirements:

```rust
let resource_limits = ResourceLimits {
    max_memory: component.get_max_memory_usage(), // Based on analysis
    max_cpu_percent: component.get_max_cpu_usage(), // Based on analysis
    max_file_descriptors: component.get_max_fds(), // Based on analysis
    max_network_connections: component.get_max_connections(), // Based on analysis
};
```

### 3. Audit Trail
Maintain comprehensive audit trails:

```rust
// Record all security-relevant events
security_context.record_event(
    SecurityEventType::CapabilityAccess,
    format!("Component {} accessed capability {}", component_id, capability),
    allowed,
);
```

### 4. Isolation Levels
Use appropriate isolation levels based on component trust:

```rust
let isolation_level = match component.trust_level {
    TrustLevel::Internal => IsolationLevel::Thread,
    TrustLevel::ThirdParty => IsolationLevel::Process,
    TrustLevel::Untrusted => IsolationLevel::Container,
};
```

### 5. Security Monitoring
Monitor security statistics and alert on violations:

```rust
let stats = security_manager.get_stats();
let violation_rate = stats.violations_detected as f64 / stats.total_checks as f64;

if violation_rate > 0.05 { // 5% violation rate
    eprintln!("High security violation rate: {:.2}%", violation_rate * 100.0);
    // Trigger security alert
}
```

---

*Next: [Serialization Module API](serialization.md)*