//! Core types for formal verification in Oxide Security
//! 
//! This module defines the fundamental data structures used across
//! the formal verification system including states, formulas, and errors.

use std::collections::{BTreeSet, BTreeMap, HashMap};
use std::fmt;

/// Core error type for formal verification operations
#[derive(Debug, Clone)]
pub enum VerificationError {
    /// Unsupported formula type
    UnsupportedFormula,
    /// Invalid state evaluation
    InvalidStateEvaluation,
    /// Model too large for verification
    ModelTooLarge,
    /// Verification timeout
    Timeout,
    /// General system error with message
    SystemError(String),
    /// Academic implementation limitation
    AcademicImplementation,
}

impl fmt::Display for VerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VerificationError::UnsupportedFormula => write!(f, "Unsupported formula type"),
            VerificationError::InvalidStateEvaluation => write!(f, "Invalid state evaluation"),
            VerificationError::ModelTooLarge => write!(f, "Model too large for verification"),
            VerificationError::Timeout => write!(f, "Verification timeout"),
            VerificationError::SystemError(msg) => write!(f, "System error: {}", msg),
            VerificationError::AcademicImplementation => write!(f, "Research-grade implementation active"),
        }
    }
}

impl std::error::Error for VerificationError {}

/// Value types for system variables
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Boolean(bool),
    Integer(i64),
    String(String),
    Enum(String),
}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
            (Value::Integer(a), Value::Integer(b)) => a.cmp(b),
            (Value::String(a), Value::String(b)) => a.cmp(b),
            (Value::Enum(a), Value::Enum(b)) => a.cmp(b),
            // Different variants are ordered by their discriminant
            (Value::Boolean(_), _) => std::cmp::Ordering::Less,
            (_, Value::Boolean(_)) => std::cmp::Ordering::Greater,
            (Value::Integer(_), _) => std::cmp::Ordering::Less,
            (_, Value::Integer(_)) => std::cmp::Ordering::Greater,
            (Value::String(_), _) => std::cmp::Ordering::Less,
            (_, Value::String(_)) => std::cmp::Ordering::Greater,
        }
    }
}

/// State representation for transition systems
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct State {
    pub id: usize,
    pub variables: BTreeMap<String, Value>,
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

/// Transition system for model checking
#[derive(Debug, Clone)]
pub struct TransitionSystem {
    /// Set of states
    pub states: BTreeSet<State>,
    /// Initial states
    pub initial_states: BTreeSet<State>,
    /// Transition relation as pairs (from_state, to_state)
    pub transitions: Vec<(State, State)>,
    /// State labels (atomic propositions)
    pub labels: HashMap<State, BTreeSet<String>>,
}

impl TransitionSystem {
    /// Create a new empty transition system
    pub fn new() -> Self {
        Self {
            states: BTreeSet::new(),
            initial_states: BTreeSet::new(),
            transitions: Vec::new(),
            labels: HashMap::new(),
        }
    }

    /// Add a state to the system
    pub fn add_state(&mut self, state: State) {
        self.states.insert(state);
    }

    /// Add a transition between states
    pub fn add_transition(&mut self, from: State, to: State) {
        self.transitions.push((from, to));
    }

    /// Get successors of a given state
    pub fn get_successors(&self, state: &State) -> Vec<State> {
        self.transitions.iter()
            .filter(|(from, _)| from == state)
            .map(|(_, to)| to.clone())
            .collect()
    }

    /// Check if state satisfies a label
    pub fn has_label(&self, state: &State, label: &str) -> bool {
        self.labels.get(state)
            .map(|labels| labels.contains(label))
            .unwrap_or(false)
    }
}

impl Default for TransitionSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Linear Temporal Logic (LTL) formula
#[Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd]
pub enum LTLFormula {
    /// Atomic proposition
    Atomic(String),
    /// Negation
    Not(Box<LTLFormula>),
    /// Conjunction
    And(Box<LTLFormula>, Box<LTLFormula>),
    /// Disjunction
    Or(Box<LTLFormula>, Box<LTLFormula>),
    /// Next operator (X)
    Next(Box<LTLFormula>),
    /// Globally operator (G)
    Globally(Box<LTLFormula>),
    /// Finally operator (F)
    Finally(Box<LTLFormula>),
    /// Until operator (U)
    Until(Box<LTLFormula>, Box<LTLFormula>),
}

impl LTLFormula {
    /// Create an atomic proposition
    pub fn atomic<S: Into<String>>(s: S) -> Self {
        LTLFormula::Atomic(s.into())
    }

    /// Create a negation
    pub fn not(f: LTLFormula) -> Self {
        LTLFormula::Not(Box::new(f))
    }

    /// Create a conjunction
    pub fn and(a: LTLFormula, b: LTLFormula) -> Self {
        LTLFormula::And(Box::new(a), Box::new(b))
    }

    /// Create a disjunction
    pub fn or(a: LTLFormula, b: LTLFormula) -> Self {
        LTLFormula::Or(Box::new(a), Box::new(b))
    }

    /// Get all atomic propositions in this formula
    pub fn get_atomics(&self) -> BTreeSet<String> {
        match self {
            LTLFormula::Atomic(s) => {
                let mut set = BTreeSet::new();
                set.insert(s.clone());
                set
            }
            LTLFormula::Not(f) => f.get_atomics(),
            LTLFormula::And(a, b) | LTLFormula::Or(a, b) => {
                let mut set = a.get_atomics();
                set.extend(b.get_atomics());
                set
            }
            LTLFormula::Next(f) | LTLFormula::Globally(f) | LTLFormula::Finally(f) => {
                f.get_atomics()
            }
            LTLFormula::Until(a, b) => {
                let mut set = a.get_atomics();
                set.extend(b.get_atomics());
                set
            }
        }
    }
}

/// Computation Tree Logic (CTL) formula
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CTLFormula {
    /// Atomic proposition
    Atomic(String),
    /// Negation
    Not(Box<CTLFormula>),
    /// Conjunction
    And(Box<CTLFormula>, Box<CTLFormula>),
    /// Disjunction
    Or(Box<CTLFormula>, Box<CTLFormula>),
    /// Exists Next
    ExistsNext(Box<CTLFormula>),
    /// Exists Eventually
    ExistsEventually(Box<CTLFormula>),
    /// Exists Until
    ExistsUntil(Box<CTLFormula>, Box<CTLFormula>),
    /// For All Next
    ForAllNext(Box<CTLFormula>),
    /// For All Eventually
    ForAllEventually(Box<CTLFormula>),
    /// For All Until
    ForAllUntil(Box<CTLFormula>, Box<CTLFormula>),
}

/// Verification result types
#[derive(Debug, Clone)]
pub enum VerificationResult {
    /// Verification passed
    Passed(Vec<String>),
    /// Verification failed
    Failed(Vec<String>),
    /// Verification result unknown
    Unknown,
}

/// Cryptographic protocol for security verification
#[derive(Debug, Clone)]
pub struct CryptoProtocol {
    pub name: String,
    pub operations: Vec<CryptoOperation>,
    pub security_parameters: HashMap<String, u32>,
}

#[derive(Debug, Clone)]
pub struct CryptoOperation {
    pub operation_type: String,
    pub parameters: HashMap<String, Vec<u8>>,
    pub security_properties: Vec<String>,
}

impl CryptoProtocol {
    pub fn new(name: String) -> Self {
        Self {
            name,
            operations: Vec::new(),
            security_parameters: HashMap::new(),
        }
    }

    pub fn challenge_size(&self) -> usize {
        256 // Default implementation
    }

    pub fn max_queries(&self) -> usize {
        1000000 // Default implementation
    }
}