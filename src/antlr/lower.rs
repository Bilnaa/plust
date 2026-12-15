use std::rc::Rc;

use antlr4rust::parser_rule_context::ParserRuleContext;
use antlr4rust::token::Token;
use antlr4rust::tree::{ParseTree, TerminalNode};

use crate::antlr::PlustParseError;
use crate::antlr::generated::plustparser::*;
use crate::ast::{
    BinaryOperator, Expression, ExpressionKind, FunctionDeclaration, GameDeclaration, Import,
    LiteralValue, LogicalOperator, MatchCase, MatchPattern, Module, Phase, Program, Statement,
    StatementKind, UnaryOperator,
};

fn start_pos<'input, C: ParserRuleContext<'input>>(ctx: &C) -> (usize, usize) {
    let tok = ctx.start();
    (tok.get_line() as usize, (tok.get_column() + 1) as usize)
}

fn error_at(pos: (usize, usize), message: impl Into<String>) -> PlustParseError {
    PlustParseError {
        message: message.into(),
        line: pos.0,
        column: pos.1,
    }
}

fn strip_quotes(text: &str) -> String {
    text.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(text)
        .to_string()
}

fn parse_int<'input>(
    node: &TerminalNode<'input, PlustParserContextType>,
) -> Result<i64, PlustParseError> {
    let text = node.get_text();
    let tok = &node.symbol;
    text.parse::<i64>().map_err(|_| PlustParseError {
        message: format!("Invalid number '{}'.", text),
        line: tok.get_line() as usize,
        column: (tok.get_column() + 1) as usize,
    })
}

fn parse_float<'input>(
    node: &TerminalNode<'input, PlustParserContextType>,
) -> Result<f64, PlustParseError> {
    let text = node.get_text();
    let tok = &node.symbol;
    let value = text.parse::<f64>().map_err(|_| PlustParseError {
        message: format!("Invalid number '{}'.", text),
        line: tok.get_line() as usize,
        column: (tok.get_column() + 1) as usize,
    })?;
    // Même règle que `src/parser.rs` : un littéral non fini (`1e400`) est refusé, pour que
    // l'oracle et le parser bootstrap acceptent exactement les mêmes programmes.
    if !value.is_finite() {
        return Err(PlustParseError {
            message: format!("Number out of range '{}'.", text),
            line: tok.get_line() as usize,
            column: (tok.get_column() + 1) as usize,
        });
    }
    Ok(value)
}

pub fn lower_program(ctx: &ProgramContextAll) -> Result<Program, PlustParseError> {
    let mut imports = Vec::new();
    for imp_ctx in ctx.importDecl_all() {
        imports.push(lower_import(&imp_ctx)?);
    }
    let game_ctx = ctx
        .gameDeclaration()
        .ok_or_else(|| error_at(start_pos(ctx), "Missing game declaration."))?;
    let game = lower_game(&game_ctx)?;

    let mut functions = Vec::new();
    for fn_ctx in ctx.functionDeclaration_all() {
        functions.push(lower_function(&fn_ctx)?);
    }

    Ok(Program {
        imports,
        game,
        functions,
    })
}

fn lower_import(ctx: &ImportDeclContextAll) -> Result<Import, PlustParseError> {
    let pos = start_pos(ctx);
    let node = ctx
        .STRING()
        .ok_or_else(|| error_at(pos, "Missing path name."))?;
    let path = strip_quotes(&node.get_text());
    if path.is_empty() {
        let token = &node.symbol;
        return Err(error_at(
            (token.get_line() as usize, (token.get_column() + 1) as usize),
            "Import path cannot be empty.",
        ));
    }
    if path.ends_with(".plust") {
        let token = &node.symbol;
        return Err(error_at(
            (token.get_line() as usize, (token.get_column() + 1) as usize),
            "Import path must not include the '.plust' extension.",
        ));
    }
    Ok(Import {
        path,
        line: pos.0,
        column: pos.1,
    })
}

pub fn lower_module(ctx: &ModuleContextAll) -> Result<Module, PlustParseError> {
    let mut imports = Vec::new();
    for imp_ctx in ctx.importDecl_all() {
        imports.push(lower_import(&imp_ctx)?);
    }

    let mut functions = Vec::new();
    for fn_ctx in ctx.functionDeclaration_all() {
        functions.push(lower_function(&fn_ctx)?);
    }

    Ok(Module { imports, functions })
}

fn lower_game(ctx: &GameDeclarationContextAll) -> Result<GameDeclaration, PlustParseError> {
    let pos = start_pos(ctx);
    let name = ctx
        .IDENTIFIER()
        .ok_or_else(|| error_at(pos, "Missing game name."))?
        .get_text();

    let mut setup: Option<Vec<Statement>> = None;
    let mut input: Option<Vec<Statement>> = None;
    let mut rules: Option<Phase> = None;
    let mut play: Option<Phase> = None;
    let mut end: Option<Phase> = None;

    for phase_ctx in ctx.phase_all() {
        match &*phase_ctx {
            PhaseContextAll::SetupPhaseContext(c) => {
                if setup.is_some() {
                    return Err(error_at(
                        start_pos(c),
                        format!("Duplicate 'setup' phase in game '{}'.", name),
                    ));
                }
                let block = c
                    .block()
                    .ok_or_else(|| error_at(start_pos(c), "Missing block in 'setup' phase."))?;
                setup = Some(lower_block_statements(&block)?);
            }
            PhaseContextAll::InputPhaseContext(c) => {
                if input.is_some() {
                    return Err(error_at(
                        start_pos(c),
                        format!("Duplicate 'input' phase in game '{}'.", name),
                    ));
                }
                let block = c
                    .block()
                    .ok_or_else(|| error_at(start_pos(c), "Missing block in 'input' phase."))?;
                input = Some(lower_block_statements(&block)?);
            }
            PhaseContextAll::RulesPhaseContext(c) => {
                if rules.is_some() {
                    return Err(error_at(
                        start_pos(c),
                        format!("Duplicate 'rules' phase in game '{}'.", name),
                    ));
                }
                let block = c
                    .block()
                    .ok_or_else(|| error_at(start_pos(c), "Missing block in 'rules' phase."))?;
                rules = Some(Phase {
                    parameter: c.IDENTIFIER().map(|id| id.get_text()),
                    body: lower_block_statements(&block)?,
                });
            }
            PhaseContextAll::PlayPhaseContext(c) => {
                if play.is_some() {
                    return Err(error_at(
                        start_pos(c),
                        format!("Duplicate 'play' phase in game '{}'.", name),
                    ));
                }
                let block = c
                    .block()
                    .ok_or_else(|| error_at(start_pos(c), "Missing block in 'play' phase."))?;
                play = Some(Phase {
                    parameter: c.IDENTIFIER().map(|id| id.get_text()),
                    body: lower_block_statements(&block)?,
                });
            }
            PhaseContextAll::EndPhaseContext(c) => {
                if end.is_some() {
                    return Err(error_at(
                        start_pos(c),
                        format!("Duplicate 'end' phase in game '{}'.", name),
                    ));
                }
                let block = c
                    .block()
                    .ok_or_else(|| error_at(start_pos(c), "Missing block in 'end' phase."))?;
                end = Some(Phase {
                    parameter: c.IDENTIFIER().map(|id| id.get_text()),
                    body: lower_block_statements(&block)?,
                });
            }
            PhaseContextAll::Error(_) => {
                return Err(error_at(pos, format!("Invalid phase in game '{}'.", name)));
            }
        }
    }

    let setup = setup.ok_or_else(|| {
        error_at(
            pos,
            format!("Missing required 'setup' phase in game '{}'.", name),
        )
    })?;
    let input = input.ok_or_else(|| {
        error_at(
            pos,
            format!("Missing required 'input' phase in game '{}'.", name),
        )
    })?;
    let play = play.ok_or_else(|| {
        error_at(
            pos,
            format!("Missing required 'play' phase in game '{}'.", name),
        )
    })?;
    let end = end.ok_or_else(|| {
        error_at(
            pos,
            format!("Missing required 'end' phase in game '{}'.", name),
        )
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

fn lower_function(
    ctx: &FunctionDeclarationContextAll,
) -> Result<FunctionDeclaration, PlustParseError> {
    let (line, column) = start_pos(ctx);
    let name = ctx
        .IDENTIFIER()
        .ok_or_else(|| error_at((line, column), "Missing function name."))?
        .get_text();

    let parameters = match ctx.parameters() {
        Some(params) => {
            // `IDENTIFIER_all()` d'antlr4rust renvoie tous les TerminalNode (virgules incluses)
            let mut names = Vec::new();
            let mut i = 0;
            while let Some(id) = params.IDENTIFIER(i) {
                names.push(id.get_text());
                i += 1;
            }
            names
        }
        None => Vec::new(),
    };

    let block = ctx
        .block()
        .ok_or_else(|| error_at((line, column), "Missing function body."))?;
    let body = lower_block_statements(&block)?;

    Ok(FunctionDeclaration {
        name,
        parameters,
        body,
        line,
        column,
    })
}

fn lower_block_statements(ctx: &BlockContextAll) -> Result<Vec<Statement>, PlustParseError> {
    let mut statements = Vec::new();
    for stmt_ctx in ctx.statement_all() {
        statements.push(lower_statement(&stmt_ctx)?);
    }
    Ok(statements)
}

fn lower_statement(ctx: &StatementContextAll) -> Result<Statement, PlustParseError> {
    match ctx {
        StatementContextAll::VarStatementContext(c) => {
            let (line, column) = start_pos(c);
            let name = c
                .IDENTIFIER()
                .ok_or_else(|| error_at((line, column), "Missing variable name."))?
                .get_text();
            let initializer = c.expr().map(|e| lower_expr(&e)).transpose()?;
            Ok(Statement {
                kind: StatementKind::Var { name, initializer },
                line,
                column,
            })
        }
        StatementContextAll::IfStatementContext(c) => {
            let (line, column) = start_pos(c);
            let cond_ctx = c
                .expr()
                .ok_or_else(|| error_at((line, column), "Missing if condition."))?;
            let condition = lower_expr(&cond_ctx)?;
            let then_ctx = c
                .statement(0)
                .ok_or_else(|| error_at((line, column), "Missing if branch."))?;
            let then_branch = Box::new(lower_statement(&then_ctx)?);
            let else_branch = c
                .statement(1)
                .map(|s| lower_statement(&s).map(Box::new))
                .transpose()?;
            Ok(Statement {
                kind: StatementKind::If {
                    condition,
                    then_branch,
                    else_branch,
                },
                line,
                column,
            })
        }
        StatementContextAll::WhileStatementContext(c) => {
            let (line, column) = start_pos(c);
            let cond_ctx = c
                .expr()
                .ok_or_else(|| error_at((line, column), "Missing while condition."))?;
            let condition = lower_expr(&cond_ctx)?;
            let body_ctx = c
                .statement()
                .ok_or_else(|| error_at((line, column), "Missing while body."))?;
            let body = Box::new(lower_statement(&body_ctx)?);
            Ok(Statement {
                kind: StatementKind::While { condition, body },
                line,
                column,
            })
        }
        StatementContextAll::ForStatementContext(c) => {
            let (line, column) = start_pos(c);
            let variable = c
                .IDENTIFIER()
                .ok_or_else(|| error_at((line, column), "Missing loop variable."))?
                .get_text();
            let iter_ctx = c
                .expr()
                .ok_or_else(|| error_at((line, column), "Missing loop iterable."))?;
            let iterable = lower_expr(&iter_ctx)?;
            let body_ctx = c
                .statement()
                .ok_or_else(|| error_at((line, column), "Missing for body."))?;
            let body = Box::new(lower_statement(&body_ctx)?);
            Ok(Statement {
                kind: StatementKind::For {
                    variable,
                    iterable,
                    body,
                },
                line,
                column,
            })
        }
        StatementContextAll::ReturnStatementContext(c) => {
            let (line, column) = start_pos(c);
            let value = c.expr().map(|e| lower_expr(&e)).transpose()?;
            Ok(Statement {
                kind: StatementKind::Return { value },
                line,
                column,
            })
        }
        StatementContextAll::BlockStatementContext(c) => {
            let (line, column) = start_pos(c);
            let block_ctx = c
                .block()
                .ok_or_else(|| error_at((line, column), "Missing block."))?;
            let statements = lower_block_statements(&block_ctx)?;
            Ok(Statement {
                kind: StatementKind::Block { statements },
                line,
                column,
            })
        }
        StatementContextAll::ExpressionStatementContext(c) => {
            let expr_ctx = c
                .expr()
                .ok_or_else(|| error_at(start_pos(c), "Missing expression."))?;
            let expression = lower_expr(&expr_ctx)?;
            let (line, column) = (expression.line, expression.column);
            Ok(Statement {
                kind: StatementKind::Expression { expression },
                line,
                column,
            })
        }
        StatementContextAll::Error(e) => Err(error_at(start_pos(e), "Invalid statement.")),
    }
}

fn lower_child_expr(
    opt: Option<Rc<ExprContextAll>>,
    pos: (usize, usize),
    msg: &str,
) -> Result<Expression, PlustParseError> {
    let ctx = opt.ok_or_else(|| error_at(pos, msg))?;
    lower_expr(&ctx)
}

fn lower_expr(ctx: &ExprContextAll) -> Result<Expression, PlustParseError> {
    match ctx {
        ExprContextAll::AssignExprContext(c) => {
            let pos = start_pos(c);
            let target = lower_child_expr(c.expr(0), pos, "Missing assignment target.")?;
            let value = lower_child_expr(c.expr(1), pos, "Missing assignment value.")?;

            // Seuls une variable ou un accès propriété sont des cibles d'assignation valides
            match target.kind {
                ExpressionKind::Variable { name } => Ok(Expression {
                    kind: ExpressionKind::VariableAssignment {
                        name,
                        value: Box::new(value),
                    },
                    line: target.line,
                    column: target.column,
                }),
                ExpressionKind::PropertyGet { object, name } => Ok(Expression {
                    kind: ExpressionKind::PropertySet {
                        object,
                        name,
                        value: Box::new(value),
                    },
                    line: target.line,
                    column: target.column,
                }),
                _ => Err(PlustParseError {
                    message: "Invalid assignment target.".to_string(),
                    line: target.line,
                    column: target.column,
                }),
            }
        }
        ExprContextAll::LogicalOrExprContext(c) => {
            let pos = start_pos(c);
            let left = Box::new(lower_child_expr(c.expr(0), pos, "Missing left operand.")?);
            let right = Box::new(lower_child_expr(c.expr(1), pos, "Missing right operand.")?);
            let (line, column) = (left.line, left.column);
            Ok(Expression {
                kind: ExpressionKind::Logical {
                    left,
                    operator: LogicalOperator::Or,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::LogicalAndExprContext(c) => {
            let pos = start_pos(c);
            let left = Box::new(lower_child_expr(c.expr(0), pos, "Missing left operand.")?);
            let right = Box::new(lower_child_expr(c.expr(1), pos, "Missing right operand.")?);
            let (line, column) = (left.line, left.column);
            Ok(Expression {
                kind: ExpressionKind::Logical {
                    left,
                    operator: LogicalOperator::And,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::EqualityExprContext(c) => {
            let pos = start_pos(c);
            let left = Box::new(lower_child_expr(c.expr(0), pos, "Missing left operand.")?);
            let right = Box::new(lower_child_expr(c.expr(1), pos, "Missing right operand.")?);
            let (line, column) = (left.line, left.column);
            let operator = if c.EQUAL_EQUAL().is_some() {
                BinaryOperator::Equal
            } else {
                BinaryOperator::NotEqual
            };
            Ok(Expression {
                kind: ExpressionKind::Binary {
                    left,
                    operator,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::ComparisonExprContext(c) => {
            let pos = start_pos(c);
            let left = Box::new(lower_child_expr(c.expr(0), pos, "Missing left operand.")?);
            let right = Box::new(lower_child_expr(c.expr(1), pos, "Missing right operand.")?);
            let (line, column) = (left.line, left.column);
            let operator = if c.LESS().is_some() {
                BinaryOperator::Less
            } else if c.LESS_EQUAL().is_some() {
                BinaryOperator::LessEqual
            } else if c.GREATER().is_some() {
                BinaryOperator::Greater
            } else {
                BinaryOperator::GreaterEqual
            };
            Ok(Expression {
                kind: ExpressionKind::Binary {
                    left,
                    operator,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::AddSubExprContext(c) => {
            let pos = start_pos(c);
            let left = Box::new(lower_child_expr(c.expr(0), pos, "Missing left operand.")?);
            let right = Box::new(lower_child_expr(c.expr(1), pos, "Missing right operand.")?);
            let (line, column) = (left.line, left.column);
            let operator = if c.PLUS().is_some() {
                BinaryOperator::Add
            } else {
                BinaryOperator::Sub
            };
            Ok(Expression {
                kind: ExpressionKind::Binary {
                    left,
                    operator,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::MulDivExprContext(c) => {
            let pos = start_pos(c);
            let left = Box::new(lower_child_expr(c.expr(0), pos, "Missing left operand.")?);
            let right = Box::new(lower_child_expr(c.expr(1), pos, "Missing right operand.")?);
            let (line, column) = (left.line, left.column);
            let operator = if c.STAR().is_some() {
                BinaryOperator::Mul
            } else if c.SLASH().is_some() {
                BinaryOperator::Div
            } else {
                BinaryOperator::Mod
            };
            Ok(Expression {
                kind: ExpressionKind::Binary {
                    left,
                    operator,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::NotExprContext(c) => {
            let (line, column) = start_pos(c);
            let right = Box::new(lower_child_expr(
                c.expr(),
                (line, column),
                "Missing unary operand.",
            )?);
            Ok(Expression {
                kind: ExpressionKind::Unary {
                    operator: UnaryOperator::Not,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::NegateExprContext(c) => {
            let (line, column) = start_pos(c);
            let right = Box::new(lower_child_expr(
                c.expr(),
                (line, column),
                "Missing unary operand.",
            )?);
            Ok(Expression {
                kind: ExpressionKind::Unary {
                    operator: UnaryOperator::Negate,
                    right,
                },
                line,
                column,
            })
        }
        ExprContextAll::PropertyGetExprContext(c) => {
            let pos = start_pos(c);
            let object = Box::new(lower_child_expr(c.expr(), pos, "Missing target object.")?);
            let name = c
                .IDENTIFIER()
                .ok_or_else(|| error_at(pos, "Missing property name."))?
                .get_text();
            let (line, column) = (object.line, object.column);
            Ok(Expression {
                kind: ExpressionKind::PropertyGet { object, name },
                line,
                column,
            })
        }
        ExprContextAll::CallExprContext(c) => {
            let pos = start_pos(c);
            let callee = Box::new(lower_child_expr(c.expr(), pos, "Missing callee.")?);
            let arguments = match c.arguments() {
                Some(args) => lower_arguments(&args)?,
                None => Vec::new(),
            };
            let (line, column) = (callee.line, callee.column);
            Ok(Expression {
                kind: ExpressionKind::FunctionCall { callee, arguments },
                line,
                column,
            })
        }
        ExprContextAll::PrimaryExprContext(c) => {
            let primary_ctx = c
                .primary()
                .ok_or_else(|| error_at(start_pos(c), "Missing primary expression."))?;
            lower_primary(&primary_ctx)
        }
        ExprContextAll::Error(e) => Err(error_at(start_pos(e), "Invalid expression.")),
    }
}

fn lower_arguments(ctx: &ArgumentsContextAll) -> Result<Vec<Expression>, PlustParseError> {
    let mut args = Vec::new();
    for expr_ctx in ctx.expr_all() {
        args.push(lower_expr(&expr_ctx)?);
    }
    Ok(args)
}

fn lower_primary(ctx: &PrimaryContextAll) -> Result<Expression, PlustParseError> {
    match ctx {
        PrimaryContextAll::IntLiteralContext(c) => {
            let (line, column) = start_pos(c);
            let node = c
                .INT()
                .ok_or_else(|| error_at((line, column), "Missing integer literal."))?;
            let value = parse_int(&node)?;
            Ok(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Int(value),
                },
                line,
                column,
            })
        }
        PrimaryContextAll::FloatLiteralContext(c) => {
            let (line, column) = start_pos(c);
            let node = c
                .FLOAT()
                .ok_or_else(|| error_at((line, column), "Missing float literal."))?;
            let value = parse_float(&node)?;
            Ok(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Float(value),
                },
                line,
                column,
            })
        }
        PrimaryContextAll::StringLiteralContext(c) => {
            let (line, column) = start_pos(c);
            let node = c
                .STRING()
                .ok_or_else(|| error_at((line, column), "Missing string literal."))?;
            Ok(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::String(strip_quotes(&node.get_text())),
                },
                line,
                column,
            })
        }
        PrimaryContextAll::TrueLiteralContext(c) => {
            let (line, column) = start_pos(c);
            Ok(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Boolean(true),
                },
                line,
                column,
            })
        }
        PrimaryContextAll::FalseLiteralContext(c) => {
            let (line, column) = start_pos(c);
            Ok(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Boolean(false),
                },
                line,
                column,
            })
        }
        PrimaryContextAll::NullLiteralContext(c) => {
            let (line, column) = start_pos(c);
            Ok(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Null,
                },
                line,
                column,
            })
        }
        PrimaryContextAll::VariablePrimaryContext(c) => {
            let (line, column) = start_pos(c);
            let name = c
                .IDENTIFIER()
                .ok_or_else(|| error_at((line, column), "Missing variable name."))?
                .get_text();
            Ok(Expression {
                kind: ExpressionKind::Variable { name },
                line,
                column,
            })
        }
        PrimaryContextAll::ParenthesizedExprContext(c) => {
            let expr_ctx = c
                .expr()
                .ok_or_else(|| error_at(start_pos(c), "Missing parenthesized expression."))?;
            lower_expr(&expr_ctx)
        }
        PrimaryContextAll::ArrayLiteralContext(c) => {
            let (line, column) = start_pos(c);
            let values = match c.arguments() {
                Some(args) => lower_arguments(&args)?,
                None => Vec::new(),
            };
            Ok(Expression {
                kind: ExpressionKind::Array { values },
                line,
                column,
            })
        }
        PrimaryContextAll::MatchPrimaryContext(c) => {
            let match_ctx = c
                .matchExpr()
                .ok_or_else(|| error_at(start_pos(c), "Missing match expression."))?;
            lower_match(&match_ctx)
        }
        PrimaryContextAll::Error(e) => Err(error_at(start_pos(e), "Invalid primary expression.")),
    }
}

fn lower_match(ctx: &MatchExprContextAll) -> Result<Expression, PlustParseError> {
    let (line, column) = start_pos(ctx);
    let subject_ctx = ctx
        .expr()
        .ok_or_else(|| error_at((line, column), "Missing match subject."))?;
    let subject = Box::new(lower_expr(&subject_ctx)?);

    let mut cases = Vec::new();
    for case_ctx in ctx.matchCase_all() {
        cases.push(lower_match_case(&case_ctx)?);
    }

    Ok(Expression {
        kind: ExpressionKind::Match { subject, cases },
        line,
        column,
    })
}

fn lower_match_case(ctx: &MatchCaseContextAll) -> Result<MatchCase, PlustParseError> {
    let pos = start_pos(ctx);
    let pattern_ctx = ctx
        .pattern()
        .ok_or_else(|| error_at(pos, "Missing match pattern."))?;
    let pattern = lower_pattern(&pattern_ctx)?;

    // Avec garde `if`, expr(0) est la garde et expr(1) le résultat
    let (guard, result) = if ctx.IF().is_some() {
        let guard_ctx = ctx
            .expr(0)
            .ok_or_else(|| error_at(pos, "Missing match guard."))?;
        let res_ctx = ctx
            .expr(1)
            .ok_or_else(|| error_at(pos, "Missing match result."))?;
        (Some(lower_expr(&guard_ctx)?), lower_expr(&res_ctx)?)
    } else {
        let res_ctx = ctx
            .expr(0)
            .ok_or_else(|| error_at(pos, "Missing match result."))?;
        (None, lower_expr(&res_ctx)?)
    };

    Ok(MatchCase {
        pattern,
        guard,
        result,
    })
}

fn lower_pattern(ctx: &PatternContextAll) -> Result<MatchPattern, PlustParseError> {
    let mut parts = Vec::new();
    for atom_ctx in ctx.atomicPattern_all() {
        parts.push(lower_atomic_pattern(&atom_ctx)?);
    }

    if parts.len() == 1 {
        Ok(parts.pop().unwrap())
    } else {
        Ok(MatchPattern::Or { values: parts })
    }
}

fn lower_atomic_pattern(ctx: &AtomicPatternContextAll) -> Result<MatchPattern, PlustParseError> {
    match ctx {
        AtomicPatternContextAll::IntPatternContext(c) => {
            let node = c
                .INT()
                .ok_or_else(|| error_at(start_pos(c), "Missing integer pattern."))?;
            Ok(MatchPattern::Literal {
                value: LiteralValue::Int(parse_int(&node)?),
            })
        }
        AtomicPatternContextAll::FloatPatternContext(c) => {
            let node = c
                .FLOAT()
                .ok_or_else(|| error_at(start_pos(c), "Missing float pattern."))?;
            Ok(MatchPattern::Literal {
                value: LiteralValue::Float(parse_float(&node)?),
            })
        }
        AtomicPatternContextAll::StringPatternContext(c) => {
            let node = c
                .STRING()
                .ok_or_else(|| error_at(start_pos(c), "Missing string pattern."))?;
            Ok(MatchPattern::Literal {
                value: LiteralValue::String(strip_quotes(&node.get_text())),
            })
        }
        AtomicPatternContextAll::TruePatternContext(_) => Ok(MatchPattern::Literal {
            value: LiteralValue::Boolean(true),
        }),
        AtomicPatternContextAll::FalsePatternContext(_) => Ok(MatchPattern::Literal {
            value: LiteralValue::Boolean(false),
        }),
        AtomicPatternContextAll::NullPatternContext(_) => Ok(MatchPattern::Literal {
            value: LiteralValue::Null,
        }),
        AtomicPatternContextAll::DefaultPatternContext(_) => Ok(MatchPattern::Default),
        AtomicPatternContextAll::BindingPatternContext(c) => {
            let name = c
                .IDENTIFIER()
                .ok_or_else(|| error_at(start_pos(c), "Missing binding pattern."))?
                .get_text();
            Ok(MatchPattern::Binding { name })
        }
        AtomicPatternContextAll::Error(e) => Err(error_at(start_pos(e), "Invalid pattern.")),
    }
}
