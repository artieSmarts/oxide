// JavaScript Parser Implementation for Oxide
// Zero-dependency ES6+ parser with custom AST and tokenization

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

/// JavaScript value types for literals
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Undefined,
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
    Array(Vec<JsValue>),
    Symbol(String),
}

/// JavaScript parser for ES6+ syntax
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    recursion_depth: usize,
    max_recursion_depth: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            current: 0,
            recursion_depth: 0,
            max_recursion_depth: 100,
        }
    }

    pub fn parse(&mut self) -> Result<AstNode, JsError> {
        self.parse_program()
    }

    fn parse_program(&mut self) -> Result<AstNode, JsError> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }
        Ok(AstNode::Program(statements))
    }

    fn parse_statement(&mut self) -> Result<AstNode, JsError> {
        self.check_recursion()?;

        match self.peek().token_type {
            TokenType::Var | TokenType::Let | TokenType::Const => self.parse_variable_declaration(),
            TokenType::Function => self.parse_function_declaration(),
            TokenType::Class => self.parse_class_declaration(),
            TokenType::If => self.parse_if_statement(),
            TokenType::While => self.parse_while_statement(),
            TokenType::For => self.parse_for_statement(),
            TokenType::Try => self.parse_try_statement(),
            TokenType::Throw => self.parse_throw_statement(),
            TokenType::Return => self.parse_return_statement(),
            TokenType::LeftBrace => self.parse_block_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_variable_declaration(&mut self) -> Result<AstNode, JsError> {
        let kind = match self.advance().token_type {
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

    fn parse_function_declaration(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'function'
        let name = Some(self.consume_identifier("Expected function name")?);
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
            name,
            parameters,
            body,
            is_async: false,
        })
    }

    fn parse_class_declaration(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'class'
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

    fn parse_class_element(&mut self) -> Result<ClassElement, JsError> {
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

    fn parse_try_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'try'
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

    fn parse_throw_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'throw'
        let expression = Box::new(self.parse_expression()?);
        self.consume(TokenType::Semicolon, "Expected ';' after throw statement")?;
        Ok(AstNode::ThrowStatement(expression))
    }

    fn parse_expression(&mut self) -> Result<AstNode, JsError> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_conditional(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_logical_or(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_logical_and()?;
        while self.match_token(TokenType::LogicalOr) {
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

    fn parse_logical_and(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_bitwise_or()?;
        while self.match_token(TokenType::LogicalAnd) {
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

    fn parse_bitwise_or(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_bitwise_xor()?;
        while self.match_token(TokenType::Pipe) {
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

    fn parse_bitwise_xor(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_bitwise_and()?;
        while self.match_token(TokenType::Caret) {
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

    fn parse_bitwise_and(&mut self) -> Result<AstNode, JsError> {
        let mut expr = self.parse_equality()?;
        while self.match_token(TokenType::Ampersand) {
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

    fn parse_equality(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_comparison(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_shift(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_additive(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_multiplicative(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_exponential(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_unary(&mut self) -> Result<AstNode, JsError> {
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
            self.parse_left_hand_side()
        }
    }

    fn parse_left_hand_side(&mut self) -> Result<AstNode, JsError> {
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

    fn finish_call(&mut self, callee: AstNode) -> Result<AstNode, JsError> {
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

    fn parse_primary(&mut self) -> Result<AstNode, JsError> {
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

    fn parse_function_expression(&mut self, is_async: bool) -> Result<AstNode, JsError> {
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

    fn parse_arrow_function(&mut self, is_async: bool) -> Result<AstNode, JsError> {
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

    // Helper methods
    fn match_token(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn match_tokens(&mut self, token_types: &[TokenType]) -> bool {
        for token_type in token_types {
            if self.check(*token_type) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek().token_type == token_type
        }
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len()
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn peek_next(&self) -> &Token {
        if self.current + 1 >= self.tokens.len() {
            &self.tokens[self.tokens.len() - 1] // Return last token if at end
        } else {
            &self.tokens[self.current + 1]
        }
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<String, JsError> {
        if self.check(token_type) {
            Ok(self.advance().lexeme.clone())
        } else {
            Err(JsError::new(message))
        }
    }

    fn consume_identifier(&mut self, message: &str) -> Result<String, JsError> {
        if self.check(TokenType::Identifier) {
            Ok(self.advance().lexeme.clone())
        } else {
            Err(JsError::new(message))
        }
    }

    fn check_recursion(&mut self) -> Result<(), JsError> {
        self.recursion_depth += 1;
        if self.recursion_depth > self.max_recursion_depth {
            return Err(JsError::new("Maximum recursion depth exceeded"));
        }
        Ok(())
    }

    // Additional parse methods for statements
    fn parse_expression_statement(&mut self) -> Result<AstNode, JsError> {
        let expr = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after expression")?;
        Ok(AstNode::ExpressionStatement(Box::new(expr)))
    }

    fn parse_if_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'if'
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

    fn parse_while_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'while'
        self.consume(TokenType::LeftParen, "Expected '(' after 'while'")?;
        let condition = Box::new(self.parse_expression()?);
        self.consume(TokenType::RightParen, "Expected ')' after condition")?;
        let body = Box::new(self.parse_statement()?);
        Ok(AstNode::WhileStatement { condition, body })
    }

    fn parse_for_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'for'
        self.consume(TokenType::LeftParen, "Expected '(' after 'for'")?;
        let init = if self.match_token(TokenType::Semicolon) {
            None
        } else if self.match_tokens(&[TokenType::Var, TokenType::Let, TokenType::Const]) {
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

    fn parse_return_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume 'return'
        let value = if !self.check(TokenType::Semicolon) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        self.consume(TokenType::Semicolon, "Expected ';' after return statement")?;
        Ok(AstNode::ReturnStatement(value))
    }

    fn parse_block_statement(&mut self) -> Result<AstNode, JsError> {
        self.advance(); // consume '{'
        let mut statements = Vec::new();
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }
        self.consume(TokenType::RightBrace, "Expected '}' after block")?;
        Ok(AstNode::BlockStatement(statements))
    }
}

/// Lexer Implementation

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
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,
    CaretEqual,
    AmpersandEqual,
    PipeEqual,
    LessLess,
    LessLessEqual,
    GreaterGreater,
    GreaterGreaterEqual,
    GreaterGreaterGreater,
    GreaterGreaterGreaterEqual,
    LogicalAnd,
    LogicalOr,
    StarStar,
    StarStarEqual,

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

pub struct Lexer {
    source: Vec<char>,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Lexer {
            source: source.chars().collect(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, JsError> {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token()?;
        }
        self.tokens.push(Token {
            token_type: TokenType::Eof,
            lexeme: "".to_string(),
            literal: None,
            line: self.line,
        });
        Ok(self.tokens.clone())
    }

    fn scan_token(&mut self) -> Result<(), JsError> {
        let c = self.advance();
        match c {
            '(' => self.add_token(TokenType::LeftParen),
            ')' => self.add_token(TokenType::RightParen),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            '[' => self.add_token(TokenType::LeftBracket),
            ']' => self.add_token(TokenType::RightBracket),
            ',' => self.add_token(TokenType::Comma),
            '.' => self.add_token(TokenType::Dot),
            ':' => self.add_token(TokenType::Colon),
            '-' => self.add_token(TokenType::Minus),
            '+' => self.add_token(TokenType::Plus),
            ';' => self.add_token(TokenType::Semicolon),
            '*' => {
                if self.match_char('*') {
                    if self.match_char('=') {
                        self.add_token(TokenType::StarStarEqual)
                    } else {
                        self.add_token(TokenType::StarStar)
                    }
                } else if self.match_char('=') {
                    self.add_token(TokenType::StarEqual)
                } else {
                    self.add_token(TokenType::Star)
                }
            }
            '%' => {
                if self.match_char('=') {
                    self.add_token(TokenType::PercentEqual)
                } else {
                    self.add_token(TokenType::Percent)
                }
            }
            '^' => {
                if self.match_char('=') {
                    self.add_token(TokenType::CaretEqual)
                } else {
                    self.add_token(TokenType::Caret)
                }
            }
            '&' => {
                if self.match_char('&') {
                    self.add_token(TokenType::LogicalAnd)
                } else if self.match_char('=') {
                    self.add_token(TokenType::AmpersandEqual)
                } else {
                    self.add_token(TokenType::Ampersand)
                }
            }
            '|' => {
                if self.match_char('|') {
                    self.add_token(TokenType::LogicalOr)
                } else if self.match_char('=') {
                    self.add_token(TokenType::PipeEqual)
                } else {
                    self.add_token(TokenType::Pipe)
                }
            }
            '!' => {
                if self.match_char('=') {
                    if self.match_char('=') {
                        self.add_token(TokenType::BangEqualEqual)
                    } else {
                        self.add_token(TokenType::BangEqual)
                    }
                } else {
                    self.add_token(TokenType::Bang)
                }
            }
            '=' => {
                if self.match_char('=') {
                    if self.match_char('=') {
                        self.add_token(TokenType::EqualEqualEqual)
                    } else {
                        self.add_token(TokenType::EqualEqual)
                    }
                } else if self.match_char('>') {
                    self.add_token(TokenType::EqualGreater)
                } else {
                    self.add_token(TokenType::Equal)
                }
            }
            '<' => {
                if self.match_char('<') {
                    if self.match_char('=') {
                        self.add_token(TokenType::LessLessEqual)
                    } else {
                        self.add_token(TokenType::LessLess)
                    }
                } else if self.match_char('=') {
                    self.add_token(TokenType::LessEqual)
                } else {
                    self.add_token(TokenType::Less)
                }
            }
            '>' => {
                if self.match_char('>') {
                    if self.match_char('>') {
                        if self.match_char('=') {
                            self.add_token(TokenType::GreaterGreaterGreaterEqual)
                        } else {
                            self.add_token(TokenType::GreaterGreaterGreater)
                        }
                    } else if self.match_char('=') {
                        self.add_token(TokenType::GreaterGreaterEqual)
                    } else {
                        self.add_token(TokenType::GreaterGreater)
                    }
                } else if self.match_char('=') {
                    self.add_token(TokenType::GreaterEqual)
                } else {
                    self.add_token(TokenType::Greater)
                }
            }
            '/' => {
                if self.match_char('/') {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                } else if self.match_char('=') {
                    self.add_token(TokenType::SlashEqual)
                } else {
                    self.add_token(TokenType::Slash)
                }
            }
            '~' => self.add_token(TokenType::Tilde),
            '?' => self.add_token(TokenType::Question),
            ' ' | '\r' | '\t' => {}
            '\n' => self.line += 1,
            '"' => self.string()?,
            '0'..='9' => self.number()?,
            'a'..='z' | 'A'..='Z' | '_' => self.identifier(),
            _ => return Err(JsError::new(&format!("Unexpected character: {}", c))),
        }
        Ok(())
    }

    fn identifier(&mut self) {
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            self.advance();
        }
        let text = self.source[self.start..self.current]
            .iter()
            .collect::<String>();
        let token_type = match text.as_str() {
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
        self.add_token_with_literal(token_type, text);
    }

    fn number(&mut self) -> Result<(), JsError> {
        while self.peek().is_ascii_digit() {
            self.advance();
        }
        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance();
            while self.peek().is_ascii_digit() {
                self.advance();
            }
        }
        let text = self.source[self.start..self.current]
            .iter()
            .collect::<String>();
        self.add_token_with_literal(TokenType::Number, text);
        Ok(())
    }

    fn string(&mut self) -> Result<(), JsError> {
        while self.peek() != '"' && !self.is_at_end() {
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }
        if self.is_at_end() {
            return Err(JsError::new("Unterminated string"));
        }
        self.advance();
        let value = self.source[self.start + 1..self.current - 1]
            .iter()
            .collect::<String>();
        self.add_token_with_literal(TokenType::String, value);
        Ok(())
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

    fn advance(&mut self) -> char {
        let c = self.source[self.current];
        self.current += 1;
        c
    }

    fn add_token(&mut self, token_type: TokenType) {
        let lexeme = self.source[self.start..self.current]
            .iter()
            .collect::<String>();
        self.tokens.push(Token {
            token_type,
            lexeme,
            literal: None,
            line: self.line,
        });
    }

    fn add_token_with_literal(&mut self, token_type: TokenType, literal: String) {
        let lexeme = self.source[self.start..self.current]
            .iter()
            .collect::<String>();
        self.tokens.push(Token {
            token_type,
            lexeme,
            literal: Some(literal),
            line: self.line,
        });
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }
}

/// Error Handling

/// JavaScript runtime error
#[derive(Clone, Debug)]
pub struct JsError {
    message: String,
    line: Option<usize>,
    column: Option<usize>,
}

impl JsError {
    pub fn new(message: &str) -> Self {
        JsError {
            message: message.to_string(),
            line: None,
            column: None,
        }
    }

    pub fn with_location(message: &str, line: usize, column: usize) -> Self {
        JsError {
            message: message.to_string(),
            line: Some(line),
            column: Some(column),
        }
    }
}

impl std::fmt::Display for JsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)?;
        if let (Some(line), Some(column)) = (self.line, self.column) {
            write!(f, " at line {}, column {}", line, column)?;
        }
        Ok(())
    }
}

impl std::error::Error for JsError {}

impl From<JsError> for Result<AstNode, JsError> {
    fn from(err: JsError) -> Self {
        Err(err)
    }
}
