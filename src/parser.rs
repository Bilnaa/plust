use crate::ast::{
    BinaryOperator, Expression, ExpressionKind, FunctionDeclaration, GameDeclaration, Import,
    LiteralValue, LogicalOperator, MatchCase, MatchPattern, Module, Phase, Program, Statement,
    StatementKind, UnaryOperator,
};
use crate::token::{Token, TokenKind};

const MAX_CALL_DEPTH: usize = 128;

#[derive(Debug, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

// Format commun des erreurs de parsing affichées (CLI et REPL) : `ligne:colonne: message`.
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

#[derive(Debug)]
pub struct ParsedFile {
    pub imports: Vec<Import>,
    pub statements: Vec<Statement>,
    pub functions: Vec<FunctionDeclaration>,
    pub game: Option<GameDeclaration>,
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    errors: Vec<ParseError>,
    open_braces: usize, // entier positif
    depth: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser {
            tokens,
            current: 0,
            errors: Vec::new(),
            open_braces: 0,
            depth: 0,
        }
    }

    /////////////////////////////
    //    PARSING STATEMENTS
    /////////////////////////////

    pub fn parse_file(mut self, allow_game: bool) -> Result<ParsedFile, Vec<ParseError>> {
        let mut statements = Vec::new();
        let mut functions = Vec::new();
        let mut imports = Vec::new();
        let mut seen_other = false;
        let mut game = None;
        let mut seen_game = false;
        let mut early_functions = Vec::new();
        while !self.is_at_end() {
            if self.check(TokenKind::Import) {
                let import = self.parse_with_recovery(|parser| {
                    parser.matches(TokenKind::Import);
                    parser.parse_import_declaration()
                });
                if let Some(import) = import {
                    if seen_other {
                        self.errors.push(ParseError {
                            message: "Imports must appear at the top of the file.".to_string(),
                            line: import.line,
                            column: import.column,
                        })
                    }
                    imports.push(import);
                }
            } else if allow_game && self.check(TokenKind::Game) {
                let (line, column) = (self.peek().line, self.peek().column);
                let already_seen = seen_game;
                seen_game = true;
                let declaration = self.parse_with_recovery(|parser| {
                    parser.matches(TokenKind::Game);
                    parser.parse_game_declaration()
                });
                if let Some(declaration) = declaration {
                    if already_seen {
                        self.errors.push(ParseError {
                            message: "Only one game declaration is allowed.".to_string(),
                            line,
                            column,
                        });
                    } else {
                        game = Some(declaration);
                    }
                }
                seen_other = true;
            } else if self.check(TokenKind::Fun) {
                let function = self.parse_with_recovery(|parser| {
                    parser.matches(TokenKind::Fun);
                    parser.parse_function_declaration()
                });
                if let Some(function) = function {
                    if allow_game && !seen_game {
                        early_functions.push((function.line, function.column));
                    }
                    functions.push(function);
                }
                seen_other = true;
            } else {
                if let Some(statement) = self.parse_with_recovery(Self::parse_statement) {
                    statements.push(statement);
                }
                seen_other = true;
            }
        }
        if seen_game {
            for (line, column) in early_functions {
                self.errors.push(ParseError {
                    message: "Functions must be declared after the game declaration.".to_string(),
                    line,
                    column,
                });
            }
        }
        if self.errors.is_empty() {
            Ok(ParsedFile {
                imports,
                statements,
                functions,
                game,
            })
        } else {
            Err(self.errors)
        }
    }

    pub fn parse(self) -> Result<Program, Vec<ParseError>> {
        let ParsedFile {
            imports,
            statements,
            functions,
            game,
        } = self.parse_file(true)?;
        let mut errors = Vec::new();
        for statement in &statements {
            errors.push(ParseError {
                message:
                    "Only imports, a game declaration and functions are allowed at the top level."
                        .to_string(),
                line: statement.line,
                column: statement.column,
            });
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let Some(game) = game else {
            return Err(vec![ParseError {
                message: "Missing game declaration.".to_string(),
                line: 1,
                column: 1,
            }]);
        };
        Ok(Program {
            imports,
            game,
            functions,
        })
    }

    pub fn parse_module(self) -> Result<Module, Vec<ParseError>> {
        let ParsedFile {
            imports,
            statements,
            functions,
            ..
        } = self.parse_file(false)?;
        let mut errors = Vec::new();
        for statement in &statements {
            errors.push(ParseError {
                message: "Only imports and functions are allowed in a module.".to_string(),
                line: statement.line,
                column: statement.column,
            });
        }

        if errors.is_empty() {
            Ok(Module { imports, functions })
        } else {
            Err(errors)
        }
    }

    fn parse_with_recovery<T>(
        &mut self,
        parse_fn: impl FnOnce(&mut Self) -> Result<T, ParseError>,
    ) -> Option<T> {
        let before = self.current;
        let depth = self.open_braces;
        let result = match parse_fn(self) {
            Ok(value) => Some(value),
            Err(error) => {
                self.errors.push(error);
                self.synchronize(depth);
                None
            }
        };
        if self.current == before {
            self.advance();
        }
        result
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        self.nested("Statement too deeply nested.", Self::parse_statement_inner)
    }

    fn parse_statement_inner(&mut self) -> Result<Statement, ParseError> {
        if self.matches(TokenKind::Var) {
            self.parse_var_declaration()
        } else if self.matches(TokenKind::LeftBrace) {
            self.parse_block()
        } else if self.matches(TokenKind::While) {
            self.parse_while_statement()
        } else if self.matches(TokenKind::For) {
            self.parse_for_statement()
        } else if self.matches(TokenKind::If) {
            self.parse_if_statement()
        } else if self.matches(TokenKind::Return) {
            self.parse_return_statement()
        } else if self.matches(TokenKind::Fun) {
            let function = self.parse_function_declaration()?;
            Err(ParseError { message: "Expect expression. Found 'fun' (function declarations are only allowed at the top level).".to_string(),
                line: function.line,
                column: function.column })
        } else {
            self.parse_expression_statement()
        }
    }

    fn parse_var_declaration(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        let name = self
            .consume(TokenKind::Identifier, "Expect variable name.")?
            .lexeme
            .clone();

        let initializer = if self.matches(TokenKind::Equal) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.consume(
            TokenKind::Semicolon,
            "Expect ';' after variable declaration.",
        )?;

        Ok(Statement {
            kind: StatementKind::Var { name, initializer },
            line,
            column,
        })
    }

    fn parse_block_body(&mut self) -> Result<Vec<Statement>, ParseError> {
        let mut body = Vec::new();

        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            if let Some(statement) = self.parse_with_recovery(Self::parse_statement) {
                body.push(statement);
            }
        }
        self.consume(TokenKind::RightBrace, "Expect '}' after block.")?;
        Ok(body)
    }

    fn parse_block(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        let body = self.parse_block_body()?;

        Ok(Statement {
            kind: StatementKind::Block { statements: body },
            line,
            column,
        })
    }

    fn parse_while_statement(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        self.consume(TokenKind::LeftParen, "Expect '(' after while.")?;

        let condition = self.parse_expression()?;

        self.consume(TokenKind::RightParen, "Expect ')' after condition.")?;

        let body = self.parse_statement()?;

        Ok(Statement {
            kind: StatementKind::While {
                condition,
                body: Box::new(body),
            },
            line,
            column,
        })
    }

    fn parse_for_statement(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        self.consume(TokenKind::LeftParen, "Expect '(' after for.")?;

        let variable = self
            .consume(TokenKind::Identifier, "Expect variable name in for.")?
            .lexeme
            .clone();

        self.consume(TokenKind::In, "Expect 'in' after for variable.")?;

        let iterable = self.parse_expression()?;

        self.consume(TokenKind::RightParen, "Expect ')' after for iterable.")?;

        let body = self.parse_statement()?;

        Ok(Statement {
            kind: StatementKind::For {
                variable,
                iterable,
                body: Box::new(body),
            },
            line,
            column,
        })
    }

    fn parse_if_statement(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        self.consume(TokenKind::LeftParen, "Expect '(' after if.")?;

        let condition = self.parse_expression()?;

        self.consume(TokenKind::RightParen, "Expect ')' after condition.")?;

        let then_branch = self.parse_statement()?;
        let else_branch = if self.matches(TokenKind::Else) {
            Some(Box::new(self.parse_statement()?))
        } else {
            None
        };

        Ok(Statement {
            kind: StatementKind::If {
                condition,
                then_branch: Box::new(then_branch),
                else_branch,
            },
            line,
            column,
        })
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        let value = if self.check(TokenKind::Semicolon) {
            None
        } else {
            Some(self.parse_expression()?)
        };
        self.consume(TokenKind::Semicolon, "Expect ';' after return value.")?;

        Ok(Statement {
            kind: StatementKind::Return { value },
            line,
            column,
        })
    }

    fn parse_function_declaration(&mut self) -> Result<FunctionDeclaration, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        let name = self
            .consume(TokenKind::Identifier, "Expect function name.")?
            .lexeme
            .clone();

        self.consume(TokenKind::LeftParen, "Expect '(' after function name.")?;

        let mut parameters = Vec::new();

        if !self.check(TokenKind::RightParen) {
            loop {
                let parameter = self
                    .consume(TokenKind::Identifier, "Expect function parameter.")?
                    .lexeme
                    .clone();
                parameters.push(parameter);
                if !self.matches(TokenKind::Comma) {
                    break;
                }
            }
        }

        self.consume(TokenKind::RightParen, "Expect ')' after parameters.")?;
        self.consume(TokenKind::LeftBrace, "Expect '{' after function.")?;

        let body = self.parse_block_body()?;
        Ok(FunctionDeclaration {
            name,
            parameters,
            body,
            line,
            column,
        })
    }

    fn duplicate_phase(phase: &str, game: &str, token: &Token) -> ParseError {
        ParseError {
            message: format!("Duplicate '{phase}' phase in game '{game}'."),
            line: token.line,
            column: token.column,
        }
    }

    fn parse_game_declaration(&mut self) -> Result<GameDeclaration, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        let name = self
            .consume(TokenKind::Identifier, "Expect game name.")?
            .lexeme
            .clone();

        self.consume(TokenKind::LeftBrace, "Expect '{' after game name.")?;

        let mut setup = None;
        let mut input = None;
        let mut rules = None;
        let mut play = None;
        let mut end = None;

        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            let token = self.advance().clone();
            match token.kind {
                TokenKind::Setup => {
                    if setup.is_some() {
                        return Err(Self::duplicate_phase("setup", &name, &token));
                    }
                    setup = Some(self.parse_phase("setup", false)?.body);
                }
                TokenKind::Input => {
                    if input.is_some() {
                        return Err(Self::duplicate_phase("input", &name, &token));
                    }
                    input = Some(self.parse_phase("input", false)?.body);
                }
                TokenKind::Rules => {
                    if rules.is_some() {
                        return Err(Self::duplicate_phase("rules", &name, &token));
                    }
                    rules = Some(self.parse_phase("rules", true)?);
                }
                TokenKind::Play => {
                    if play.is_some() {
                        return Err(Self::duplicate_phase("play", &name, &token));
                    }
                    play = Some(self.parse_phase("play", true)?);
                }
                TokenKind::End => {
                    if end.is_some() {
                        return Err(Self::duplicate_phase("end", &name, &token));
                    }
                    end = Some(self.parse_phase("end", true)?);
                }
                _ => {
                    return Err(ParseError {
                        message: format!("Invalid phase in game '{name}'."),
                        line,
                        column,
                    });
                }
            }
        }
        self.consume(TokenKind::RightBrace, "Expect '}' after game phases.")?;

        let setup = setup.ok_or_else(|| ParseError {
            message: format!("Missing required 'setup' phase in game '{name}'."),
            line,
            column,
        })?;
        let input = input.ok_or_else(|| ParseError {
            message: format!("Missing required 'input' phase in game '{name}'."),
            line,
            column,
        })?;
        let play = play.ok_or_else(|| ParseError {
            message: format!("Missing required 'play' phase in game '{name}'."),
            line,
            column,
        })?;
        let end = end.ok_or_else(|| ParseError {
            message: format!("Missing required 'end' phase in game '{name}'."),
            line,
            column,
        })?;
        Ok(GameDeclaration {
            name,
            setup,
            input,
            rules,
            play,
            end,
        })
    }

    fn parse_phase(&mut self, name: &str, allows_parameter: bool) -> Result<Phase, ParseError> {
        let parameter = if allows_parameter && self.matches(TokenKind::LeftParen) {
            let parameter = self
                .consume(TokenKind::Identifier, "Expect phase parameter.")?
                .lexeme
                .clone();
            self.consume(TokenKind::RightParen, "Expect ')' after phase parameter.")?;
            Some(parameter)
        } else {
            None
        };
        self.consume(
            TokenKind::LeftBrace,
            &format!("Expect '{{' after '{name}' phase."),
        )?;
        let body = self.parse_block_body()?;
        Ok(Phase { parameter, body })
    }

    fn parse_import_declaration(&mut self) -> Result<Import, ParseError> {
        let (line, column) = (self.previous().line, self.previous().column);
        let (path_line, path_column) = (self.peek().line, self.peek().column);
        let path = self
            .consume(TokenKind::String, "Expect import path.")?
            .lexeme
            .clone();
        if path.is_empty() {
            return Err(ParseError {
                message: "Import path cannot be empty.".to_string(),
                line: path_line,
                column: path_column,
            });
        }
        if path.ends_with(".plust") {
            return Err(ParseError {
                message: "Import path must not include the '.plust' extension.".to_string(),
                line: path_line,
                column: path_column,
            });
        }

        self.consume(TokenKind::Semicolon, "Expect ';' after import path.")?;
        Ok(Import { path, line, column })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let expr = self.parse_expression()?;
        let (line, column) = (expr.line, expr.column);
        self.consume(TokenKind::Semicolon, "Expect ';' after expression.")?;
        Ok(Statement {
            kind: StatementKind::Expression { expression: expr },
            line,
            column,
        })
    }

    /////////////////////////////
    //    PARSING EXPRESSIONS
    /////////////////////////////

    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        self.nested("Expression too deeply nested.", Self::parse_assignment)
    }

    // Chaque descente récursive (expression, opérateur unaire, instruction) passe ici :
    // au-delà de MAX_CALL_DEPTH, on renvoie une ParseError au lieu de déborder la pile.
    fn nested<T>(
        &mut self,
        message: &str,
        parse: impl FnOnce(&mut Self) -> Result<T, ParseError>,
    ) -> Result<T, ParseError> {
        if self.depth > MAX_CALL_DEPTH {
            let token = self.previous();
            return Err(ParseError {
                message: message.to_string(),
                line: token.line,
                column: token.column,
            });
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn parse_assignment(&mut self) -> Result<Expression, ParseError> {
        let expr = self.parse_binary(0)?;
        if !self.matches(TokenKind::Equal) {
            return Ok(expr);
        }

        let value = self.parse_expression()?;
        let (line, column) = (expr.line, expr.column);
        let kind = match expr.kind {
            ExpressionKind::Variable { name } => ExpressionKind::VariableAssignment {
                name,
                value: Box::new(value),
            },
            ExpressionKind::PropertyGet { object, name } => ExpressionKind::PropertySet {
                object,
                name,
                value: Box::new(value),
            },
            _ => {
                return Err(ParseError {
                    message: "Invalid assignment target.".to_string(),
                    line,
                    column,
                });
            }
        };

        Ok(Expression { kind, line, column })
    }

    fn parse_match(&mut self, line: usize, column: usize) -> Result<Expression, ParseError> {
        self.consume(TokenKind::LeftParen, "Expect '(' after 'match'.")?;
        let subject = self.parse_expression()?;
        self.consume(TokenKind::RightParen, "Expect ')' after match subject.")?;
        self.consume(TokenKind::LeftBrace, "Expect '{' before match cases.")?;
        let mut cases = Vec::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            cases.push(self.parse_match_case()?);
        }
        self.consume(TokenKind::RightBrace, "Expect '}' after match cases.")?;
        Ok(Expression {
            kind: ExpressionKind::Match {
                subject: Box::new(subject),
                cases,
            },
            line,
            column,
        })
    }

    fn parse_match_case(&mut self) -> Result<MatchCase, ParseError> {
        self.consume(TokenKind::Case, "Expect 'case' in match.")?;
        let pattern = self.parse_match_pattern()?;
        let guard = if self.matches(TokenKind::If) {
            Some(self.parse_expression()?)
        } else {
            None
        };
        self.consume(TokenKind::FatArrow, "Expect '=>' after match pattern.")?;
        let result = self.parse_expression()?;
        Ok(MatchCase {
            pattern,
            guard,
            result,
        })
    }

    fn parse_match_pattern(&mut self) -> Result<MatchPattern, ParseError> {
        let first = self.parse_atomic_pattern()?;
        if !self.check(TokenKind::Pipe) {
            return Ok(first);
        }
        let mut values = vec![first];
        while self.matches(TokenKind::Pipe) {
            values.push(self.parse_atomic_pattern()?);
        }
        Ok(MatchPattern::Or { values })
    }

    // Un motif n'est pas une expression : seulement un littéral, `_` ou une liaison.
    fn parse_atomic_pattern(&mut self) -> Result<MatchPattern, ParseError> {
        let token = self.peek();
        let (kind, lexeme, line, column) = (
            token.kind.clone(),
            token.lexeme.clone(),
            token.line,
            token.column,
        );

        let value = match kind {
            TokenKind::Int => int_literal(&lexeme, line, column)?,
            TokenKind::Float => float_literal(&lexeme, line, column)?,
            TokenKind::String => LiteralValue::String(lexeme),
            TokenKind::True => LiteralValue::Boolean(true),
            TokenKind::False => LiteralValue::Boolean(false),
            TokenKind::Null => LiteralValue::Null,
            TokenKind::Underscore => {
                self.advance();
                return Ok(MatchPattern::Default);
            }
            TokenKind::Identifier => {
                self.advance();
                return Ok(MatchPattern::Binding { name: lexeme });
            }
            // `case -1` : littéraux négatifs interdits dans les motifs (DECISIONS.md).
            TokenKind::Minus => {
                return Err(ParseError {
                    message: "Negative literals are not allowed in match patterns.".to_string(),
                    line,
                    column,
                });
            }
            _ => {
                return Err(ParseError {
                    message: format!("Expect pattern. Found {}.", describe(self.peek())),
                    line,
                    column,
                });
            }
        };

        self.advance();
        Ok(MatchPattern::Literal { value })
    }

    fn parse_binary(&mut self, min_power: u8) -> Result<Expression, ParseError> {
        let mut expr = self.parse_postfix()?;
        while let Some(token_power) = binding_power(&self.peek().kind) {
            if token_power <= min_power {
                break;
            } else {
                let op = self.advance().clone();
                let right = self.parse_binary(token_power)?;
                let line = expr.line;
                let column = expr.column;
                expr = Expression {
                    kind: build_node(&op.kind, expr, right),
                    line,
                    column,
                };
            }
        }
        Ok(expr)
    }

    // Suffixes d'une expression primaire : appel `f(1, 2)` et accès `board.show`.
    // Ils se chaînent (`board.get(1, 2).row`), d'où la boucle.
    fn parse_postfix(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_primary()?;

        loop {
            match self.peek().kind {
                TokenKind::LeftParen => {
                    self.advance();
                    let arguments = self
                        .parse_expressions(TokenKind::RightParen, "Expect ')' after arguments.")?;
                    let (line, column) = (expr.line, expr.column);
                    expr = Expression {
                        kind: ExpressionKind::FunctionCall {
                            callee: Box::new(expr),
                            arguments,
                        },
                        line,
                        column,
                    };
                }
                TokenKind::Dot => {
                    self.advance();
                    let name = self
                        .consume(TokenKind::Identifier, "Expect property name after '.'.")?
                        .lexeme
                        .clone();
                    let (line, column) = (expr.line, expr.column);
                    expr = Expression {
                        kind: ExpressionKind::PropertyGet {
                            object: Box::new(expr),
                            name,
                        },
                        line,
                        column,
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    // Expressions séparées par des virgules, sans le délimiteur fermant (arguments,
    // éléments de tableau). Une liste vide est acceptée : `f()` et `[]`.
    fn parse_expressions(
        &mut self,
        closing: TokenKind,
        message: &str,
    ) -> Result<Vec<Expression>, ParseError> {
        let mut expressions = Vec::new();
        if self.peek().kind != closing {
            loop {
                expressions.push(self.parse_expression()?);
                if !self.matches(TokenKind::Comma) {
                    break;
                }
            }
        }
        self.consume(closing, message)?;
        Ok(expressions)
    }

    fn parse_primary(&mut self) -> Result<Expression, ParseError> {
        // Look at the token first (peek) and only consume it (advance) when it starts an expression:
        // on Eof, advance() would return the previous token, and previous() would underflow on an empty source
        let token = self.peek();
        let (kind, lexeme, line, column) = (
            token.kind.clone(),
            token.lexeme.clone(),
            token.line,
            token.column,
        );

        let value = match kind {
            TokenKind::Int => int_literal(&lexeme, line, column)?,
            TokenKind::Float => float_literal(&lexeme, line, column)?,
            TokenKind::String => LiteralValue::String(lexeme),
            TokenKind::True => LiteralValue::Boolean(true),
            TokenKind::False => LiteralValue::Boolean(false),
            TokenKind::Null => LiteralValue::Null,
            TokenKind::Identifier => {
                self.advance();
                return Ok(Expression {
                    kind: ExpressionKind::Variable { name: lexeme },
                    line,
                    column,
                });
            }
            TokenKind::Minus => {
                self.advance();
                let right = self.nested("Expression too deeply nested.", |p| p.parse_binary(70))?;
                return Ok(Expression {
                    kind: ExpressionKind::Unary {
                        operator: UnaryOperator::Negate,
                        right: Box::new(right),
                    },
                    line,
                    column,
                });
            }
            TokenKind::Not => {
                self.advance();
                let right = self.nested("Expression too deeply nested.", |p| p.parse_binary(70))?;
                return Ok(Expression {
                    kind: ExpressionKind::Unary {
                        operator: UnaryOperator::Not,
                        right: Box::new(right),
                    },
                    line,
                    column,
                });
            }
            TokenKind::Match => {
                self.advance();
                return self.parse_match(line, column);
            }
            TokenKind::LeftBracket => {
                self.advance();
                let values = self.parse_expressions(
                    TokenKind::RightBracket,
                    "Expect ']' after array elements.",
                )?;
                return Ok(Expression {
                    kind: ExpressionKind::Array { values },
                    line,
                    column,
                });
            }
            TokenKind::LeftParen => {
                self.advance();
                let inner = self.parse_expression()?;
                self.consume(TokenKind::RightParen, "Expect ')' after expression.")?;
                return Ok(inner);
            }
            _ => {
                return Err(ParseError {
                    message: format!("Expect expression. Found {}.", describe(self.peek())),
                    line,
                    column,
                });
            }
        };

        self.advance();
        Ok(Expression {
            kind: ExpressionKind::Literal { value },
            line,
            column,
        })
    }

    /////////////////////////////
    //    UTILS
    /////////////////////////////

    fn synchronize(&mut self, depth: usize) {
        while !self.is_at_end() {
            match self.peek().kind {
                TokenKind::Var
                | TokenKind::If
                | TokenKind::Return
                | TokenKind::While
                | TokenKind::For
                | TokenKind::Import
                | TokenKind::Fun => return,
                TokenKind::RightBrace if self.open_braces <= depth => return,
                _ => {}
            }
            if self.advance().kind == TokenKind::Semicolon {
                return;
            }
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    // Last consumed token. Only call it after a successful advance/matches/consume (current >= 1)
    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn is_at_end(&self) -> bool {
        self.peek().kind == TokenKind::Eof
    }

    // Returns the current token and moves past it. On Eof, stays on Eof and returns it
    fn advance(&mut self) -> &Token {
        let index = self.current;
        if !self.is_at_end() {
            self.current += 1;
            match self.tokens[index].kind {
                TokenKind::LeftBrace => self.open_braces += 1,
                TokenKind::RightBrace => self.open_braces = self.open_braces.saturating_sub(1),
                _ => {}
            }
        }
        &self.tokens[index]
    }

    fn check(&self, kind: TokenKind) -> bool {
        // Check if the current token matches the given token type. DOES NOT advance the parser.
        if self.is_at_end() {
            return false;
        }
        self.peek().kind == kind
    }

    fn matches(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            return true;
        }
        false
    }

    fn consume(&mut self, kind: TokenKind, error_message: &str) -> Result<&Token, ParseError> {
        if self.check(kind) {
            return Ok(self.advance());
        }
        Err(ParseError {
            message: format!("{} Found {}.", error_message, describe(self.peek())),
            line: self.peek().line,
            column: self.peek().column,
        })
    }
}

fn binding_power(kind: &TokenKind) -> Option<u8> {
    match kind {
        TokenKind::Or => Some(10),
        TokenKind::And => Some(20),
        TokenKind::EqualEqual | TokenKind::BangEqual => Some(30),
        TokenKind::Greater | TokenKind::GreaterEqual | TokenKind::Less | TokenKind::LessEqual => {
            Some(40)
        }
        TokenKind::Minus | TokenKind::Plus => Some(50),
        TokenKind::Percent | TokenKind::Slash | TokenKind::Star => Some(60),
        _ => None,
    }
}

fn build_node(operator: &TokenKind, left: Expression, right: Expression) -> ExpressionKind {
    match operator {
        TokenKind::Plus => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Add,
            right: Box::new(right),
        },
        TokenKind::Minus => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Sub,
            right: Box::new(right),
        },
        TokenKind::Star => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Mul,
            right: Box::new(right),
        },
        TokenKind::Slash => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Div,
            right: Box::new(right),
        },
        TokenKind::Percent => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Mod,
            right: Box::new(right),
        },
        TokenKind::EqualEqual => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Equal,
            right: Box::new(right),
        },
        TokenKind::BangEqual => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::NotEqual,
            right: Box::new(right),
        },
        TokenKind::Less => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Less,
            right: Box::new(right),
        },
        TokenKind::LessEqual => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::LessEqual,
            right: Box::new(right),
        },
        TokenKind::Greater => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::Greater,
            right: Box::new(right),
        },
        TokenKind::GreaterEqual => ExpressionKind::Binary {
            left: Box::new(left),
            operator: BinaryOperator::GreaterEqual,
            right: Box::new(right),
        },
        TokenKind::Or => ExpressionKind::Logical {
            left: Box::new(left),
            operator: LogicalOperator::Or,
            right: Box::new(right),
        },
        TokenKind::And => ExpressionKind::Logical {
            left: Box::new(left),
            operator: LogicalOperator::And,
            right: Box::new(right),
        },
        _ => unreachable!(),
    }
}

fn int_literal(lexeme: &str, line: usize, column: usize) -> Result<LiteralValue, ParseError> {
    lexeme
        .parse::<i64>()
        .map(LiteralValue::Int)
        .map_err(|_| ParseError {
            message: format!("Invalid number '{}'.", lexeme),
            line,
            column,
        })
}

fn float_literal(lexeme: &str, line: usize, column: usize) -> Result<LiteralValue, ParseError> {
    let value = lexeme.parse::<f64>().map_err(|_| ParseError {
        message: format!("Invalid number '{}'.", lexeme),
        line,
        column,
    })?;
    if !value.is_finite() {
        return Err(ParseError {
            message: format!("Number out of range '{}'.", lexeme),
            line,
            column,
        });
    }
    Ok(LiteralValue::Float(value))
}

fn describe(token: &Token) -> String {
    if token.kind == TokenKind::Eof {
        "end of file".to_string()
    } else {
        format!("'{}'", token.lexeme)
    }
}

#[cfg(test)]
mod tests;
