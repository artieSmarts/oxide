//! Service Registry for AI Microservices
//!
//! Dynamic service discovery and health management for AI service mesh.

use crate::custom_serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::custom_log::trace as tracing_{error, info, warn};

/// Service instance information
#[derive(Debug, Clone)]
pub struct ServiceInstance {
    pub service_id: String,
    pub service_name: String,
    pub service_type: String,
    pub endpoint: String,
    pub health_check_url: String,
    pub is_healthy: bool,
    pub last_health_check: Instant,
    pub registration_time: Instant,
    pub metadata: HashMap<String, crate::custom_serde_json::Value>,
    pub load_factor: f64,
}

/// Service registry entry
#[derive(Debug, Clone)]
pub struct ServiceRegistryEntry {
    pub instances: Vec<ServiceInstance>,
    pub total_instances: usize,
    pub healthy_instances: usize,
    pub last_updated: Instant,
}

/// Service registry configuration
#[derive(Debug, Clone)]
pub struct ServiceRegistryConfig {
    pub health_check_interval: Duration,
    pub unhealthy_threshold: u32,
    pub load_balancing_strategy: LoadBalancingStrategy,
    pub enable_circuit_breaker: bool,
}

/// Load balancing strategies
#[derive(Debug, Clone, PartialEq)]
pub enum LoadBalancingStrategy {
    RoundRobin,
    LeastConnections,
    WeightedRoundRobin,
    Random,
}

/// Service registry for dynamic service discovery
#[derive(Debug)]
pub struct ServiceRegistry {
    /// Registered services
    services: HashMap<String, ServiceRegistryEntry>,
    /// Configuration
    config: ServiceRegistryConfig,
    /// Service discovery cache
    discovery_cache: HashMap<String, (Vec<String>, Instant)>,
    /// Cache TTL
    cache_ttl: Duration,
}

impl ServiceRegistry {
    /// Create new service registry
    pub fn new() -> Self {
        let config = ServiceRegistryConfig {
            health_check_interval: Duration::from_secs(30),
            unhealthy_threshold: 3,
            load_balancing_strategy: LoadBalancingStrategy::RoundRobin,
            enable_circuit_breaker: true,
        };

        Self {
            services: HashMap::new(),
            config,
            discovery_cache: HashMap::new(),
            cache_ttl: Duration::from_secs(60),
        }
    }

    /// Register a new service instance
    pub fn register_service(&mut self, instance: ServiceInstance) -> Result<(), String> {
        let service_name = &instance.service_name;

        // Validate service instance
        if instance.service_id.is_empty() || instance.endpoint.is_empty() {
            return Err("Invalid service instance: missing required fields".to_string());
        }

        // Check if service already exists
        let entry = self
            .services
            .entry(service_name.clone())
            .or_insert_with(|| ServiceRegistryEntry {
                instances: Vec::new(),
                total_instances: 0,
                healthy_instances: 0,
                last_updated: Instant::now(),
            });

        // Check for duplicate service ID
        if entry
            .instances
            .iter()
            .any(|i| i.service_id == instance.service_id)
        {
            return Err(format!(
                "Service ID '{}' already registered",
                instance.service_id
            ));
        }

        // Add new instance
        entry.instances.push(instance);
        entry.total_instances = entry.instances.len();
        entry.healthy_instances = entry.instances.iter().filter(|i| i.is_healthy).count();
        entry.last_updated = Instant::now();

        // Invalidate cache for this service
        self.discovery_cache.remove(service_name);

        info!(
            "Registered service instance: {} (Total: {}, Healthy: {})",
            service_name, entry.total_instances, entry.healthy_instances
        );

        Ok(())
    }

    /// Unregister a service instance
    pub fn unregister_service(
        &mut self,
        service_name: &str,
        service_id: &str,
    ) -> Result<(), String> {
        let entry = self
            .services
            .get_mut(service_name)
            .ok_or_else(|| format!("Service '{}' not found", service_name))?;

        let before_count = entry.instances.len();
        entry
            .instances
            .retain(|instance| instance.service_id != service_id);

        if entry.instances.len() == before_count {
            return Err(format!(
                "Service instance '{}' not found for service '{}'",
                service_id, service_name
            ));
        }

        entry.total_instances = entry.instances.len();
        entry.healthy_instances = entry.instances.iter().filter(|i| i.is_healthy).count();
        entry.last_updated = Instant::now();

        // Remove service if no instances remain
        if entry.instances.is_empty() {
            self.services.remove(service_name);
        }

        // Invalidate cache
        self.discovery_cache.remove(service_name);

        info!(
            "Unregistered service instance: {} (Remaining: {})",
            service_id, entry.total_instances
        );

        Ok(())
    }

    /// Discover healthy service instances
    pub fn discover_services(
        &mut self,
        service_name: &str,
    ) -> Result<Vec<ServiceInstance>, String> {
        // Check cache first
        if let Some((cached_instances, cached_time)) = self.discovery_cache.get(service_name) {
            if cached_time.elapsed() < self.cache_ttl {
                let instances: Vec<ServiceInstance> = cached_instances
                    .iter()
                    .filter_map(|id| self.find_instance_by_id(service_name, id))
                    .collect();
                return Ok(instances);
            }
        }

        let entry = self
            .services
            .get(service_name)
            .ok_or_else(|| format!("Service '{}' not found", service_name))?;

        // Filter healthy instances
        let healthy_instances: Vec<ServiceInstance> = entry
            .instances
            .iter()
            .filter(|instance| instance.is_healthy)
            .cloned()
            .collect();

        if healthy_instances.is_empty() {
            return Err(format!(
                "No healthy instances found for service '{}'",
                service_name
            ));
        }

        // Apply load balancing
        let balanced_instances = self.apply_load_balancing(&healthy_instances);

        // Cache results
        let instance_ids: Vec<String> = balanced_instances
            .iter()
            .map(|i| i.service_id.clone())
            .collect();
        self.discovery_cache
            .insert(service_name.to_string(), (instance_ids, Instant::now()));

        Ok(balanced_instances)
    }

    /// Find instance by ID
    fn find_instance_by_id(&self, service_name: &str, service_id: &str) -> Option<ServiceInstance> {
        self.services.get(service_name).and_then(|entry| {
            entry
                .instances
                .iter()
                .find(|instance| instance.service_id == service_id)
                .cloned()
        })
    }

    /// Apply load balancing strategy
    fn apply_load_balancing(&self, instances: &[ServiceInstance]) -> Vec<ServiceInstance> {
        if instances.is_empty() {
            return Vec::new();
        }

        match self.config.load_balancing_strategy {
            LoadBalancingStrategy::RoundRobin => {
                // Simple round-robin - return all instances for now
                instances.to_vec()
            }
            LoadBalancingStrategy::LeastConnections => {
                // Sort by load factor (ascending)
                let mut sorted = instances.to_vec();
                sorted.sort_by(|a, b| {
                    a.load_factor
                        .partial_cmp(&b.load_factor)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                sorted
            }
            LoadBalancingStrategy::WeightedRoundRobin => {
                // Weight instances based on load factor
                instances.to_vec() // Simplified implementation
            }
            LoadBalancingStrategy::Random => {
                // Return all instances (random selection happens at call site)
                instances.to_vec()
            }
        }
    }

    /// Update service health status
    pub fn update_service_health(
        &mut self,
        service_name: &str,
        service_id: &str,
        is_healthy: bool,
    ) -> Result<(), String> {
        let entry = self
            .services
            .get_mut(service_name)
            .ok_or_else(|| format!("Service '{}' not found", service_name))?;

        let instance = entry
            .instances
            .iter_mut()
            .find(|i| i.service_id == service_id)
            .ok_or_else(|| format!("Service instance '{}' not found", service_id))?;

        instance.is_healthy = is_healthy;
        instance.last_health_check = Instant::now();

        entry.healthy_instances = entry.instances.iter().filter(|i| i.is_healthy).count();
        entry.last_updated = Instant::now();

        // Invalidate cache
        self.discovery_cache.remove(service_name);

        info!(
            "Updated service health: {} -> {} (Healthy: {})",
            service_id, is_healthy, entry.healthy_instances
        );

        Ok(())
    }

    /// Get all registered services status
    pub fn get_all_services_status(&self) -> crate::custom_serde_json::Value {
        let mut services_status = serde_json::Map::new();

        for (service_name, entry) in &self.services {
            let service_info = crate::json!({
                "service_name": service_name,
                "total_instances": entry.total_instances,
                "healthy_instances": entry.healthy_instances,
                "unhealthy_instances": entry.total_instances - entry.healthy_instances,
                "availability": if entry.total_instances > 0 {
                    entry.healthy_instances as f64 / entry.total_instances as f64
                } else {
                    0.0
                },
                "last_updated": entry.last_updated.elapsed().as_secs(),
                "instances": entry.instances.iter().map(|instance| {
                    crate::json!({
                        "service_id": instance.service_id,
                        "endpoint": instance.endpoint,
                        "is_healthy": instance.is_healthy,
                        "last_health_check": instance.last_health_check.elapsed().as_secs(),
                        "load_factor": instance.load_factor,
                    })
                }).collect::<Vec<_>>()
            });

            services_status.insert(service_name.clone(), service_info);
        }

        crate::custom_serde_json::Value::Object(services_status)
    }

    /// Perform health checks on all services
    pub async fn perform_health_checks(&mut self) {
        info!(
            "Starting health checks for {} services",
            self.services.len()
        );

        let mut unhealthy_services = Vec::new();

        for (service_name, entry) in &mut self.services {
            for instance in &mut entry.instances {
                let is_healthy = self.check_service_health(instance).await;

                if !is_healthy && instance.is_healthy {
                    unhealthy_services.push((service_name.clone(), instance.service_id.clone()));
                }

                instance.is_healthy = is_healthy;
                instance.last_health_check = Instant::now();
            }

            entry.healthy_instances = entry.instances.iter().filter(|i| i.is_healthy).count();
            entry.last_updated = Instant::now();
        }

        // Report unhealthy services
        for (service_name, service_id) in unhealthy_services {
            warn!("Service {}:{} is unhealthy", service_name, service_id);
        }

        info!(
            "Health check completed. {} services checked",
            self.services.len()
        );
    }

    /// Check individual service health
    async fn check_service_health(&self, instance: &ServiceInstance) -> bool {
        // Simplified health check - in real implementation, this would make HTTP request
        // to instance.health_check_url

        // For now, simulate health check based on load factor
        let load_threshold = 0.9;

        if instance.load_factor > load_threshold {
            return false;
        }

        // Simulate health variations based on current time
        let current_second = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        (current_second % 10) < 9 // 90% chance of being healthy
    }

    /// Clean up unhealthy services
    pub async fn cleanup_unhealthy_services(&mut self) {
        let mut services_to_remove = Vec::new();

        for (service_name, entry) in &mut self.services {
            let unhealthy_count = entry.instances.iter().filter(|i| !i.is_healthy).count();

            // Remove services with no healthy instances for extended period
            if entry.healthy_instances == 0 && entry.total_instances > 0 {
                let oldest_unhealthy = entry
                    .instances
                    .iter()
                    .filter(|i| !i.is_healthy)
                    .map(|i| i.last_health_check)
                    .min();

                if let Some(oldest) = oldest_unhealthy {
                    if oldest.elapsed() > Duration::from_secs(300) {
                        // 5 minutes
                        services_to_remove.push(service_name.clone());
                    }
                }
            }
        }

        for service_name in services_to_remove {
            let removed_count = self
                .services
                .remove(&service_name)
                .map(|entry| entry.total_instances)
                .unwrap_or(0);

            warn!(
                "Removed unhealthy service '{}' with {} instances",
                service_name, removed_count
            );

            // Invalidate cache
            self.discovery_cache.remove(&service_name);
        }
    }

    /// Get service statistics
    pub fn get_service_statistics(&self) -> crate::custom_serde_json::Value {
        let total_services = self.services.len();
        let total_instances: usize = self
            .services
            .values()
            .map(|entry| entry.total_instances)
            .sum();
        let total_healthy: usize = self
            .services
            .values()
            .map(|entry| entry.healthy_instances)
            .sum();

        let availability = if total_instances > 0 {
            total_healthy as f64 / total_instances as f64
        } else {
            0.0
        };

        crate::json!({
            "total_services": total_services,
            "total_instances": total_instances,
            "total_healthy_instances": total_healthy,
            "overall_availability": availability,
            "cache_size": self.discovery_cache.len(),
            "services": self.get_all_services_status()
        })
    }

    /// Clear service registry
    pub fn clear(&mut self) {
        self.services.clear();
        self.discovery_cache.clear();
        info!("Service registry cleared");
    }
}

impl Default for ServiceRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_registration() {
        let mut registry = ServiceRegistry::new();

        let instance = ServiceInstance {
            service_id: "test_service_1".to_string(),
            service_name: "test_service".to_string(),
            service_type: "ai_service".to_string(),
            endpoint: "http://localhost:8080".to_string(),
            health_check_url: "http://localhost:8080/health".to_string(),
            is_healthy: true,
            last_health_check: Instant::now(),
            registration_time: Instant::now(),
            metadata: HashMap::new(),
            load_factor: 0.5,
        };

        let result = registry.register_service(instance);
        assert!(result.is_ok());

        let services = registry.discover_services("test_service");
        assert!(services.is_ok());
        assert_eq!(services.unwrap().len(), 1);
    }

    #[test]
    fn test_service_unregistration() {
        let mut registry = ServiceRegistry::new();

        let instance = ServiceInstance {
            service_id: "test_service_1".to_string(),
            service_name: "test_service".to_string(),
            service_type: "ai_service".to_string(),
            endpoint: "http://localhost:8080".to_string(),
            health_check_url: "http://localhost:8080/health".to_string(),
            is_healthy: true,
            last_health_check: Instant::now(),
            registration_time: Instant::now(),
            metadata: HashMap::new(),
            load_factor: 0.5,
        };

        registry.register_service(instance).unwrap();

        let result = registry.unregister_service("test_service", "test_service_1");
        assert!(result.is_ok());

        let services = registry.discover_services("test_service");
        assert!(services.is_err());
    }

    #[test]
    fn test_health_update() {
        let mut registry = ServiceRegistry::new();

        let instance = ServiceInstance {
            service_id: "test_service_1".to_string(),
            service_name: "test_service".to_string(),
            service_type: "ai_service".to_string(),
            endpoint: "http://localhost:8080".to_string(),
            health_check_url: "http://localhost:8080/health".to_string(),
            is_healthy: true,
            last_health_check: Instant::now(),
            registration_time: Instant::now(),
            metadata: HashMap::new(),
            load_factor: 0.5,
        };

        registry.register_service(instance).unwrap();

        let result = registry.update_service_health("test_service", "test_service_1", false);
        assert!(result.is_ok());

        let services = registry.discover_services("test_service");
        assert!(services.is_err()); // No healthy services
    }

    #[test]
    fn test_service_statistics() {
        let mut registry = ServiceRegistry::new();

        let instance = ServiceInstance {
            service_id: "test_service_1".to_string(),
            service_name: "test_service".to_string(),
            service_type: "ai_service".to_string(),
            endpoint: "http://localhost:8080".to_string(),
            health_check_url: "http://localhost:8080/health".to_string(),
            is_healthy: true,
            last_health_check: Instant::now(),
            registration_time: Instant::now(),
            metadata: HashMap::new(),
            load_factor: 0.5,
        };

        registry.register_service(instance).unwrap();

        let stats = registry.get_service_statistics();
        assert_eq!(stats["total_services"], 1);
        assert_eq!(stats["total_instances"], 1);
        assert_eq!(stats["total_healthy_instances"], 1);
        assert_eq!(stats["overall_availability"], 1.0);
    }
}
