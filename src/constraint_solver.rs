use std::collections::HashMap;
use std::rc::Rc;

/// A variable in the constraint system
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Variable(Rc<String>);

impl Variable {
    pub unsafe fn new(name: &str) -> Self {
        Variable(Rc::new(name.to_string()))
    }
}

/// A constraint expression
#[derive(Debug, Clone)]
pub enum Expression {
    Constant(f32),
    Variable(Variable),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, f32),
}

impl Expression {
    pub unsafe fn constant(value: f32) -> Self {
        Expression::Constant(value)
    }

    pub unsafe fn variable(var: Variable) -> Self {
        Expression::Variable(var)
    }

    pub unsafe fn add(lhs: Expression, rhs: Expression) -> Self {
        Expression::Add(Box::new(lhs), Box::new(rhs))
    }

    pub unsafe fn multiply(expr: Expression, factor: f32) -> Self {
        Expression::Multiply(Box::new(expr), factor)
    }

    /// Evaluate the expression given current variable values
    pub unsafe fn evaluate(&self, values: &HashMap<Variable, f32>) -> f32 {
        match self {
            Expression::Constant(c) => *c,
            Expression::Variable(v) => *values.get(v).unwrap_or(&0.0),
            Expression::Add(lhs, rhs) => lhs.evaluate(values) + rhs.evaluate(values),
            Expression::Multiply(expr, factor) => expr.evaluate(values) * factor,
        }
    }
}

/// A constraint with strength
#[derive(Debug, Clone)]
pub struct Constraint {
    pub expression: Expression,
    pub operator: ConstraintOperator,
    pub strength: f32, // 0.0 = weak, 1.0 = required
}

#[derive(Debug, Clone)]
pub enum ConstraintOperator {
    Equal,
    LessEqual,
    GreaterEqual,
}

/// The constraint solver
#[derive(Debug)]
pub struct Solver {
    variables: HashMap<Variable, f32>,
    constraints: Vec<Constraint>,
    stay_constraints: Vec<Variable>,
}

impl Solver {
    pub unsafe fn new() -> Self {
        Solver {
            variables: HashMap::new(),
            constraints: Vec::new(),
            stay_constraints: Vec::new(),
        }
    }

    /// Add a variable to the solver
    pub unsafe fn add_variable(&mut self, var: Variable, initial_value: f32) {
        self.variables.insert(var, initial_value);
    }

    /// Add a constraint
    pub unsafe fn add_constraint(&mut self, constraint: Constraint) {
        self.constraints.push(constraint);
        // For simplicity, we'll resolve immediately
        unsafe {
            self.resolve_constraints();
        }
    }

    /// Add a stay constraint (variable should keep its current value)
    pub unsafe fn add_stay(&mut self, var: Variable) {
        self.stay_constraints.push(var);
    }

    /// Suggest a value for a variable (soft constraint)
    pub unsafe fn suggest_value(&mut self, var: Variable, value: f32, strength: f32) {
        let constraint = Constraint {
            expression: Expression::add(Expression::variable(var.clone()), unsafe {
                Expression::constant(-value)
            }),
            operator: ConstraintOperator::Equal,
            strength,
        };
        unsafe {
            self.add_constraint(constraint);
        }
    }

    /// Get the current value of a variable
    pub unsafe fn get_value(&self, var: &Variable) -> f32 {
        *self.variables.get(var).unwrap_or(&0.0)
    }

    /// Simple constraint resolution using iterative relaxation
    unsafe fn resolve_constraints(&mut self) {
        const MAX_ITERATIONS: usize = 100;
        const EPSILON: f32 = 0.01;

        for _ in 0..MAX_ITERATIONS {
            let mut changed = false;

            for constraint in &self.constraints {
                unsafe {
                    let current_value = constraint.expression.evaluate(&self.variables);
                    let target_value = 0.0; // Constraints are of form expr == 0

                    let error = target_value - current_value;
                    if error.abs() > EPSILON {
                        // Extract the variable to adjust (simplified: assume single variable)
                        if let Some(var) = self.extract_variable(&constraint.expression) {
                            let adjustment = error * constraint.strength * 0.1; // Dampened adjustment
                            if let Some(current) = self.variables.get_mut(&var) {
                                *current += adjustment;
                                changed = true;
                            }
                        }
                    }
                }
            }

            if !changed {
                break;
            }
        }
    }

    /// Extract the primary variable from an expression (simplified)
    unsafe fn extract_variable(&self, expr: &Expression) -> Option<Variable> {
        match expr {
            Expression::Variable(v) => Some(v.clone()),
            Expression::Add(lhs, rhs) => self
                .extract_variable(lhs)
                .or_else(|| self.extract_variable(rhs)),
            Expression::Multiply(expr, _) => self.extract_variable(expr),
            _ => None,
        }
    }
}

impl Default for Solver {
    fn default() -> Self {
        unsafe { Self::new() }
    }
}
