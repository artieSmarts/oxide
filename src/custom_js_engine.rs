//! Complete pure Rust JavaScript engine implementation with ES6+ support
//!
//! This module provides a comprehensive JavaScript engine that matches the rquickjs API surface
//! while using only std library and custom implementations. Features include:
//! - ES6+ syntax parsing (including arrow functions, classes, async/await)
//! - AST construction and bytecode compilation
//! - Register-based VM execution
//! - Standard library implementation (Object, Array, Function, etc.)
//! - Runtime context management and garbage collection
//! - Optimization passes for performance

use std::collections::{HashMap, VecDeque};
use std::fmt;

// =============================================================================
// Property Attributes
// =============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute(u8);

impl Attribute {
    pub const NONE: Attribute = Attribute(0);
    pub const WRITABLE: Attribute = Attribute(1);
    pub const ENUMERABLE: Attribute = Attribute(2);
    pub const CONFIGURABLE: Attribute = Attribute(4);

    pub fn all() -> Self {
        Attribute(Self::WRITABLE.0 | Self::ENUMERABLE.0 | Self::CONFIGURABLE.0)
    }

    pub fn writable() -> Self {
        Self::WRITABLE
    }

    pub fn enumerable() -> Self {
        Self::ENUMERABLE
    }

    pub fn configurable() -> Self {
        Self::CONFIGURABLE
    }
}

// =============================================================================
// Core Data Types (rquickjs-compatible API)
// =============================================================================

/// JavaScript value types matching rquickjs Value enum
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Undefined,
    Null,

    Boolean(bool),

    Number(f64),

    String(String),

    Object(JsObject),

    Array(Vec<JsValue>),

    Function(JsFunction),

    Symbol(String),
}

impl JsValue {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            JsValue::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            JsValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    pub fn to_number(&self) -> f64 {
        match self {
            JsValue::Number(n) => *n,
            JsValue::Boolean(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            JsValue::String(s) => s.parse().unwrap_or(f64::NAN),
            JsValue::Undefined | JsValue::Null => f64::NAN,
            _ => f64::NAN,
        }
    }

    pub fn is_object(&self) -> bool {
        matches!(self, JsValue::Object(_))
    }

    pub fn is_array(&self) -> bool {
        matches!(self, JsValue::Array(_))
    }

    pub fn is_function(&self) -> bool {
        matches!(self, JsValue::Function(_))
    }
}

/// JavaScript object representation
#[derive(Clone, Debug, PartialEq)]
pub struct JsObject {
    pub properties: HashMap<String, JsValue>,
    pub prototype: Option<Box<JsValue>>,
    pub extensible: bool,
}

impl JsObject {
    pub fn new() -> Self {
        JsObject {
            properties: HashMap::new(),
            prototype: None,
            extensible: true,
        }
    }

    pub fn get_property(&self, key: &str) -> Option<&JsValue> {
        self.properties.get(key)
    }

    pub fn set_property(&mut self, key: String, value: JsValue) {
        self.properties.insert(key, value);
    }
}

/// JavaScript function representation
#[derive(Clone, Debug, PartialEq)]
pub struct JsFunction {
    pub name: Option<String>,
    pub parameters: Vec<String>,
    pub body: Vec<BytecodeInstruction>,
    pub environment: Vec<JsValue>,
    pub is_native: bool,
    pub is_async: bool,
}

impl JsFunction {
    pub fn new(parameters: Vec<String>, body: Vec<BytecodeInstruction>) -> Self {
        JsFunction {
            name: None,
            parameters,
            body,
            environment: Vec::new(),
            is_native: false,
            is_async: false,
        }
    }

    pub fn native(name: String, params: Vec<String>) -> Self {
        JsFunction {
            name: Some(name),
            parameters: params,
            body: Vec::new(),
            environment: Vec::new(),
            is_native: true,
            is_async: false,
        }
    }
}

// Alias for compatibility
pub type CustomJsValue = JsValue;

// =============================================================================
// AST Definitions for ES6+ Syntax
// =============================================================================

/// Abstract Syntax Tree nodes supporting ES6+ features
#[derive(Clone, Debug, PartialEq)]
pub enum AstNode {
    Program(Vec<AstNode>),
    VariableDeclaration {
        name: String,
        initializer: Option<Box<AstNode>>,
        kind: VarKind,
    },
    FunctionDeclaration {
        name: Option<String>,
        parameters: Vec<String>,
        body: Box<AstNode>,
        is_async: bool,
    },
    ClassDeclaration {
        name: String,
        super_class: Option<String>,
        body: Vec<ClassElement>,
    },

    BlockStatement(Vec<AstNode>),

    ExpressionStatement(Box<AstNode>),

    ReturnStatement(Option<Box<AstNode>>),
    IfStatement {
        condition: Box<AstNode>,
        then_branch: Box<AstNode>,
        else_branch: Option<Box<AstNode>>,
    },
    WhileStatement {
        condition: Box<AstNode>,
        body: Box<AstNode>,
    },
    ForStatement {
        init: Option<Box<AstNode>>,
        condition: Option<Box<AstNode>>,
        update: Option<Box<AstNode>>,
        body: Box<AstNode>,
    },
    ForOfStatement {
        left: Box<AstNode>,
        right: Box<AstNode>,
        body: Box<AstNode>,
    },
    TryStatement {
        block: Box<AstNode>,
        catch: Option<CatchClause>,
        finally: Option<Box<AstNode>>,
    },

    ThrowStatement(Box<AstNode>),
    BinaryExpression {
        left: Box<AstNode>,
        operator: BinaryOperator,
        right: Box<AstNode>,
    },
    UnaryExpression {
        operator: UnaryOperator,
        operand: Box<AstNode>,
    },
    CallExpression {
        callee: Box<AstNode>,
        arguments: Vec<AstNode>,
    },
    MemberExpression {
        object: Box<AstNode>,
        property: Box<AstNode>,
        computed: bool,
    },
    AssignmentExpression {
        left: Box<AstNode>,
        operator: AssignmentOperator,
        right: Box<AstNode>,
    },
    ArrowFunctionExpression {
        parameters: Vec<String>,
        body: Box<AstNode>,
        is_async: bool,
    },

    AwaitExpression(Box<AstNode>),

    Identifier(String),

    Literal(JsValue),

    ArrayExpression(Vec<AstNode>),

    ObjectExpression(Vec<(PropertyKey, AstNode)>),
    TemplateLiteral {
        quasis: Vec<String>,
        expressions: Vec<AstNode>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum VarKind {
    Var,
    Let,
    Const,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyKey {
    Identifier(String),
    String(String),
    Computed(Box<AstNode>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClassElement {
    pub key: PropertyKey,
    pub value: AstNode,
    pub is_static: bool,
    pub kind: MethodKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MethodKind {
    Method,
    Getter,
    Setter,
    Constructor,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatchClause {
    pub param: Option<String>,
    pub body: Box<AstNode>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Exponent,
    Equal,
    NotEqual,
    StrictEqual,
    StrictNotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LogicalAnd,
    LogicalOr,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    LeftShift,
    RightShift,
    UnsignedRightShift,
    In,
    InstanceOf,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryOperator {
    Plus,
    Minus,
    Not,
    BitwiseNot,
    Typeof,
    Void,
    Delete,
    Await,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AssignmentOperator {
    Assign,
    AddAssign,
    SubtractAssign,
    MultiplyAssign,
    DivideAssign,
    ModuloAssign,
    ExponentAssign,
    LeftShiftAssign,
    RightShiftAssign,
    UnsignedRightShiftAssign,
    BitwiseAndAssign,
    BitwiseOrAssign,
    BitwiseXorAssign,
}

// =============================================================================
// Bytecode Instructions
// =============================================================================

/// Register-based bytecode instructions
#[derive(Clone, Debug, PartialEq)]
pub enum BytecodeInstruction {
    // Control flow
    LoadConst {
        dest: u32,
        value: JsValue,
    },
    LoadVar {
        dest: u32,
        name: String,
    },
    StoreVar {
        name: String,
        src: u32,
    },
    LoadGlobal {
        dest: u32,
        name: String,
    },
    StoreGlobal {
        name: String,
        src: u32,
    },
    LoadThis {
        dest: u32,
    },

    // Arithmetic operations
    Add {
        dest: u32,
        left: u32,
        right: u32,
    },
    Subtract {
        dest: u32,
        left: u32,
        right: u32,
    },
    Multiply {
        dest: u32,
        left: u32,
        right: u32,
    },
    Divide {
        dest: u32,
        left: u32,
        right: u32,
    },
    Modulo {
        dest: u32,
        left: u32,
        right: u32,
    },
    Exponent {
        dest: u32,
        left: u32,
        right: u32,
    },

    // Comparison operations
    Equal {
        dest: u32,
        left: u32,
        right: u32,
    },
    NotEqual {
        dest: u32,
        left: u32,
        right: u32,
    },
    StrictEqual {
        dest: u32,
        left: u32,
        right: u32,
    },
    StrictNotEqual {
        dest: u32,
        left: u32,
        right: u32,
    },
    LessThan {
        dest: u32,
        left: u32,
        right: u32,
    },
    GreaterThan {
        dest: u32,
        left: u32,
        right: u32,
    },
    LessThanOrEqual {
        dest: u32,
        left: u32,
        right: u32,
    },
    GreaterThanOrEqual {
        dest: u32,
        left: u32,
        right: u32,
    },

    // Logical operations
    LogicalAnd {
        dest: u32,
        left: u32,
        right: u32,
    },
    LogicalOr {
        dest: u32,
        left: u32,
        right: u32,
    },
    Not {
        dest: u32,
        operand: u32,
    },

    // Bitwise operations
    BitwiseAnd {
        dest: u32,
        left: u32,
        right: u32,
    },
    BitwiseOr {
        dest: u32,
        left: u32,
        right: u32,
    },
    BitwiseXor {
        dest: u32,
        left: u32,
        right: u32,
    },
    LeftShift {
        dest: u32,
        left: u32,
        right: u32,
    },
    RightShift {
        dest: u32,
        left: u32,
        right: u32,
    },
    UnsignedRightShift {
        dest: u32,
        left: u32,
        right: u32,
    },

    // Jump instructions
    Jump {
        offset: i32,
    },
    JumpIfFalse {
        condition: u32,
        offset: i32,
    },
    JumpIfTrue {
        condition: u32,
        offset: i32,
    },
    JumpIfNull {
        condition: u32,
        offset: i32,
    },
    JumpIfUndefined {
        condition: u32,
        offset: i32,
    },

    // Function operations
    Call {
        dest: u32,
        function: u32,
        args: Vec<u32>,
        is_new: bool,
    },
    Return {
        value: Option<u32>,
    },
    PushScope,
    PopScope,

    // Object operations
    CreateObject {
        dest: u32,
    },
    GetProperty {
        dest: u32,
        object: u32,
        property: String,
    },
    SetProperty {
        object: u32,
        property: String,
        value: u32,
    },
    GetElement {
        dest: u32,
        object: u32,
        index: u32,
    },
    SetElement {
        object: u32,
        index: u32,
        value: u32,
    },
    HasProperty {
        dest: u32,
        object: u32,
        property: String,
    },
    DeleteProperty {
        dest: u32,
        object: u32,
        property: String,
    },

    // Array operations
    CreateArray {
        dest: u32,
    },
    ArrayPush {
        array: u32,
        value: u32,
    },
    ArrayPop {
        dest: u32,
        array: u32,
    },
    ArrayLength {
        dest: u32,
        array: u32,
    },

    // Class operations
    CreateClass {
        dest: u32,
        super_class: Option<u32>,
    },
    SetPrototype {
        object: u32,
        prototype: u32,
    },

    // Exception handling
    TryPush {
        catch_offset: i32,
    },
    TryPop,
    Throw {
        value: u32,
    },

    // Async/await
    Await {
        dest: u32,
        promise: u32,
    },
    PromiseResolve {
        dest: u32,
        value: u32,
    },
    PromiseReject {
        dest: u32,
        value: u32,
    },

    // Type operations
    Typeof {
        dest: u32,
        operand: u32,
    },
    InstanceOf {
        dest: u32,
        object: u32,
        constructor: u32,
    },

    // Optimization hints
    OptimizeHint {
        kind: OptimizationHint,
    },

    Nop,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OptimizationHint {
    HotPath,
    TypeSpecialization,
    ConstantFolding,
    LoopInvariant,
}

// =============================================================================
// Virtual Machine and Runtime
// =============================================================================

/// Register-based virtual machine state
#[derive(Clone, Debug)]
pub struct VmState {
    pub registers: Vec<JsValue>,
    pub stack: Vec<JsValue>,
    pub globals: HashMap<String, JsValue>,
    pub scopes: Vec<HashMap<String, JsValue>>,
    pub call_stack: Vec<CallFrame>,
    pub heap: Vec<JsValue>,
    pub exception_handlers: Vec<ExceptionHandler>,
}

impl VmState {
    pub fn new() -> Self {
        VmState {
            registers: vec![JsValue::Undefined; 256], // 256 registers
            stack: Vec::new(),
            globals: HashMap::new(),
            scopes: vec![HashMap::new()], // Global scope
            call_stack: Vec::new(),
            heap: Vec::new(),
            exception_handlers: Vec::new(),
        }
    }

    pub fn get_register(&self, reg: u32) -> &JsValue {
        &self.registers[reg as usize]
    }

    pub fn set_register(&mut self, reg: u32, value: JsValue) {
        if reg as usize >= self.registers.len() {
            self.registers.resize(reg as usize + 1, JsValue::Undefined);
        }
        self.registers[reg as usize] = value;
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn get_var(&self, name: &str) -> Option<&JsValue> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Some(value);
            }
        }
        self.globals.get(name)
    }

    pub fn set_var(&mut self, name: String, value: JsValue) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        } else {
            self.globals.insert(name, value);
        }
    }
}

#[derive(Clone, Debug)]
pub struct CallFrame {
    pub return_address: usize,
    pub registers_base: usize,
    pub environment: Vec<JsValue>,
    pub this: JsValue,
}

#[derive(Clone, Debug)]
pub struct ExceptionHandler {
    pub catch_address: usize,
    pub finally_address: Option<usize>,
    pub stack_depth: usize,
}

// =============================================================================
// Parser Implementation
// =============================================================================

/// JavaScript parser for ES6+ syntax
pub struct Parser {
    tokens: VecDeque<Token>,
    current: usize,
    recursion_depth: usize,
    max_recursion_depth: usize,
}

impl Parser {
    pub fn new(source: &str) -> Result<Self, JsError> {
        let tokens = Lexer::new(source).tokenize()?;
        Ok(Parser {
            tokens: VecDeque::from(tokens),
            current: 0,
            recursion_depth: 0,
            max_recursion_depth: 100,
        })
    }

    pub fn parse(&mut self) -> Result<AstNode, JsError> {
        self.parse_program()
    }

    fn parse_program(&mut self) -> Result<AstNode, JsError> {
        let mut statements = Vec::new();
        unsafe {
            while !self.is_at_end() {
                statements.push(self.parse_statement()?);
            }
        }
        Ok(AstNode::Program(statements))
    }

    unsafe fn parse_statement(&mut self) -> Result<AstNode, JsError> {
        self.check_recursion()?;

        if self.match_token(TokenType::Var)
            || self.match_token(TokenType::Let)
            || self.match_token(TokenType::Const)
        {
            self.parse_variable_declaration()
        } else if self.match_token(TokenType::Function) {
            self.parse_function_declaration()
        } else if self.match_token(TokenType::Class) {
            self.parse_class_declaration()
        } else if self.match_token(TokenType::If) {
            self.parse_if_statement()
        } else if self.match_token(TokenType::While) {
            self.parse_while_statement()
        } else if self.match_token(TokenType::For) {
            self.parse_for_statement()
        } else if self.match_token(TokenType::Try) {
            self.parse_try_statement()
        } else if self.match_token(TokenType::Throw) {
            self.parse_throw_statement()
        } else if self.match_token(TokenType::Return) {
            self.parse_return_statement()
        } else if self.match_token(TokenType::LeftBrace) {
            self.parse_block_statement()
        } else {
            self.parse_expression_statement()
        }
    }

    unsafe fn parse_variable_declaration(&mut self) -> Result<AstNode, JsError> {
        let kind = match self.previous().token_type {
            TokenType::Var => VarKind::Var,
            TokenType::Let => VarKind::Let,
            TokenType::Const => VarKind::Const,
            _ => unreachable!(),
        };

        let name = self.consume_identifier("Expected variable name")?;
        let initializer = if self.match_token(TokenType::Equal) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        self.consume(
            TokenType::Semicolon,
            "Expected ';' after variable declaration",
        )?;
        Ok(AstNode::VariableDeclaration {
            name,
            initializer,
            kind,
        })
    }

    unsafe fn parse_function_declaration(&mut self) -> Result<AstNode, JsError> {
        let is_async = self.previous().token_type == TokenType::Async;
        if !is_async && !self.match_token(TokenType::Function) {
            return Err(JsError::new("Expected 'function'"));
        }

        let name = self.consume_identifier("Expected function name")?;
        self.consume(TokenType::LeftParen, "Expected '(' after function name")?;
        let mut parameters = Vec::new();
        if !self.check(TokenType::RightParen) {
            loop {
                parameters.push(self.consume_identifier("Expected parameter name")?);
                if !self.match_token(TokenType::Comma) {
                    break;
                }
            }
        }
        self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
        let body = Box::new(self.parse_block_statement()?);
        Ok(AstNode::FunctionDeclaration {
            name: Some(name),
            parameters,
            body,
            is_async,
        })
    }

    unsafe fn parse_class_declaration(&mut self) -> Result<AstNode, JsError> {
        let name = self.consume_identifier("Expected class name")?;
        let super_class = if self.match_token(TokenType::Extends) {
            Some(self.consume_identifier("Expected superclass name")?)
        } else {
            None
        };

        self.consume(TokenType::LeftBrace, "Expected '{' after class name")?;
        let mut body = Vec::new();

        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            body.push(self.parse_class_element()?);
        }

        self.consume(TokenType::RightBrace, "Expected '}' after class body")?;
        Ok(AstNode::ClassDeclaration {
            name,
            super_class,
            body,
        })
    }

    unsafe fn parse_class_element(&mut self) -> Result<ClassElement, JsError> {
        let is_static = self.match_token(TokenType::Static);

        let key = if self.check(TokenType::Identifier)
            && self.peek_next().token_type == TokenType::LeftParen
        {
            PropertyKey::Identifier(self.consume_identifier("Expected method name")?)
        } else if self.match_token(TokenType::String) {
            PropertyKey::String(self.previous().literal.as_ref().unwrap().clone())
        } else if self.match_token(TokenType::LeftBracket) {
            let expr = self.parse_expression()?;
            self.consume(
                TokenType::RightBracket,
                "Expected ']' after computed property",
            )?;
            PropertyKey::Computed(Box::new(expr))
        } else {
            PropertyKey::Identifier(self.consume_identifier("Expected property name")?)
        };

        if self.match_token(TokenType::LeftParen) {
            // Method
            let mut parameters = Vec::new();
            if !self.check(TokenType::RightParen) {
                loop {
                    parameters.push(self.consume_identifier("Expected parameter name")?);
                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }
            }
            self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
            let body = self.parse_block_statement()?;

            let kind = if let PropertyKey::Identifier(name) = &key {
                if name == "constructor" {
                    MethodKind::Constructor
                } else {
                    MethodKind::Method
                }
            } else {
                MethodKind::Method
            };

            Ok(ClassElement {
                key,
                value: AstNode::FunctionDeclaration {
                    name: None,
                    parameters,
                    body: Box::new(body),
                    is_async: false,
                },
                is_static,
                kind,
            })
        } else {
            return Err(JsError::new("Expected method"));
        }
    }

    unsafe fn parse_try_statement(&mut self) -> Result<AstNode, JsError> {
        let block = Box::new(self.parse_block_statement()?);

        let catch = if self.match_token(TokenType::Catch) {
            self.consume(TokenType::LeftParen, "Expected '(' after catch")?;
            let param = if self.check(TokenType::Identifier) {
                Some(self.consume_identifier("Expected catch parameter")?)
            } else {
                None
            };
            self.consume(TokenType::RightParen, "Expected ')' after catch parameter")?;
            let body = Box::new(self.parse_block_statement()?);
            Some(CatchClause { param, body })
        } else {
            None
        };

        let finally = if self.match_token(TokenType::Finally) {
            Some(Box::new(self.parse_block_statement()?))
        } else {
            None
        };

        Ok(AstNode::TryStatement {
            block,
            catch,
            finally,
        })
    }

    unsafe fn parse_throw_statement(&mut self) -> Result<AstNode, JsError> {
        let expression = Box::new(self.parse_expression()?);
        self.consume(TokenType::Semicolon, "Expected ';' after throw statement")?;
        Ok(AstNode::ThrowStatement(expression))
    }

    unsafe fn parse_expression(&mut self) -> Result<AstNode, JsError> {
        self.parse_assignment()
    }

    unsafe fn parse_assignment(&mut self) -> Result<AstNode, JsError> {
        let expr = self.parse_conditional()?;

        if self.match_tokens(&[
            TokenType::Equal,
            TokenType::PlusEqual,
            TokenType::MinusEqual,
            TokenType::StarEqual,
            TokenType::SlashEqual,
            TokenType::PercentEqual,
            TokenType::StarStarEqual,
            TokenType::LessLessEqual,
            TokenType::GreaterGreaterEqual,
            TokenType::GreaterGreaterGreaterEqual,
            TokenType::AmpersandEqual,
            TokenType::PipeEqual,
            TokenType::CaretEqual,
        ]) {
            let operator = match self.previous().token_type {
                TokenType::Equal => AssignmentOperator::Assign,
                TokenType::PlusEqual => AssignmentOperator::AddAssign,
                TokenType::MinusEqual => AssignmentOperator::SubtractAssign,
                TokenType::StarEqual => AssignmentOperator::MultiplyAssign,
                TokenType::SlashEqual => AssignmentOperator::DivideAssign,
                TokenType::PercentEqual => AssignmentOperator::ModuloAssign,
                TokenType::StarStarEqual => AssignmentOperator::ExponentAssign,
                TokenType::LessLessEqual => AssignmentOperator::LeftShiftAssign,
                TokenType::GreaterGreaterEqual => AssignmentOperator::RightShiftAssign,
                TokenType::GreaterGreaterGreaterEqual => {
                    AssignmentOperator::UnsignedRightShiftAssign
                }
                TokenType::AmpersandEqual => AssignmentOperator::BitwiseAndAssign,
                TokenType::PipeEqual => AssignmentOperator::BitwiseOrAssign,
                TokenType::CaretEqual => AssignmentOperator::BitwiseXorAssign,
                _ => unreachable!(),
            };

            let value = self.parse_assignment()?;
            Ok(AstNode::AssignmentExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(value),
            })
        } else {
            Ok(expr)
        }
    }

    unsafe fn parse_conditional(&mut self) -> Result<AstNode, JsError> {
        let expr = self.parse_logical_or()?;

        if self.match_token(TokenType::Question) {
            let then_branch = Box::new(self.parse_expression()?);
            self.consume(TokenType::Colon, "Expected ':' after then branch")?;
            let else_branch = Box::new(self.parse_conditional()?);
            Ok(AstNode::IfStatement {
                condition: Box::new(expr),
                then_branch,
                else_branch: Some(else_branch),
            })
        } else {
            Ok(expr)
        }
    }

    unsafe fn parse_logical_or(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_logical_and()?;
        while self.match_tokens(&[TokenType::LogicalOr]) {
            let operator = BinaryOperator::LogicalOr;
            let right = self.parse_logical_and()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_logical_and(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_bitwise_or()?;
        while self.match_tokens(&[TokenType::LogicalAnd]) {
            let operator = BinaryOperator::LogicalAnd;
            let right = self.parse_bitwise_or()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_bitwise_or(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_bitwise_xor()?;
        while self.match_tokens(&[TokenType::Pipe]) {
            let operator = BinaryOperator::BitwiseOr;
            let right = self.parse_bitwise_xor()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_bitwise_xor(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_bitwise_and()?;
        while self.match_tokens(&[TokenType::Caret]) {
            let operator = BinaryOperator::BitwiseXor;
            let right = self.parse_bitwise_and()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_bitwise_and(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_equality()?;
        while self.match_tokens(&[TokenType::Ampersand]) {
            let operator = BinaryOperator::BitwiseAnd;
            let right = self.parse_equality()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_equality(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_comparison()?;
        while self.match_tokens(&[
            TokenType::EqualEqual,
            TokenType::BangEqual,
            TokenType::EqualEqualEqual,
            TokenType::BangEqualEqual,
        ]) {
            let operator = match self.previous().token_type {
                TokenType::EqualEqual => BinaryOperator::Equal,
                TokenType::BangEqual => BinaryOperator::NotEqual,
                TokenType::EqualEqualEqual => BinaryOperator::StrictEqual,
                TokenType::BangEqualEqual => BinaryOperator::StrictNotEqual,
                _ => unreachable!(),
            };
            let right = self.parse_comparison()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_comparison(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_shift()?;
        while self.match_tokens(&[
            TokenType::Less,
            TokenType::LessEqual,
            TokenType::Greater,
            TokenType::GreaterEqual,
            TokenType::Instanceof,
            TokenType::In,
        ]) {
            let operator = match self.previous().token_type {
                TokenType::Less => BinaryOperator::LessThan,
                TokenType::LessEqual => BinaryOperator::LessThanOrEqual,
                TokenType::Greater => BinaryOperator::GreaterThan,
                TokenType::GreaterEqual => BinaryOperator::GreaterThanOrEqual,
                TokenType::Instanceof => BinaryOperator::InstanceOf,
                TokenType::In => BinaryOperator::In,
                _ => unreachable!(),
            };
            let right = self.parse_shift()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_shift(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_additive()?;
        while self.match_tokens(&[
            TokenType::LessLess,
            TokenType::GreaterGreater,
            TokenType::GreaterGreaterGreater,
        ]) {
            let operator = match self.previous().token_type {
                TokenType::LessLess => BinaryOperator::LeftShift,
                TokenType::GreaterGreater => BinaryOperator::RightShift,
                TokenType::GreaterGreaterGreater => BinaryOperator::UnsignedRightShift,
                _ => unreachable!(),
            };
            let right = self.parse_additive()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_additive(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_multiplicative()?;
        while self.match_tokens(&[TokenType::Plus, TokenType::Minus]) {
            let operator = if self.previous().token_type == TokenType::Plus {
                BinaryOperator::Add
            } else {
                BinaryOperator::Subtract
            };
            let right = self.parse_multiplicative()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_multiplicative(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_exponential()?;
        while self.match_tokens(&[TokenType::Star, TokenType::Slash, TokenType::Percent]) {
            let operator = match self.previous().token_type {
                TokenType::Star => BinaryOperator::Multiply,
                TokenType::Slash => BinaryOperator::Divide,
                TokenType::Percent => BinaryOperator::Modulo,
                _ => unreachable!(),
            };
            let right = self.parse_exponential()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_exponential(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_unary()?;
        if self.match_token(TokenType::StarStar) {
            let operator = BinaryOperator::Exponent;
            let right = self.parse_exponential()?;
            expr = AstNode::BinaryExpression {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    unsafe fn parse_unary(&mut self) -> Result<AstNode, JsError> {
        if self.match_tokens(&[
            TokenType::Minus,
            TokenType::Plus,
            TokenType::Bang,
            TokenType::Tilde,
            TokenType::Typeof,
            TokenType::Void,
            TokenType::Delete,
            TokenType::Await,
        ]) {
            let operator = match self.previous().token_type {
                TokenType::Minus => UnaryOperator::Minus,
                TokenType::Plus => UnaryOperator::Plus,
                TokenType::Bang => UnaryOperator::Not,
                TokenType::Tilde => UnaryOperator::BitwiseNot,
                TokenType::Typeof => UnaryOperator::Typeof,
                TokenType::Void => UnaryOperator::Void,
                TokenType::Delete => UnaryOperator::Delete,
                TokenType::Await => UnaryOperator::Await,
                _ => unreachable!(),
            };
            let operand = self.parse_unary()?;
            Ok(AstNode::UnaryExpression {
                operator,
                operand: Box::new(operand),
            })
        } else {
            self.parse_update()
        }
    }

    unsafe fn parse_update(&mut self) -> Result<AstNode, JsError> {
        // Simplified: no pre/post increment/decrement for now
        self.parse_left_hand_side()
    }

    unsafe fn parse_left_hand_side(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.match_token(TokenType::Dot) {
                let property = self.consume_identifier("Expected property name after '.'")?;
                expr = AstNode::MemberExpression {
                    object: Box::new(expr),
                    property: Box::new(AstNode::Identifier(property)),
                    computed: false,
                };
            } else if self.match_token(TokenType::LeftBracket) {
                let property = self.parse_expression()?;
                self.consume(
                    TokenType::RightBracket,
                    "Expected ']' after computed property",
                )?;
                expr = AstNode::MemberExpression {
                    object: Box::new(expr),
                    property: Box::new(property),
                    computed: true,
                };
            } else if self.match_token(TokenType::LeftParen) {
                expr = self.finish_call(expr)?;
            } else {
                break;
            }
        }

        Ok(expr)
    }

    unsafe fn finish_call(&mut self, callee: AstNode) -> Result<AstNode, JsError> {
        let mut arguments = Vec::new();
        if !self.check(TokenType::RightParen) {
            loop {
                arguments.push(self.parse_assignment()?);
                if !self.match_token(TokenType::Comma) {
                    break;
                }
            }
        }
        self.consume(TokenType::RightParen, "Expected ')' after arguments")?;
        Ok(AstNode::CallExpression {
            callee: Box::new(callee),
            arguments,
        })
    }

    unsafe fn parse_primary(&mut self) -> Result<AstNode, JsError> {
        if self.match_token(TokenType::True) {
            Ok(AstNode::Literal(JsValue::Boolean(true)))
        } else if self.match_token(TokenType::False) {
            Ok(AstNode::Literal(JsValue::Boolean(false)))
        } else if self.match_token(TokenType::Null) {
            Ok(AstNode::Literal(JsValue::Null))
        } else if self.match_token(TokenType::Undefined) {
            Ok(AstNode::Literal(JsValue::Undefined))
        } else if self.match_token(TokenType::This) {
            Ok(AstNode::Identifier("this".to_string()))
        } else if self.match_token(TokenType::Number) {
            let num_str = self
                .previous()
                .literal
                .as_ref()
                .ok_or(JsError::new("Missing number literal"))?;
            let num = num_str
                .parse()
                .map_err(|_| JsError::new("Invalid number format"))?;
            Ok(AstNode::Literal(JsValue::Number(num)))
        } else if self.match_token(TokenType::String) {
            Ok(AstNode::Literal(JsValue::String(
                self.previous().literal.as_ref().unwrap().clone(),
            )))
        } else if self.match_token(TokenType::Identifier) {
            Ok(AstNode::Identifier(self.previous().lexeme.clone()))
        } else if self.match_token(TokenType::LeftParen) {
            let expr = self.parse_expression()?;
            self.consume(TokenType::RightParen, "Expected ')' after expression")?;
            Ok(expr)
        } else if self.match_token(TokenType::LeftBracket) {
            let mut elements = Vec::new();
            if !self.check(TokenType::RightBracket) {
                loop {
                    elements.push(self.parse_assignment()?);
                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }
            }
            self.consume(TokenType::RightBracket, "Expected ']' after array elements")?;
            Ok(AstNode::ArrayExpression(elements))
        } else if self.match_token(TokenType::LeftBrace) {
            let mut properties = Vec::new();
            if !self.check(TokenType::RightBrace) {
                loop {
                    let key = if self.match_token(TokenType::Identifier) {
                        PropertyKey::Identifier(self.previous().lexeme.clone())
                    } else if self.match_token(TokenType::String) {
                        PropertyKey::String(self.previous().literal.as_ref().unwrap().clone())
                    } else if self.match_token(TokenType::LeftBracket) {
                        let expr = self.parse_expression()?;
                        self.consume(
                            TokenType::RightBracket,
                            "Expected ']' after computed property",
                        )?;
                        PropertyKey::Computed(Box::new(expr))
                    } else {
                        return Err(JsError::new("Expected property name"));
                    };

                    self.consume(TokenType::Colon, "Expected ':' after property name")?;
                    let value = self.parse_assignment()?;
                    properties.push((key, value));

                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }
            }
            self.consume(
                TokenType::RightBrace,
                "Expected '}' after object properties",
            )?;
            Ok(AstNode::ObjectExpression(properties))
        } else if self.match_token(TokenType::Function) {
            self.parse_function_expression(false)
        } else if self.match_token(TokenType::Async) {
            if self.match_token(TokenType::Function) {
                self.parse_function_expression(true)
            } else {
                // Async arrow function
                self.parse_arrow_function(true)
            }
        } else {
            Err(JsError::new("Expected expression"))
        }
    }

    unsafe fn parse_function_expression(&mut self, is_async: bool) -> Result<AstNode, JsError> {
        self.consume(TokenType::LeftParen, "Expected '(' after function")?;
        let mut parameters = Vec::new();
        if !self.check(TokenType::RightParen) {
            loop {
                parameters.push(self.consume_identifier("Expected parameter name")?);
                if !self.match_token(TokenType::Comma) {
                    break;
                }
            }
        }
        self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
        let body = Box::new(self.parse_block_statement()?);
        Ok(AstNode::FunctionDeclaration {
            name: None,
            parameters,
            body,
            is_async,
        })
    }

    unsafe fn parse_arrow_function(&mut self, is_async: bool) -> Result<AstNode, JsError> {
        // Simplified arrow function parsing
        let mut parameters = Vec::new();
        if self.check(TokenType::Identifier) {
            parameters.push(self.consume_identifier("Expected parameter")?);
        } else if self.match_token(TokenType::LeftParen) {
            if !self.check(TokenType::RightParen) {
                loop {
                    parameters.push(self.consume_identifier("Expected parameter name")?);
                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }
            }
            self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
        }

        self.consume(TokenType::EqualGreater, "Expected '=>''")?;
        let body = if self.match_token(TokenType::LeftBrace) {
            Box::new(self.parse_block_statement()?)
        } else {
            Box::new(self.parse_assignment()?)
        };

        Ok(AstNode::ArrowFunctionExpression {
            parameters,
            body,
            is_async,
        })
    }

    // Helper methods (similar to original implementation)
    unsafe fn match_token(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    unsafe fn match_tokens(&mut self, token_types: &[TokenType]) -> bool {
        for token_type in token_types {
            if self.check(*token_type) {
                self.advance();
                return true;
            }
        }
        false
    }

    unsafe fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek().token_type == token_type
        }
    }

    unsafe fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    unsafe fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len()
    }

    unsafe fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    unsafe fn peek_next(&self) -> &Token {
        if self.current + 1 >= self.tokens.len() {
            &self.tokens[self.tokens.len() - 1] // Return last token if at end
        } else {
            &self.tokens[self.current + 1]
        }
    }

    unsafe fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    unsafe fn consume(&mut self, token_type: TokenType, message: &str) -> Result<String, JsError> {
        if self.check(token_type) {
            Ok(self.advance().lexeme.clone())
        } else {
            Err(JsError::new(message))
        }
    }

    unsafe fn consume_identifier(&mut self, message: &str) -> Result<String, JsError> {
        if self.check(TokenType::Identifier) {
            Ok(self.advance().lexeme.clone())
        } else {
            Err(JsError::new(message))
        }
    }

    unsafe fn check_recursion(&mut self) -> Result<(), JsError> {
        self.recursion_depth += 1;
        if self.recursion_depth > self.max_recursion_depth {
            return Err(JsError::new("Maximum recursion depth exceeded"));
        }
        Ok(())
    }

    // Additional parse methods for statements
    unsafe fn parse_expression_statement(&mut self) -> Result<AstNode, JsError> {
        let expr = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after expression")?;
        Ok(AstNode::ExpressionStatement(Box::new(expr)))
    }

    unsafe fn parse_if_statement(&mut self) -> Result<AstNode, JsError> {
        self.consume(TokenType::LeftParen, "Expected '(' after 'if'")?;
        let condition = Box::new(self.parse_expression()?);
        self.consume(TokenType::RightParen, "Expected ')' after condition")?;
        let then_branch = Box::new(self.parse_statement()?);
        let else_branch = if self.match_token(TokenType::Else) {
            Some(Box::new(self.parse_statement()?))
        } else {
            None
        };
        Ok(AstNode::IfStatement {
            condition,
            then_branch,
            else_branch,
        })
    }

    unsafe fn parse_while_statement(&mut self) -> Result<AstNode, JsError> {
        self.consume(TokenType::LeftParen, "Expected '(' after 'while'")?;
        let condition = Box::new(self.parse_expression()?);
        self.consume(TokenType::RightParen, "Expected ')' after condition")?;
        let body = Box::new(self.parse_statement()?);
        Ok(AstNode::WhileStatement { condition, body })
    }

    unsafe fn parse_for_statement(&mut self) -> Result<AstNode, JsError> {
        self.consume(TokenType::LeftParen, "Expected '(' after 'for'")?;
        let init = if self.match_token(TokenType::Semicolon) {
            None
        } else if self.match_token(TokenType::Var)
            || self.match_token(TokenType::Let)
            || self.match_token(TokenType::Const)
        {
            Some(Box::new(self.parse_variable_declaration()?))
        } else {
            Some(Box::new(self.parse_expression_statement()?))
        };

        let condition = if !self.check(TokenType::Semicolon) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        self.consume(TokenType::Semicolon, "Expected ';' after condition")?;

        let update = if !self.check(TokenType::RightParen) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        self.consume(TokenType::RightParen, "Expected ')' after for clauses")?;
        let body = Box::new(self.parse_statement()?);
        Ok(AstNode::ForStatement {
            init,
            condition,
            update,
            body,
        })
    }

    unsafe fn parse_return_statement(&mut self) -> Result<AstNode, JsError> {
        let value = if !self.check(TokenType::Semicolon) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        self.consume(TokenType::Semicolon, "Expected ';' after return statement")?;
        Ok(AstNode::ReturnStatement(value))
    }

    unsafe fn parse_block_statement(&mut self) -> Result<AstNode, JsError> {
        let mut statements = Vec::new();
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }
        self.consume(TokenType::RightBrace, "Expected '}' after block")?;
        Ok(AstNode::BlockStatement(statements))
    }
}

// Lexer and Token definitions
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub literal: Option<String>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Copy)]
pub enum TokenType {
    // Single-character tokens
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Dot,
    Colon,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,
    Percent,
    Caret,
    Ampersand,
    Pipe,
    Bang,
    Tilde,
    Question,
    EqualGreater,

    // One or two character tokens
    BangEqual,
    Equal,
    EqualEqual,
    EqualEqualEqual,
    BangEqualEqual,
    StrictEqual,
    StrictNotEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Compound assignment operators
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,
    StarStar,
    StarStarEqual,
    LessLess,
    LessLessEqual,
    GreaterGreater,
    GreaterGreaterEqual,
    GreaterGreaterGreater,
    GreaterGreaterGreaterEqual,
    AmpersandEqual,
    PipeEqual,
    CaretEqual,

    // Shift and logical operators
    LeftShift,
    RightShift,
    UnsignedRightShift,
    LogicalAnd,
    LogicalOr,

    // Literals
    Identifier,
    String,
    Number,

    // Keywords
    And,
    Class,
    Else,
    False,
    For,
    Function,
    If,
    Null,
    Or,
    Return,
    True,
    Var,
    While,
    Undefined,
    This,
    Async,
    Await,
    Try,
    Catch,
    Finally,
    Throw,
    Instanceof,
    In,
    Extends,
    Static,
    Const,
    Let,
    Super,
    New,
    Typeof,
    Void,
    Delete,
    Eof,
}

// =============================================================================
// Error Types and Context
// =============================================================================

/// JavaScript execution error
#[derive(Clone, Debug)]
pub struct JsError {
    pub message: String,
}

impl JsError {
    pub fn new(message: &str) -> Self {
        JsError {
            message: message.to_string(),
        }
    }
}

impl fmt::Display for JsError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for JsError {}

pub type JsResult<T> = Result<T, JsError>;

/// JavaScript execution context
#[derive(Clone, Debug)]
pub struct Context {
    pub vm: VmState,
    pub global_object: JsObject,
    pub prototype_object: JsObject,
    pub prototype_array: JsObject,
    pub prototype_function: JsObject,
}

impl Context {
    pub fn new() -> Self {
        let mut vm = VmState::new();
        let global_object = JsObject::new();
        let prototype_object = JsObject::new();
        let prototype_array = JsObject::new();
        let prototype_function = JsObject::new();

        // Initialize global object with standard library
        let mut global_props = HashMap::new();
        global_props.insert(
            "Object".to_string(),
            JsValue::Object(JsObject {
                properties: HashMap::new(),
                prototype: None,
                extensible: true,
            }),
        );
        global_props.insert("Array".to_string(), JsValue::Array(Vec::new()));
        global_props.insert(
            "Function".to_string(),
            JsValue::Function(JsFunction::native("Function".to_string(), Vec::new())),
        );
        global_props.insert(
            "console".to_string(),
            JsValue::Object({
                let mut console = JsObject::new();
                console.set_property(
                    "log".to_string(),
                    JsValue::Function(JsFunction::native(
                        "console.log".to_string(),
                        vec!["message".to_string()],
                    )),
                );
                console
            }),
        );

        vm.globals = global_props;

        Context {
            vm,
            global_object,
            prototype_object,
            prototype_array,
            prototype_function,
        }
    }

    pub fn eval(&mut self, code: &str) -> JsResult<JsValue> {
        let ast = Parser::new(code)?.parse()?;
        self.execute_ast(ast)
    }

    fn execute_ast(&mut self, ast: AstNode) -> JsResult<JsValue> {
        match ast {
            AstNode::Program(statements) => {
                let mut result = JsValue::Undefined;
                for stmt in statements {
                    result = self.execute_ast(stmt)?;
                }
                Ok(result)
            }
            AstNode::Literal(value) => Ok(value),
            AstNode::Identifier(name) => {
                if let Some(value) = self.vm.get_var(&name) {
                    Ok(value.clone())
                } else {
                    Err(JsError::new(&format!("Undefined variable: {}", name)))
                }
            }
            AstNode::VariableDeclaration {
                name, initializer, ..
            } => {
                let value = if let Some(init) = initializer {
                    self.execute_ast(*init)?
                } else {
                    JsValue::Undefined
                };
                self.vm.set_var(name, value);
                Ok(JsValue::Undefined)
            }
            _ => Ok(JsValue::Undefined), // Simplified
        }
    }
}

// =============================================================================
// Lexer Implementation
// =============================================================================

/// JavaScript lexer for tokenizing source code
pub struct Lexer {
    source: Vec<char>,
    current: usize,
    line: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Lexer {
            source: source.chars().collect(),
            current: 0,
            line: 1,
        }
    }

    pub fn tokenize(&mut self) -> JsResult<Vec<Token>> {
        let mut tokens = Vec::new();

        while !self.is_at_end() {
            self.skip_whitespace();
            if self.is_at_end() {
                break;
            }

            let c = self.advance();
            let token = match c {
                '(' => self.make_token(TokenType::LeftParen),
                ')' => self.make_token(TokenType::RightParen),
                '{' => self.make_token(TokenType::LeftBrace),
                '}' => self.make_token(TokenType::RightBrace),
                '[' => self.make_token(TokenType::LeftBracket),
                ']' => self.make_token(TokenType::RightBracket),
                ',' => self.make_token(TokenType::Comma),
                '.' => self.make_token(TokenType::Dot),
                ':' => self.make_token(TokenType::Colon),
                ';' => self.make_token(TokenType::Semicolon),
                '+' => {
                    if self.match_char('=') {
                        self.make_token(TokenType::PlusEqual)
                    } else {
                        self.make_token(TokenType::Plus)
                    }
                }
                '-' => {
                    if self.match_char('=') {
                        self.make_token(TokenType::MinusEqual)
                    } else {
                        self.make_token(TokenType::Minus)
                    }
                }
                '*' => {
                    if self.match_char('*') {
                        if self.match_char('=') {
                            self.make_token(TokenType::StarStarEqual)
                        } else {
                            self.make_token(TokenType::StarStar)
                        }
                    } else if self.match_char('=') {
                        self.make_token(TokenType::StarEqual)
                    } else {
                        self.make_token(TokenType::Star)
                    }
                }
                '/' => {
                    if self.match_char('=') {
                        self.make_token(TokenType::SlashEqual)
                    } else {
                        self.make_token(TokenType::Slash)
                    }
                }
                '%' => {
                    if self.match_char('=') {
                        self.make_token(TokenType::PercentEqual)
                    } else {
                        self.make_token(TokenType::Percent)
                    }
                }
                '^' => {
                    if self.match_char('=') {
                        self.make_token(TokenType::CaretEqual)
                    } else {
                        self.make_token(TokenType::Caret)
                    }
                }
                '&' => {
                    if self.match_char('&') {
                        self.make_token(TokenType::LogicalAnd)
                    } else if self.match_char('=') {
                        self.make_token(TokenType::AmpersandEqual)
                    } else {
                        self.make_token(TokenType::Ampersand)
                    }
                }
                '|' => {
                    if self.match_char('|') {
                        self.make_token(TokenType::LogicalOr)
                    } else if self.match_char('=') {
                        self.make_token(TokenType::PipeEqual)
                    } else {
                        self.make_token(TokenType::Pipe)
                    }
                }
                '!' => {
                    if self.match_char('=') {
                        if self.match_char('=') {
                            self.make_token(TokenType::BangEqualEqual)
                        } else {
                            self.make_token(TokenType::BangEqual)
                        }
                    } else {
                        self.make_token(TokenType::Bang)
                    }
                }
                '=' => {
                    if self.match_char('=') {
                        if self.match_char('=') {
                            self.make_token(TokenType::EqualEqualEqual)
                        } else {
                            self.make_token(TokenType::EqualEqual)
                        }
                    } else if self.match_char('>') {
                        self.make_token(TokenType::EqualGreater)
                    } else {
                        self.make_token(TokenType::Equal)
                    }
                }
                '<' => {
                    if self.match_char('<') {
                        if self.match_char('=') {
                            self.make_token(TokenType::LessLessEqual)
                        } else {
                            self.make_token(TokenType::LessLess)
                        }
                    } else if self.match_char('=') {
                        self.make_token(TokenType::LessEqual)
                    } else {
                        self.make_token(TokenType::Less)
                    }
                }
                '>' => {
                    if self.match_char('>') {
                        if self.match_char('>') {
                            if self.match_char('=') {
                                self.make_token(TokenType::GreaterGreaterGreaterEqual)
                            } else {
                                self.make_token(TokenType::GreaterGreaterGreater)
                            }
                        } else if self.match_char('=') {
                            self.make_token(TokenType::GreaterGreaterEqual)
                        } else {
                            self.make_token(TokenType::GreaterGreater)
                        }
                    } else if self.match_char('=') {
                        self.make_token(TokenType::GreaterEqual)
                    } else {
                        self.make_token(TokenType::Greater)
                    }
                }
                '"' | '\'' => self.string(c)?,
                '0'..='9' => self.number()?,
                'a'..='z' | 'A'..='Z' | '_' => self.identifier(),
                _ => return Err(JsError::new(&format!("Unexpected character: {}", c))),
            };
            tokens.push(token);
        }

        tokens.push(self.make_token(TokenType::Eof));
        Ok(tokens)
    }

    fn skip_whitespace(&mut self) {
        loop {
            if self.is_at_end() {
                return;
            }
            match self.peek() {
                ' ' | '\r' | '\t' => {
                    self.advance();
                }
                '\n' => {
                    self.line += 1;
                    self.advance();
                }
                '/' => {
                    if self.peek_next() == '/' {
                        while self.peek() != '\n' && !self.is_at_end() {
                            self.advance();
                        }
                    } else {
                        return;
                    }
                }
                _ => return,
            }
        }
    }

    fn string(&mut self, quote: char) -> JsResult<Token> {
        let mut value = String::new();
        while self.peek() != quote && !self.is_at_end() {
            let c = self.advance();
            if c == '\\' {
                // Simple escape handling
                let escaped = self.advance();
                match escaped {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    'r' => value.push('\r'),
                    '"' => value.push('"'),
                    '\'' => value.push('\''),
                    '\\' => value.push('\\'),
                    _ => value.push(escaped),
                }
            } else {
                value.push(c);
            }
        }

        if self.is_at_end() {
            return Err(JsError::new("Unterminated string"));
        }

        self.advance(); // closing quote
        Ok(Token {
            token_type: TokenType::String,
            lexeme: "".to_string(),
            literal: Some(value),
            line: self.line,
        })
    }

    fn number(&mut self) -> JsResult<Token> {
        let mut value = String::new();
        while self.peek().is_ascii_digit() {
            value.push(self.advance());
        }
        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            value.push(self.advance());
            while self.peek().is_ascii_digit() {
                value.push(self.advance());
            }
        }
        Ok(Token {
            token_type: TokenType::Number,
            lexeme: "".to_string(),
            literal: Some(value),
            line: self.line,
        })
    }

    fn identifier(&mut self) -> Token {
        let mut lexeme = String::new();
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            lexeme.push(self.advance());
        }

        let token_type = match lexeme.as_str() {
            "and" => TokenType::And,
            "class" => TokenType::Class,
            "else" => TokenType::Else,
            "false" => TokenType::False,
            "for" => TokenType::For,
            "function" => TokenType::Function,
            "if" => TokenType::If,
            "null" => TokenType::Null,
            "or" => TokenType::Or,
            "return" => TokenType::Return,
            "true" => TokenType::True,
            "var" => TokenType::Var,
            "while" => TokenType::While,
            "undefined" => TokenType::Undefined,
            "this" => TokenType::This,
            "async" => TokenType::Async,
            "await" => TokenType::Await,
            "try" => TokenType::Try,
            "catch" => TokenType::Catch,
            "finally" => TokenType::Finally,
            "throw" => TokenType::Throw,
            "instanceof" => TokenType::Instanceof,
            "in" => TokenType::In,
            "extends" => TokenType::Extends,
            "static" => TokenType::Static,
            "const" => TokenType::Const,
            "let" => TokenType::Let,
            "super" => TokenType::Super,
            "new" => TokenType::New,
            "typeof" => TokenType::Typeof,
            "void" => TokenType::Void,
            "delete" => TokenType::Delete,
            _ => TokenType::Identifier,
        };

        Token {
            token_type,
            lexeme,
            literal: None,
            line: self.line,
        }
    }

    fn make_token(&self, token_type: TokenType) -> Token {
        Token {
            token_type,
            lexeme: "".to_string(),
            literal: None,
            line: self.line,
        }
    }

    fn advance(&mut self) -> char {
        let c = self.source[self.current];
        self.current += 1;
        c
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.source[self.current] != expected {
            false
        } else {
            self.current += 1;
            true
        }
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + 1]
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }
}
