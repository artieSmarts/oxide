//! Task Orchestration System
//! Manages complex multi-step tasks with dependency resolution and resource allocation

use crate::custom_futures::Future;
use crate::custom_serde::{Deserialize, Deserializer, Serialize, Serializer, Visitor};
use crate::custom_tokio::{
    sync::{Mutex, RwLock},
    task,
};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Task priority levels
#[derive(Clone, Debug)]
pub enum TaskPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Task execution status
#[derive(Clone, Debug)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Checkpoint for task progress serialization
#[derive(Clone, Debug)]
pub struct Checkpoint {
    pub task_id: String,
    pub completed_steps: Vec<String>,
    pub progress_percentage: f64,
    pub timestamp: std::time::Instant,
}

/// Task execution record for tracking
#[derive(Clone, Debug)]
pub struct TaskExecutionRecord {
    pub task_id: String,
    pub start_time: std::time::Instant,
    pub end_time: Option<std::time::Instant>,
    pub status: TaskStatus,
    pub retries: u32,
    pub error_message: Option<String>,
}

/// Resource requirements for tasks
#[derive(Clone, Debug)]
pub struct ResourceRequirements {
    pub cpu_cores: u32,
    pub memory_mb: u64,
    pub disk_space_mb: u64,
    pub network_bandwidth_mbps: u32,
    pub timeout_seconds: u64,
}

/// Task definition
#[derive(Clone, Debug)]
pub struct TaskDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub priority: TaskPriority,
    pub dependencies: Vec<String>, // Task IDs this task depends on
    pub resource_requirements: ResourceRequirements,
    pub max_retries: u32,
    pub timeout_duration: Duration,
}

/// Task instance with execution state
#[derive(Clone, Debug)]
pub struct TaskInstance {
    pub definition: TaskDefinition,
    pub status: TaskStatus,
    pub start_time: Option<Instant>,
    pub end_time: Option<Instant>,
    pub retry_count: u32,
    pub allocated_resources: Option<ResourceRequirements>,
    pub progress: f64, // 0.0 to 1.0
    pub error_message: Option<String>,
}

/// Task execution result
#[derive(Clone, Debug)]
pub enum TaskResult {
    Success(String),
    Failure(String),
    Cancelled,
}

/// Resource allocation manager
pub struct ResourceManager {
    pub available_cpu_cores: u32,
    pub available_memory_mb: u64,
    pub available_disk_space_mb: u64,
    pub available_network_mbps: u32,
    pub allocated_tasks: HashMap<String, ResourceRequirements>,
}

impl ResourceManager {
    pub fn new(total_cpu: u32, total_memory: u64, total_disk: u64, total_network: u32) -> Self {
        ResourceManager {
            available_cpu_cores: total_cpu,
            available_memory_mb: total_memory,
            available_disk_space_mb: total_disk,
            available_network_mbps: total_network,
            allocated_tasks: HashMap::new(),
        }
    }

    pub fn can_allocate(&self, requirements: &ResourceRequirements) -> bool {
        self.available_cpu_cores >= requirements.cpu_cores
            && self.available_memory_mb >= requirements.memory_mb
            && self.available_disk_space_mb >= requirements.disk_space_mb
            && self.available_network_mbps >= requirements.network_bandwidth_mbps
    }

    pub fn allocate(
        &mut self,
        task_id: &str,
        requirements: ResourceRequirements,
    ) -> Result<(), String> {
        if !self.can_allocate(&requirements) {
            return Err("Insufficient resources available".to_string());
        }

        self.available_cpu_cores -= requirements.cpu_cores;
        self.available_memory_mb -= requirements.memory_mb;
        self.available_disk_space_mb -= requirements.disk_space_mb;
        self.available_network_mbps -= requirements.network_bandwidth_mbps;

        self.allocated_tasks
            .insert(task_id.to_string(), requirements);
        Ok(())
    }

    pub fn deallocate(&mut self, task_id: &str) {
        if let Some(requirements) = self.allocated_tasks.remove(task_id) {
            self.available_cpu_cores += requirements.cpu_cores;
            self.available_memory_mb += requirements.memory_mb;
            self.available_disk_space_mb += requirements.disk_space_mb;
            self.available_network_mbps += requirements.network_bandwidth_mbps;
        }
    }
}

/// Task dependency resolver
pub struct DependencyResolver {
    pub task_graph: HashMap<String, Vec<String>>, // task_id -> dependencies
    pub reverse_graph: HashMap<String, Vec<String>>, // task_id -> tasks that depend on it
}

impl DependencyResolver {
    pub fn new() -> Self {
        DependencyResolver {
            task_graph: HashMap::new(),
            reverse_graph: HashMap::new(),
        }
    }

    pub fn add_task(&mut self, task_id: &str, dependencies: &[String]) {
        self.task_graph
            .insert(task_id.to_string(), dependencies.to_vec());

        for dep in dependencies {
            self.reverse_graph
                .entry(dep.clone())
                .or_insert(Vec::new())
                .push(task_id.to_string());
        }
    }

    pub fn get_execution_order(&self, tasks: &[String]) -> Result<Vec<String>, String> {
        let mut order = Vec::new();
        let mut visited = HashSet::new();
        let mut visiting = HashSet::new();

        fn visit(
            task_id: &str,
            graph: &HashMap<String, Vec<String>>,
            order: &mut Vec<String>,
            visited: &mut HashSet<String>,
            visiting: &mut HashSet<String>,
        ) -> Result<(), String> {
            if visited.contains(task_id) {
                return Ok(());
            }

            if visiting.contains(task_id) {
                return Err(format!(
                    "Circular dependency detected involving task {}",
                    task_id
                ));
            }

            visiting.insert(task_id.to_string());

            if let Some(deps) = graph.get(task_id) {
                for dep in deps {
                    visit(dep, graph, order, visited, visiting)?;
                }
            }

            visiting.remove(task_id);
            visited.insert(task_id.to_string());
            order.push(task_id.to_string());
            Ok(())
        }

        for task_id in tasks {
            visit(
                task_id,
                &self.task_graph,
                &mut order,
                &mut visited,
                &mut visiting,
            )?;
        }

        Ok(order)
    }
}

/// Main task orchestrator
pub struct TaskOrchestrator {
    pub tasks: HashMap<String, TaskInstance>,
    pub resource_manager: Arc<Mutex<ResourceManager>>,
    pub dependency_resolver: DependencyResolver,
    pub execution_queue: VecDeque<String>,
    pub running_tasks: HashSet<String>,
    pub completed_tasks: HashSet<String>,
    pub failed_tasks: HashSet<String>,
    pub execution_history: Vec<TaskExecutionRecord>,
}

impl TaskOrchestrator {
    pub fn new(resource_manager: ResourceManager) -> Self {
        TaskOrchestrator {
            tasks: HashMap::new(),
            resource_manager: Arc::new(Mutex::new(resource_manager)),
            dependency_resolver: DependencyResolver::new(),
            execution_queue: VecDeque::new(),
            running_tasks: HashSet::new(),
            completed_tasks: HashSet::new(),
            failed_tasks: HashSet::new(),
            execution_history: Vec::new(),
        }
    }

    pub fn submit_task(&mut self, definition: TaskDefinition) -> Result<String, String> {
        let task_id = definition.id.clone();

        // Check for circular dependencies
        if definition.dependencies.contains(&task_id) {
            return Err("Task cannot depend on itself".to_string());
        }

        let instance = TaskInstance {
            definition: definition.clone(),
            status: TaskStatus::Pending,
            start_time: None,
            end_time: None,
            retry_count: 0,
            allocated_resources: None,
            progress: 0.0,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), instance);
        self.dependency_resolver
            .add_task(&task_id, &definition.dependencies);

        // Add to execution queue if no dependencies
        if definition.dependencies.is_empty() {
            self.execution_queue.push_back(task_id.clone());
        }

        Ok(task_id)
    }

    pub fn execute_next_task(&mut self) -> Option<String> {
        while let Some(task_id) = self.execution_queue.pop_front() {
            if let Some(task) = self.tasks.get_mut(&task_id) {
                if task.status == TaskStatus::Pending {
                    // Try to allocate resources
                    let mut resource_manager = self.resource_manager.try_lock().unwrap();
                    if resource_manager.can_allocate(&task.definition.resource_requirements) {
                        if let Err(_) = resource_manager
                            .allocate(&task_id, task.definition.resource_requirements.clone())
                        {
                            // Put back in queue for later retry
                            self.execution_queue.push_back(task_id);
                            continue;
                        }

                        task.status = TaskStatus::Running;
                        task.start_time = Some(Instant::now());
                        task.allocated_resources =
                            Some(task.definition.resource_requirements.clone());
                        self.running_tasks.insert(task_id.clone());

                        return Some(task_id);
                    } else {
                        // Not enough resources, put back in queue
                        self.execution_queue.push_back(task_id);
                        break; // Don't process more tasks if resources are tight
                    }
                }
            }
        }
        None
    }

    pub fn complete_task(&mut self, task_id: &str, result: TaskResult) {
        if let Some(task) = self.tasks.get_mut(task_id) {
            task.end_time = Some(Instant::now());

            match result {
                TaskResult::Success(_) => {
                    task.status = TaskStatus::Completed;
                    task.progress = 1.0;
                    self.running_tasks.remove(task_id);
                    self.completed_tasks.insert(task_id.to_string());

                    // Release resources with scoped borrow
                    {
                        let mut resource_manager = self.resource_manager.try_lock().unwrap();
                        resource_manager.deallocate(task_id);
                    }

                    // Queue dependent tasks
                    self.queue_dependent_tasks(task_id);
                }
                TaskResult::Failure(error) => {
                    task.status = TaskStatus::Failed;
                    task.error_message = Some(error);
                    self.running_tasks.remove(task_id);
                    self.failed_tasks.insert(task_id.to_string());

                    // Release resources
                    let mut resource_manager = self.resource_manager.try_lock().unwrap();
                    resource_manager.deallocate(task_id);

                    // Handle retry logic
                    if task.retry_count < task.definition.max_retries {
                        task.retry_count += 1;
                        task.status = TaskStatus::Pending;
                        task.start_time = None;
                        task.end_time = None;
                        self.execution_queue.push_back(task_id.to_string());
                    }
                }
                TaskResult::Cancelled => {
                    task.status = TaskStatus::Cancelled;
                    self.running_tasks.remove(task_id);

                    // Release resources
                    let mut resource_manager = self.resource_manager.try_lock().unwrap();
                    resource_manager.deallocate(task_id);
                }
            }
        }
    }

    fn queue_dependent_tasks(&mut self, completed_task_id: &str) {
        if let Some(dependent_tasks) = self
            .dependency_resolver
            .reverse_graph
            .get(completed_task_id)
        {
            for dep_task_id in dependent_tasks {
                if let Some(dep_task) = self.tasks.get(dep_task_id) {
                    // Check if all dependencies are completed
                    let all_deps_completed =
                        dep_task.definition.dependencies.iter().all(|dep_id| {
                            self.tasks
                                .get(dep_id)
                                .map(|t| t.status == TaskStatus::Completed)
                                .unwrap_or(false)
                        });

                    if all_deps_completed && dep_task.status == TaskStatus::Pending {
                        self.execution_queue.push_back(dep_task_id.clone());
                    }
                }
            }
        }
    }

    pub fn get_task_status(&self, task_id: &str) -> Option<&TaskInstance> {
        self.tasks.get(task_id)
    }

    pub fn cancel_task(&mut self, task_id: &str) -> Result<(), String> {
        if let Some(task) = self.tasks.get_mut(task_id) {
            if task.status == TaskStatus::Running || task.status == TaskStatus::Pending {
                task.status = TaskStatus::Cancelled;
                self.running_tasks.remove(task_id);

                // Release resources if allocated
                let mut resource_manager = self.resource_manager.try_lock().unwrap();
                resource_manager.deallocate(task_id);

                Ok(())
            } else {
                Err(format!("Cannot cancel task in status {:?}", task.status))
            }
        } else {
            Err("Task not found".to_string())
        }
    }

    pub fn get_system_status(&self) -> HashMap<String, u32> {
        let mut status = HashMap::new();
        status.insert(
            "pending".to_string(),
            (self
                .tasks
                .values()
                .filter(|t| t.status == TaskStatus::Pending)
                .count()) as u32,
        );
        status.insert("running".to_string(), self.running_tasks.len() as u32);
        status.insert("completed".to_string(), self.completed_tasks.len() as u32);
        status.insert("failed".to_string(), self.failed_tasks.len() as u32);
        status
    }

    pub fn record_execution(&mut self, record: TaskExecutionRecord) -> Result<(), String> {
        self.execution_history.push(record);
        Ok(())
    }

    pub fn shutdown(&mut self) -> Result<(), String> {
        // Cancel all running tasks
        let running_tasks: Vec<String> = self.running_tasks.iter().cloned().collect();
        for task_id in running_tasks {
            self.cancel_task(&task_id)?;
        }
        Ok(())
    }
}
