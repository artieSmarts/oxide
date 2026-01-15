//! Oxide Component System - Dependency Resolver
//! 
//! This module handles dependency resolution and component initialization ordering.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::core::types::*;
use crate::error::{OxideError, OxideResult};

/// Dependency resolution result
#[derive(Debug, Clone)]
pub struct ResolutionResult {
    /// Components in initialization order
    pub initialization_order: Vec<ComponentId>,
    /// Components that can be initialized in parallel
    pub parallel_groups: Vec<Vec<ComponentId>>,
    /// Missing dependencies
    pub missing_dependencies: HashMap<ComponentId, Vec<String>>,
    /// Circular dependencies found
    pub circular_dependencies: Vec<Vec<ComponentId>>,
}

/// Dependency resolver for component initialization
#[derive(Debug)]
pub struct DependencyResolver {
    /// Registry reference for dependency lookups
    registry: Arc<dyn ComponentRegistryExt>,
}

impl DependencyResolver {
    /// Create a new dependency resolver
    pub fn new(registry: Arc<dyn ComponentRegistryExt>) -> Self {
        Self { registry }
    }
    
    /// Resolve component dependencies and determine initialization order
    pub async fn resolve(&self, component_ids: &[ComponentId]) -> OxideResult<ResolutionResult> {
        let mut initialization_order = Vec::new();
        let mut parallel_groups = Vec::new();
        let mut missing_dependencies = HashMap::new();
        let mut circular_dependencies = Vec::new();
        
        // Build dependency graph
        let dependency_graph = self.build_dependency_graph(component_ids).await?;
        
        // Check for missing dependencies
        self.find_missing_dependencies(&dependency_graph, &mut missing_dependencies);
        
        // Detect circular dependencies
        self.detect_circular_dependencies(&dependency_graph, &mut circular_dependencies);
        
        // If there are missing dependencies or circular dependencies, return early
        if !missing_dependencies.is_empty() || !circular_dependencies.is_empty() {
            return Ok(ResolutionResult {
                initialization_order,
                parallel_groups,
                missing_dependencies,
                circular_dependencies,
            });
        }
        
        // Perform topological sort to determine initialization order
        initialization_order = self.topological_sort(&dependency_graph)?;
        
        // Group components that can be initialized in parallel
        parallel_groups = self.group_parallel_components(&dependency_graph, &initialization_order);
        
        Ok(ResolutionResult {
            initialization_order,
            parallel_groups,
            missing_dependencies,
            circular_dependencies,
        })
    }
    
    /// Build dependency graph for given components
    async fn build_dependency_graph(&self, component_ids: &[ComponentId]) -> OxideResult<HashMap<ComponentId, Vec<ComponentId>>> {
        let mut graph = HashMap::new();
        
        for component_id in component_ids {
            let dependencies = self.registry.get_component(component_id).await?
                .metadata()
                .capabilities
                .requires
                .keys()
                .cloned()
                .collect::<Vec<_>>();
            
            let mut resolved_deps = Vec::new();
            
            for capability in dependencies {
                // Find components that provide this capability
                let providers = self.registry.find_by_capability(&capability).await?;
                for provider in providers {
                    let provider_id = provider.id().clone();
                    if !component_ids.contains(&provider_id) && provider_id != *component_id {
                        resolved_deps.push(provider_id);
                    }
                }
            }
            
            graph.insert(component_id.clone(), resolved_deps);
        }
        
        Ok(graph)
    }
    
    /// Find missing dependencies
    fn find_missing_dependencies(&self, graph: &HashMap<ComponentId, Vec<ComponentId>>, missing: &mut HashMap<ComponentId, Vec<String>>) {
        for (component_id, dependencies) in graph {
            let mut component_missing = Vec::new();
            
            for dep_id in dependencies {
                if !graph.contains_key(dep_id) {
                    component_missing.push(dep_id.as_str().to_string());
                }
            }
            
            if !component_missing.is_empty() {
                missing.insert(component_id.clone(), component_missing);
            }
        }
    }
    
    /// Detect circular dependencies using DFS
    fn detect_circular_dependencies(&self, graph: &HashMap<ComponentId, Vec<ComponentId>>, circular: &mut Vec<Vec<ComponentId>>) {
        let mut visited = HashSet::new();
        let mut recursion_stack = HashSet::new();
        
        for component_id in graph.keys() {
            if !visited.contains(component_id) {
                let mut path = Vec::new();
                self.dfs_circular(component_id, graph, &mut visited, &mut recursion_stack, &mut path, circular);
            }
        }
    }
    
    fn dfs_circular(
        &self,
        node: &ComponentId,
        graph: &HashMap<ComponentId, Vec<ComponentId>>,
        visited: &mut HashSet<ComponentId>,
        recursion_stack: &mut HashSet<ComponentId>,
        path: &mut Vec<ComponentId>,
        circular: &mut Vec<Vec<ComponentId>>,
    ) {
        visited.insert(node.clone());
        recursion_stack.insert(node.clone());
        path.push(node.clone());
        
        if let Some(dependencies) = graph.get(node) {
            for dep in dependencies {
                if !visited.contains(dep) {
                    self.dfs_circular(dep, graph, visited, recursion_stack, path, circular);
                } else if recursion_stack.contains(dep) {
                    // Found a cycle
                    if let Some(cycle_start) = path.iter().position(|id| id == dep) {
                        let cycle = path[cycle_start..].to_vec();
                        circular.push(cycle);
                    }
                }
            }
        }
        
        recursion_stack.remove(node);
        path.pop();
    }
    
    /// Perform topological sort to determine initialization order
    fn topological_sort(&self, graph: &HashMap<ComponentId, Vec<ComponentId>>) -> OxideResult<Vec<ComponentId>> {
        let mut in_degree = HashMap::new();
        let mut result = Vec::new();
        
        // Calculate in-degrees
        for (node, dependencies) in graph {
            in_degree.entry(node.clone()).or_insert(0);
            for dep in dependencies {
                *in_degree.entry(dep.clone()).or_insert(0) += 1;
            }
        }
        
        // Find nodes with no incoming edges
        let mut queue: VecDeque<&ComponentId> = in_degree
            .iter()
            .filter(|(_, &degree)| degree == 0)
            .map(|(node, _)| node)
            .collect();
        
        // Process nodes
        while let Some(node) = queue.pop_front() {
            result.push(node.clone());
            
            if let Some(dependencies) = graph.get(node) {
                for dep in dependencies {
                    if let Some(degree) = in_degree.get_mut(dep) {
                        *degree -= 1;
                        if *degree == 0 {
                            queue.push_back(dep);
                        }
                    }
                }
            }
        }
        
        // Check if we processed all nodes (no cycles)
        if result.len() != graph.len() {
            return Err(OxideError::DependencyResolution {
                component_id: "unknown".to_string(),
                message: "Circular dependency detected".to_string(),
            });
        }
        
        Ok(result)
    }
    
    /// Group components that can be initialized in parallel
    fn group_parallel_components(&self, graph: &HashMap<ComponentId, Vec<ComponentId>>, order: &[ComponentId]) -> Vec<Vec<ComponentId>> {
        let mut groups = Vec::new();
        let mut current_group = Vec::new();
        let mut processed = HashSet::new();
        
        for component_id in order {
            if processed.contains(component_id) {
                continue;
            }
            
            // Check if this component depends on any component in current group
            let has_deps_in_current_group = if let Some(deps) = graph.get(component_id) {
                deps.iter().any(|dep| current_group.contains(dep))
            } else {
                false
            };
            
            if has_deps_in_current_group && !current_group.is_empty() {
                // Start new group
                if !current_group.is_empty() {
                    groups.push(current_group);
                }
                current_group = vec![component_id.clone()];
            } else {
                // Add to current group
                current_group.push(component_id.clone());
            }
            
            processed.insert(component_id.clone());
        }
        
        if !current_group.is_empty() {
            groups.push(current_group);
        }
        
        groups
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::component::TestComponent;
    use crate::registry::ComponentRegistry;
    
    struct MockRegistry {
        registry: ComponentRegistry,
    }
    
    #[async_trait::async_trait]
    impl ComponentRegistryExt for MockRegistry {
        async fn get_component(&self, id: &ComponentId) -> OxideResult<Arc<dyn crate::core::component::Component>> {
            self.registry.get(id).await
        }
        
        async fn find_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn crate::core::component::Component>>> {
            self.registry.find_by_capability(capability).await
        }
    }
    
    #[tokio::test]
    async fn test_simple_dependency_resolution() {
        let registry = ComponentRegistry::new();
        let resolver = DependencyResolver::new(Arc::new(MockRegistry { registry: registry.clone() }));
        
        // This is a simplified test - in reality we'd need to set up proper dependencies
        let components = vec![ComponentId::new("test-component")];
        let result = resolver.resolve(&components).await.unwrap();
        
        assert!(result.missing_dependencies.is_empty());
        assert!(result.circular_dependencies.is_empty());
    }
}