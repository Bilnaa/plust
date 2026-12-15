use super::*;
use crate::ast::StatementKind;
use crate::lexer::Lexer;

fn parse_expression(source: &str) -> Result<Expression, ParseError> {
    let tokens = Lexer::new(source).tokenize().unwrap();
    Parser::new(tokens).parse_expression()
}

fn parse_statement(source: &str) -> Result<Statement, ParseError> {
    let tokens = Lexer::new(source).tokenize().unwrap();
    Parser::new(tokens).parse_statement()
}

#[test]
fn test_int_literal() {
    let expected = Expression {
        kind: ExpressionKind::Literal {
            value: LiteralValue::Int(42),
        },
        line: 1,
        column: 1,
    };

    assert_eq!(parse_expression("42").unwrap(), expected);
}

#[test]
fn test_int_too_large_error() {
    let error = parse_expression("99999999999999999999").unwrap_err();

    assert_eq!((error.line, error.column), (1, 1));
}

fn literal(value: LiteralValue) -> Expression {
    Expression {
        kind: ExpressionKind::Literal { value },
        line: 1,
        column: 1,
    }
}

// 3.14 est un littéral à parser, pas une approximation de PI.
#[allow(clippy::approx_constant)]
#[test]
fn test_other_literals() {
    assert_eq!(
        parse_expression("3.14").unwrap(),
        literal(LiteralValue::Float(3.14))
    );
    assert_eq!(
        parse_expression("\"déjà\"").unwrap(),
        literal(LiteralValue::String("déjà".to_string()))
    );
    assert_eq!(
        parse_expression("true").unwrap(),
        literal(LiteralValue::Boolean(true))
    );
    assert_eq!(
        parse_expression("false").unwrap(),
        literal(LiteralValue::Boolean(false))
    );
    assert_eq!(
        parse_expression("null").unwrap(),
        literal(LiteralValue::Null)
    );
}

#[test]
fn test_variable() {
    let expected = Expression {
        kind: ExpressionKind::Variable {
            name: "board".to_string(),
        },
        line: 1,
        column: 1,
    };

    assert_eq!(parse_expression("board").unwrap(), expected);
}

#[test]
fn test_unexpected_token_error() {
    let error = parse_expression("  ;").unwrap_err();

    assert_eq!((error.line, error.column), (1, 3));
}

#[test]
fn test_assignment() {
    let expected = Expression {
        kind: ExpressionKind::VariableAssignment {
            name: "x".to_string(),
            value: Box::new(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Int(1),
                },
                line: 1,
                column: 5,
            }),
        },
        line: 1,
        column: 1,
    };

    assert_eq!(parse_expression("x = 1").unwrap(), expected);
}

#[test]
fn test_chained_assignment_is_right_associative() {
    // a = b = 1 is read a = (b = 1)
    let expression = parse_expression("a = b = 1").unwrap();

    match expression.kind {
        ExpressionKind::VariableAssignment { name, value } => {
            assert_eq!(name, "a");
            assert!(matches!(
                value.kind,
                ExpressionKind::VariableAssignment { .. }
            ));
        }
        other => panic!("expected an assignment, got {:?}", other),
    }
}

#[test]
fn test_invalid_assignment_target_error() {
    let error = parse_expression("42 = x").unwrap_err();

    assert_eq!((error.line, error.column), (1, 1));
}

#[test]
fn test_addition() {
    let expected = Expression {
        kind: ExpressionKind::Binary {
            left: Box::new(literal(LiteralValue::Int(1))),
            operator: BinaryOperator::Add,
            right: Box::new(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Int(2),
                },
                line: 1,
                column: 5,
            }),
        },

        line: 1,
        column: 1,
    };
    assert_eq!(parse_expression("1 + 2").unwrap(), expected)
}

#[test]
fn test_multiplication_binds_tighter_than_addition() {
    let expression = parse_expression("1 + 2 * 3").unwrap();

    match expression.kind {
        ExpressionKind::Binary {
            operator, right, ..
        } => {
            assert_eq!(operator, BinaryOperator::Add);
            assert!(matches!(
                right.kind,
                ExpressionKind::Binary {
                    operator: BinaryOperator::Mul,
                    ..
                },
            ));
        }
        other => panic!("expected a binary expression, got {:?}", other),
    }
}

#[test]
fn test_unary_minus_binds_tighter_than_addition() {
    let expression = parse_expression("-a + b").unwrap();

    match expression.kind {
        ExpressionKind::Binary { left, operator, .. } => {
            assert_eq!(operator, BinaryOperator::Add);
            assert!(matches!(
                left.kind,
                ExpressionKind::Unary {
                    operator: UnaryOperator::Negate,
                    ..
                },
            ));
        }
        other => panic!("expected a binary expression, got {:?}", other),
    }
}

#[test]
fn test_parentheses_override_precedence() {
    let expression = parse_expression("(1 + 2) * 3").unwrap();

    match expression.kind {
        ExpressionKind::Binary { left, operator, .. } => {
            assert_eq!(operator, BinaryOperator::Mul);
            assert!(matches!(
                left.kind,
                ExpressionKind::Binary {
                    operator: BinaryOperator::Add,
                    ..
                },
            ));
        }
        other => panic!("expected a binary expression, got {:?}", other),
    }
}

#[test]
fn test_missing_right_paren_error() {
    let error = parse_expression("( 1 + 2").unwrap_err();

    assert_eq!(
        error.message,
        "Expect ')' after expression. Found end of file."
    );
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_modulo() {
    let expr = parse_expression("1 % 2").unwrap();
    assert!(matches!(
        expr.kind,
        ExpressionKind::Binary {
            operator: BinaryOperator::Mod,
            ..
        }
    ));
}

#[test]
fn test_subtraction_is_left_associative() {
    let expression = parse_expression("1 - 2 - 3").unwrap();

    match expression.kind {
        ExpressionKind::Binary { left, operator, .. } => {
            assert_eq!(operator, BinaryOperator::Sub);
            assert!(matches!(
                left.kind,
                ExpressionKind::Binary {
                    operator: BinaryOperator::Sub,
                    ..
                },
            ));
        }
        other => panic!("expected a binary expression, got {:?}", other),
    }
}

#[test]
fn test_not_operator() {
    let expr = parse_expression("not a").unwrap();
    assert!(matches!(
        expr.kind,
        ExpressionKind::Unary {
            operator: UnaryOperator::Not,
            ..
        }
    ));
}

#[test]
fn test_chained_negation() {
    let expression = parse_expression("--3").unwrap();

    match expression.kind {
        ExpressionKind::Unary { operator, right } => {
            assert_eq!(operator, UnaryOperator::Negate);
            assert!(matches!(
                right.kind,
                ExpressionKind::Unary {
                    operator: UnaryOperator::Negate,
                    ..
                },
            ));
        }
        other => panic!("expected an unary expression, got {:?}", other),
    }
}

#[test]
fn test_chained_not() {
    let expression = parse_expression("not not 3").unwrap();

    match expression.kind {
        ExpressionKind::Unary { operator, right } => {
            assert_eq!(operator, UnaryOperator::Not);
            assert!(matches!(
                right.kind,
                ExpressionKind::Unary {
                    operator: UnaryOperator::Not,
                    ..
                },
            ));
        }
        other => panic!("expected an unary expression, got {:?}", other),
    }
}

#[test]
fn test_comparison_operators() {
    for (source, expected) in [
        ("1 == 2", BinaryOperator::Equal),
        ("1 != 2", BinaryOperator::NotEqual),
        ("1 < 2", BinaryOperator::Less),
        ("1 <= 2", BinaryOperator::LessEqual),
        ("1 > 2", BinaryOperator::Greater),
        ("1 >= 2", BinaryOperator::GreaterEqual),
    ] {
        let expression = parse_expression(source).unwrap();
        match expression.kind {
            ExpressionKind::Binary { operator, .. } => {
                assert_eq!(operator, expected);
            }
            other => panic!("expected an binary expression, got {:?}", other),
        }
    }
}

#[test]
fn test_and_binds_tighter_than_or() {
    let expression = parse_expression("a or b and c").unwrap();

    match expression.kind {
        ExpressionKind::Logical {
            operator, right, ..
        } => {
            assert_eq!(operator, LogicalOperator::Or);
            assert!(matches!(
                right.kind,
                ExpressionKind::Logical {
                    operator: LogicalOperator::And,
                    ..
                },
            ));
        }
        other => panic!("expected a logical expression, got {:?}", other),
    }
}

/////////////////////////////
//    PARSING STATEMENTS
/////////////////////////////

#[test]
fn test_var_declaration_parsing() {
    let stmt = "var x = 1;";
    let expected = Statement {
        kind: StatementKind::Var {
            name: "x".to_string(),
            initializer: Option::from(Expression {
                kind: ExpressionKind::Literal {
                    value: LiteralValue::Int(1),
                },
                line: 1,
                column: 9,
            }),
        },
        line: 1,
        column: 1,
    };

    let result = parse_statement(stmt);

    assert_eq!(result.unwrap(), expected)
}
fn parse(source: &str) -> Result<Vec<Statement>, Vec<ParseError>> {
    let tokens = Lexer::new(source).tokenize().unwrap();
    Parser::new(tokens)
        .parse_file(false)
        .map(|file| file.statements)
}

#[test]
fn test_var_declaration_without_initializer() {
    let expected = Statement {
        kind: StatementKind::Var {
            name: "x".to_string(),
            initializer: None,
        },
        line: 1,
        column: 1,
    };

    assert_eq!(parse_statement("var x;").unwrap(), expected);
}

#[test]
fn test_expression_statement() {
    let expected = Statement {
        kind: StatementKind::Expression {
            expression: Expression {
                kind: ExpressionKind::VariableAssignment {
                    name: "x".to_string(),
                    value: Box::new(Expression {
                        kind: ExpressionKind::Literal {
                            value: LiteralValue::Int(1),
                        },
                        line: 1,
                        column: 5,
                    }),
                },
                line: 1,
                column: 1,
            },
        },
        line: 1,
        column: 1,
    };

    assert_eq!(parse_statement("x = 1;").unwrap(), expected);
}

#[test]
fn test_block() {
    let statement = parse_statement("{ var x = 1; x = 2; }").unwrap();

    assert_eq!((statement.line, statement.column), (1, 1));
    match statement.kind {
        StatementKind::Block { statements } => {
            assert_eq!(statements.len(), 2);
            assert!(matches!(statements[0].kind, StatementKind::Var { .. }));
            assert!(matches!(
                statements[1].kind,
                StatementKind::Expression { .. }
            ));
        }
        other => panic!("expected a block, got {:?}", other),
    }
}

#[test]
fn test_nested_blocks() {
    let statement = parse_statement("{ { } }").unwrap();

    match statement.kind {
        StatementKind::Block { statements } => {
            assert_eq!(statements.len(), 1);
            assert!(
                matches!(&statements[0].kind, StatementKind::Block { statements } if statements.is_empty())
            );
        }
        other => panic!("expected a block, got {:?}", other),
    }
}

#[test]
fn test_while_statement() {
    let statement = parse_statement("while (a) { x = 1; }").unwrap();

    match statement.kind {
        StatementKind::While { condition, body } => {
            assert!(matches!(condition.kind, ExpressionKind::Variable { .. }));
            assert!(matches!(body.kind, StatementKind::Block { .. }));
        }
        other => panic!("expected a while statement, got {:?}", other),
    }
}

#[test]
fn test_if_else_statement() {
    let statement = parse_statement("if (a) { x = 1; } else x = 2;").unwrap();

    match statement.kind {
        StatementKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            assert!(matches!(condition.kind, ExpressionKind::Variable { .. }));
            assert!(matches!(then_branch.kind, StatementKind::Block { .. }));
            assert!(else_branch.is_some());
        }
        other => panic!("expected an if statement, got {:?}", other),
    }
}

#[test]
fn test_if_without_else() {
    let statement = parse_statement("if (a) x = 1;").unwrap();

    match statement.kind {
        StatementKind::If { else_branch, .. } => assert!(else_branch.is_none()),
        other => panic!("expected an if statement, got {:?}", other),
    }
}

#[test]
fn test_else_if_is_nested_in_else_branch() {
    let statement = parse_statement("if (a) x = 1; else if (b) x = 2;").unwrap();

    match statement.kind {
        StatementKind::If { else_branch, .. } => {
            let nested = else_branch.expect("expected an else branch");
            assert!(matches!(
                nested.kind,
                StatementKind::If {
                    else_branch: None,
                    ..
                }
            ));
        }
        other => panic!("expected an if statement, got {:?}", other),
    }
}

#[test]
fn test_return_with_value() {
    let statement = parse_statement("return x + 1;").unwrap();

    match statement.kind {
        StatementKind::Return { value } => {
            assert!(value.is_some());
        }
        other => panic!("expected a return statement, got {:?}", other),
    }
}

#[test]
fn test_return_without_value() {
    let statement = parse_statement("return;").unwrap();

    match statement.kind {
        StatementKind::Return { value } => assert!(value.is_none()),
        other => panic!("expected a return statement, got {:?}", other),
    }
}

fn parse_function(source: &str) -> Result<FunctionDeclaration, ParseError> {
    let mut parser = Parser::new(Lexer::new(source).tokenize().unwrap());
    parser.advance();
    parser.parse_function_declaration()
}

fn parse_import(source: &str) -> Result<Import, ParseError> {
    let mut parser = Parser::new(Lexer::new(source).tokenize().unwrap());
    parser.advance(); // consomme `import`
    parser.parse_import_declaration()
}

#[test]
fn test_import_declaration() {
    let import = parse_import("import \"lib/utils\";").unwrap();

    assert_eq!(import.path, "lib/utils");
    assert_eq!((import.line, import.column), (1, 1));
}

#[test]
fn test_import_missing_path_error() {
    let error = parse_import("import ;").unwrap_err();

    assert_eq!(error.message, "Expect import path. Found ';'.");
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_import_path_must_be_a_string() {
    let error = parse_import("import utils;").unwrap_err();

    assert_eq!(error.message, "Expect import path. Found 'utils'.");
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_import_missing_semicolon_error() {
    let error = parse_import("import \"utils\"").unwrap_err();

    assert_eq!(
        error.message,
        "Expect ';' after import path. Found end of file."
    );
    assert_eq!((error.line, error.column), (1, 15));
}

#[test]
fn test_function_declaration() {
    let function = parse_function("fun add(a, b) { return a + b; }").unwrap();

    assert_eq!(function.name, "add");
    assert_eq!(function.parameters, vec!["a", "b"]);
    assert_eq!(function.body.len(), 1);
}

#[test]
fn test_function_without_parameters() {
    let function = parse_function("fun start() { }").unwrap();

    assert!(function.parameters.is_empty());
    assert!(function.body.is_empty());
}

#[test]
fn test_function_trailing_comma_error() {
    let error = parse_function("fun add(a,) { }").unwrap_err();

    assert_eq!(error.message, "Expect function parameter. Found ')'.");
    assert_eq!((error.line, error.column), (1, 11));
}

#[test]
fn test_parse_program() {
    let statements = parse("var a = 1;\na = 2;").unwrap();

    assert_eq!(statements.len(), 2);
    assert_eq!((statements[1].line, statements[1].column), (2, 1));
}

#[test]
fn test_missing_semicolon_error() {
    // The error points to what was found instead of ';' (here Eof, after "var x = 1")
    let error = parse("var x = 1").unwrap_err().remove(0);

    assert_eq!((error.line, error.column), (1, 10));
}

#[test]
fn test_missing_right_brace_error() {
    let error = parse("{ var x = 1;").unwrap_err().remove(0);

    assert_eq!(error.message, "Expect '}' after block. Found end of file.");
    assert_eq!((error.line, error.column), (1, 13));
}

#[test]
fn test_missing_variable_name_error() {
    let error = parse("var 42;").unwrap_err().remove(0);

    assert_eq!((error.line, error.column), (1, 5));
}

#[test]
fn test_error_message_shows_found_token() {
    let error = parse("var x = 1 x").unwrap_err().remove(0);

    assert_eq!(
        error.message,
        "Expect ';' after variable declaration. Found 'x'."
    );
}

#[test]
fn test_unexpected_token_error_message() {
    let error = parse_expression(";").unwrap_err();

    assert_eq!(error.message, "Expect expression. Found ';'.");
}

#[test]
fn test_empty_expression_error() {
    // Only Eof: must be a ParseError, not a panic (previous() on index 0)
    let error = parse_expression("").unwrap_err();

    assert_eq!(error.message, "Expect expression. Found end of file.");
    assert_eq!((error.line, error.column), (1, 1));
}

#[test]
fn test_missing_initializer_error_points_to_end_of_file() {
    // The error must be on Eof (1:8), not on the '=' (1:7)
    let error = parse("var x =").unwrap_err().remove(0);

    assert_eq!(error.message, "Expect expression. Found end of file.");
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_parse_reports_all_errors() {
    let errors = parse("var = 1;\nvar y = 2;\nvar z = ;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!((errors[0].line, errors[0].column), (1, 5));
    assert_eq!((errors[1].line, errors[1].column), (3, 9));
}

#[test]
fn test_invalid_top_level_function_recovers_on_next_statement() {
    // Invalid function name: synchronize() skips the whole body, including its '}',
    // so there is no cascade error, and parsing resumes on 'var'
    let errors = parse("fun 42() { } var x = ;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!((errors[0].line, errors[0].column), (1, 5));
    assert_eq!((errors[1].line, errors[1].column), (1, 22));
}

#[test]
fn test_synchronize_stops_before_next_statement() {
    // The first ';' is missing: the parser must resume on the second 'var' without consuming it
    let errors = parse("var x = 1 var y = ;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!((errors[0].line, errors[0].column), (1, 11));
    assert_eq!((errors[1].line, errors[1].column), (1, 19));
}

#[test]
fn test_error_in_block_is_reported_once() {
    let errors = parse("{ var b = ; var c = 2; }").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (1, 11));
}

#[test]
fn test_synchronize_stops_before_closing_brace() {
    let errors = parse("{ var x = 1 }").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (1, 13));
}

#[test]
fn test_stray_closing_brace_does_not_loop() {
    let errors = parse("} var x = 1;").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (1, 1));
}

#[test]
fn test_parse_function_at_top_level() {
    let tokens = Lexer::new("fun add(a, b) { return a + b; } var x = 1;")
        .tokenize()
        .unwrap();
    let ParsedFile {
        imports: _,
        statements,
        functions,
        ..
    } = Parser::new(tokens).parse_file(false).unwrap();

    assert_eq!(functions.len(), 1);
    assert_eq!(functions[0].name, "add");
    assert_eq!(statements.len(), 1);
}

#[test]
fn test_nested_function_is_rejected_once() {
    let errors = parse("{ fun f() { } }").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "Expect expression. Found 'fun' (function declarations are only allowed at the top level)."
    );
    assert_eq!((errors[0].line, errors[0].column), (1, 3));
}

#[test]
fn test_function_in_if_block_is_rejected_once() {
    let errors = parse("if (a) { fun f() { } }").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (1, 10));
}

#[test]
fn test_error_in_match_is_reported_once() {
    let errors = parse("var y = match (x) { case -1 => 0 }; var z = 1;").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "Negative literals are not allowed in match patterns."
    );
    assert_eq!((errors[0].line, errors[0].column), (1, 26));
}

#[test]
fn test_error_in_match_inside_block_is_reported_once() {
    let errors = parse("{ var y = match (x) { case -1 => 0 }; var z = 1; }").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (1, 28));
}

#[test]
fn test_parser_resumes_after_error_in_match() {
    let errors = parse("var y = match (x) { case -1 => 0 }; var z = ;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!((errors[1].line, errors[1].column), (1, 45));
}

#[test]
fn test_advance_on_eof_returns_eof() {
    // Source with only Eof: advance() must not panic and must stay on Eof
    let tokens = Lexer::new("").tokenize().unwrap();
    let mut parser = Parser::new(tokens);

    assert_eq!(parser.advance().kind, TokenKind::Eof);
    assert_eq!(parser.advance().kind, TokenKind::Eof);
}

#[test]
fn test_empty_match() {
    let expected = Expression {
        kind: ExpressionKind::Match {
            subject: Box::new(Expression {
                kind: ExpressionKind::Variable {
                    name: "x".to_string(),
                },
                line: 1,
                column: 8,
            }),
            cases: vec![],
        },
        line: 1,
        column: 1,
    };

    assert_eq!(parse_expression("match (x) {}").unwrap(), expected);
}

#[test]
fn test_simple_literal_patterns() {
    for (source, value) in [
        ("true", LiteralValue::Boolean(true)),
        ("false", LiteralValue::Boolean(false)),
        ("null", LiteralValue::Null),
        ("\"X\"", LiteralValue::String("X".to_string())),
    ] {
        let tokens = Lexer::new(source).tokenize().unwrap();
        let mut parser = Parser::new(tokens);

        assert_eq!(
            parser.parse_atomic_pattern().unwrap(),
            MatchPattern::Literal { value }
        );
    }
}

fn parse_pattern(source: &str) -> Result<MatchPattern, ParseError> {
    let tokens = Lexer::new(source).tokenize().unwrap();
    Parser::new(tokens).parse_atomic_pattern()
}

#[test]
fn test_float_pattern() {
    assert_eq!(
        parse_pattern("3.5").unwrap(),
        MatchPattern::Literal {
            value: LiteralValue::Float(3.5)
        }
    );
}

// MATCH

fn expr_at(kind: ExpressionKind, line: usize, column: usize) -> Expression {
    Expression { kind, line, column }
}

fn int_at(value: i64, line: usize, column: usize) -> Expression {
    expr_at(
        ExpressionKind::Literal {
            value: LiteralValue::Int(value),
        },
        line,
        column,
    )
}

fn var_at(name: &str, line: usize, column: usize) -> Expression {
    expr_at(
        ExpressionKind::Variable {
            name: name.to_string(),
        },
        line,
        column,
    )
}

fn match_cases(source: &str) -> Vec<MatchCase> {
    let ExpressionKind::Match { cases, .. } = parse_expression(source).unwrap().kind else {
        panic!("expected a match expression for {source:?}");
    };
    cases
}

#[test]
fn test_match_single_case_with_positions() {
    let source = "match (x) { case 1 => 2 }";
    let expected = expr_at(
        ExpressionKind::Match {
            subject: Box::new(var_at("x", 1, 8)),
            cases: vec![MatchCase {
                pattern: MatchPattern::Literal {
                    value: LiteralValue::Int(1),
                },
                guard: None,
                result: int_at(2, 1, 23),
            }],
        },
        1,
        1,
    );

    assert_eq!(parse_expression(source).unwrap(), expected);
}

#[test]
fn test_match_cases_without_separator() {
    let cases = match_cases("match (x) { case 1 => 2 case n => n case _ => 0 }");

    let patterns: Vec<MatchPattern> = cases.iter().map(|c| c.pattern.clone()).collect();
    assert_eq!(
        patterns,
        vec![
            MatchPattern::Literal {
                value: LiteralValue::Int(1)
            },
            MatchPattern::Binding {
                name: "n".to_string()
            },
            MatchPattern::Default,
        ]
    );
    assert_eq!(cases[0].result, int_at(2, 1, 23));
    assert_eq!(cases[1].result, var_at("n", 1, 35));
    assert_eq!(cases[2].result, int_at(0, 1, 47));
}

#[test]
fn test_match_result_keeps_binary_operators_until_next_case() {
    // `2 + 3` est consommé en entier ; `case` arrête la boucle Pratt.
    let cases = match_cases("match (x) { case 1 => 2 + 3 case _ => 0 }");

    assert_eq!(cases.len(), 2);
    assert_eq!(
        cases[0].result.kind,
        ExpressionKind::Binary {
            left: Box::new(int_at(2, 1, 23)),
            operator: BinaryOperator::Add,
            right: Box::new(int_at(3, 1, 27)),
        }
    );
}

#[test]
fn test_match_guard() {
    let cases = match_cases("match (x) { case n if n > 3 => n }");

    assert_eq!(
        cases[0].guard,
        Some(expr_at(
            ExpressionKind::Binary {
                left: Box::new(var_at("n", 1, 23)),
                operator: BinaryOperator::Greater,
                right: Box::new(int_at(3, 1, 27)),
            },
            1,
            23,
        ))
    );
    assert_eq!(cases[0].result, var_at("n", 1, 32));
}

#[test]
fn test_match_or_pattern() {
    let cases = match_cases("match (x) { case 1 | \"X\" | null => 0 }");

    assert_eq!(
        cases[0].pattern,
        MatchPattern::Or {
            values: vec![
                MatchPattern::Literal {
                    value: LiteralValue::Int(1)
                },
                MatchPattern::Literal {
                    value: LiteralValue::String("X".to_string())
                },
                MatchPattern::Literal {
                    value: LiteralValue::Null
                },
            ]
        }
    );
}

#[test]
fn test_match_multiline_positions() {
    let source = "match (pos) {\n  case 6 => 12\n  case _ => pos\n}";
    let expression = parse_expression(source).unwrap();

    assert_eq!((expression.line, expression.column), (1, 1));
    let ExpressionKind::Match { cases, .. } = expression.kind else {
        panic!("expected a match expression");
    };
    assert_eq!(cases[0].result, int_at(12, 2, 13));
    assert_eq!(cases[1].result, var_at("pos", 3, 13));
}

#[test]
fn test_match_is_an_expression_operand() {
    // Un match est un atome : la boucle Pratt peut l'utiliser comme opérande gauche.
    let expression = parse_expression("match (x) { case _ => 1 } + 2").unwrap();

    let ExpressionKind::Binary { left, operator, .. } = expression.kind else {
        panic!("expected a binary expression");
    };
    assert_eq!(operator, BinaryOperator::Add);
    assert!(matches!(left.kind, ExpressionKind::Match { .. }));
}

#[test]
fn test_match_nested_in_subject_and_result() {
    let source = "match (match (a) { case _ => 1 }) { case 1 => match (b) { case _ => 2 } }";
    let ExpressionKind::Match { subject, cases } = parse_expression(source).unwrap().kind else {
        panic!("expected a match expression");
    };

    assert!(matches!(subject.kind, ExpressionKind::Match { .. }));
    assert_eq!((subject.line, subject.column), (1, 8));
    assert_eq!(cases.len(), 1);
    assert!(matches!(cases[0].result.kind, ExpressionKind::Match { .. }));
}

#[test]
fn test_match_negative_literal_error_position() {
    let error = parse_expression("match (x) { case -1 => 0 }").unwrap_err();

    assert_eq!(
        error.message,
        "Negative literals are not allowed in match patterns."
    );
    assert_eq!((error.line, error.column), (1, 18));
}

#[test]
fn test_match_syntax_errors() {
    // (source, message attendu, colonne)
    let cases = [
        (
            "match x { case _ => 0 }",
            "Expect '(' after 'match'. Found 'x'.",
            7,
        ),
        (
            "match (x { case _ => 0 }",
            "Expect ')' after match subject. Found '{'.",
            10,
        ),
        (
            "match (x) case _ => 0 }",
            "Expect '{' before match cases. Found 'case'.",
            11,
        ),
        (
            "match (x) { 1 => 0 }",
            "Expect 'case' in match. Found '1'.",
            13,
        ),
        (
            "match (x) { case 1 0 }",
            "Expect '=>' after match pattern. Found '0'.",
            20,
        ),
        (
            "match (x) { case 1 if => 0 }",
            "Expect expression. Found '=>'.",
            23,
        ),
        ("match (x) { case => 0 }", "Expect pattern. Found '=>'.", 18),
        (
            "match (x) { case 1 => }",
            "Expect expression. Found '}'.",
            23,
        ),
        (
            "match (x) { case 1 => 0",
            "Expect '}' after match cases. Found end of file.",
            24,
        ),
    ];

    for (source, message, column) in cases {
        let error = parse_expression(source).unwrap_err();
        assert_eq!(
            (error.message.as_str(), error.line, error.column),
            (message, 1, column),
            "source: {source:?}"
        );
    }
}

#[test]
fn test_function_call() {
    let expression = parse_expression("print(1)").unwrap();

    match expression.kind {
        ExpressionKind::FunctionCall { callee, arguments } => {
            assert!(matches!(
                callee.kind,
                ExpressionKind::Variable { name } if name == "print"
            ));
            assert_eq!(arguments.len(), 1);
        }
        other => panic!("expected a call, got {other:?}"),
    }
}

#[test]
fn test_parse_collects_imports_statements_and_functions() {
    let source = "import \"geometry\";\nimport \"lib/utils\";\nvar x = 1;\nfun f() { }";
    let tokens = Lexer::new(source).tokenize().unwrap();
    let ParsedFile {
        imports,
        statements,
        functions,
        ..
    } = Parser::new(tokens).parse_file(false).unwrap();

    assert_eq!(imports.len(), 2);
    assert_eq!(imports[0].path, "geometry");
    assert_eq!(imports[1].path, "lib/utils");
    assert_eq!((imports[1].line, imports[1].column), (2, 1));
    assert_eq!(statements.len(), 1);
    assert_eq!(functions.len(), 1);
}

#[test]
fn test_parse_recovers_after_invalid_import() {
    let errors = parse("import ; var x = ;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].message, "Expect import path. Found ';'.");
    assert_eq!((errors[1].line, errors[1].column), (1, 18));
}

#[test]
fn test_import_after_statement_is_rejected_once() {
    let errors = parse("var x = 1;\nimport \"utils\";").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "Imports must appear at the top of the file."
    );
    assert_eq!((errors[0].line, errors[0].column), (2, 1));
}

#[test]
fn test_import_after_function_is_rejected_once() {
    let errors = parse("fun f() { }\nimport \"utils\";").unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].column), (2, 1));
}

#[test]
fn test_imports_before_everything_are_accepted() {
    assert!(parse("import \"a\";\nimport \"b\";\nvar x = 1;").is_ok());
}

fn parse_module(source: &str) -> Result<Module, Vec<ParseError>> {
    let tokens = Lexer::new(source).tokenize().unwrap();
    Parser::new(tokens).parse_module()
}

#[test]
fn test_parse_module_with_imports_and_functions() {
    let module = parse_module(
        "import \"geometry\";\nfun double(x) { return x * 2; }\nfun add(a, b) { return a + b; }",
    )
    .unwrap();

    assert_eq!(module.imports.len(), 1);
    assert_eq!(module.imports[0].path, "geometry");
    assert_eq!(module.functions.len(), 2);
    assert_eq!(module.functions[0].name, "double");
    assert_eq!(module.functions[1].parameters, vec!["a", "b"]);
}

#[test]
fn test_parse_empty_module() {
    let module = parse_module("").unwrap();

    assert!(module.imports.is_empty());
    assert!(module.functions.is_empty());
}

#[test]
fn test_module_rejects_every_statement() {
    let errors = parse_module("var x = 1;\nfun f() { }\nwhile (a) { }").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!(
        errors[0].message,
        "Only imports and functions are allowed in a module."
    );
    assert_eq!((errors[0].line, errors[0].column), (1, 1));
    assert_eq!((errors[1].line, errors[1].column), (3, 1));
}

#[test]
fn test_module_rejects_game_block() {
    assert!(parse_module("game G { setup {} input {} play {} end {} }").is_err());
}

#[test]
fn test_synchronize_stops_before_next_import() {
    let errors = parse("import \"a\"\nimport 5;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!(
        errors[0].message,
        "Expect ';' after import path. Found 'import'."
    );
    assert_eq!((errors[0].line, errors[0].column), (2, 1));
    assert_eq!(errors[1].message, "Expect import path. Found '5'.");
    assert_eq!((errors[1].line, errors[1].column), (2, 8));
}

#[test]
fn test_import_empty_path_error() {
    let error = parse_import("import \"\";").unwrap_err();

    assert_eq!(error.message, "Import path cannot be empty.");
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_empty_import_does_not_hide_the_next_error() {
    let errors = parse("import \"\";\nvar x = ;").unwrap_err();

    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].message, "Import path cannot be empty.");
    assert_eq!((errors[1].line, errors[1].column), (2, 9));
}

#[test]
fn test_import_with_extension_error() {
    let error = parse_import("import \"lib/utils.plust\";").unwrap_err();

    assert_eq!(
        error.message,
        "Import path must not include the '.plust' extension."
    );
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_phase_with_parameter() {
    let mut parser = Parser::new(Lexer::new("play(move) { x = 1; }").tokenize().unwrap());
    parser.advance();
    let phase = parser.parse_phase("play", true).unwrap();

    assert_eq!(phase.parameter.as_deref(), Some("move"));
    assert_eq!(phase.body.len(), 1);
}

#[test]
fn test_game_declaration() {
    let mut parser = Parser::new(
        Lexer::new("game Jeu { setup { } input { } play(m) { } end(m) { } }")
            .tokenize()
            .unwrap(),
    );
    parser.advance();
    let game = parser.parse_game_declaration().unwrap();

    assert_eq!(game.name, "Jeu");
    assert!(game.rules.is_none());
    assert_eq!(game.play.parameter.as_deref(), Some("m"));
}

#[test]
fn test_game_with_a_duplicate_phase() {
    let mut parser = Parser::new(
        Lexer::new("game G { setup { } setup { } input { } play { } end { } }")
            .tokenize()
            .unwrap(),
    );
    parser.advance();
    let error = parser.parse_game_declaration().unwrap_err();

    assert_eq!(error.message, "Duplicate 'setup' phase in game 'G'.");
    assert_eq!((error.line, error.column), (1, 20));
}

#[test]
fn test_parse_a_complete_program() {
    let source = "import \"utils\";\ngame G { setup { } input { } play { } end { } }\nfun f() { }";
    let program = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse()
        .unwrap();

    assert_eq!(program.imports.len(), 1);
    assert_eq!(program.game.name, "G");
    assert_eq!(program.functions.len(), 1);
}

#[test]
fn test_game_with_phases_in_any_order_and_no_rules() {
    let mut parser = Parser::new(
        Lexer::new("game G { end(m) { } play(m) { } input { } setup { } }")
            .tokenize()
            .unwrap(),
    );
    parser.advance();
    let game = parser.parse_game_declaration().unwrap();

    assert!(game.rules.is_none());
    assert_eq!(game.play.parameter.as_deref(), Some("m"));
}

#[test]
fn test_game_with_a_missing_phase() {
    let mut parser = Parser::new(
        Lexer::new("game G { setup { } input { } end { } }")
            .tokenize()
            .unwrap(),
    );
    parser.advance();
    let error = parser.parse_game_declaration().unwrap_err();

    assert_eq!(error.message, "Missing required 'play' phase in game 'G'.");
    assert_eq!((error.line, error.column), (1, 1));
}

#[test]
fn test_function_before_the_game_is_rejected() {
    let source = "fun f() { }\ngame G { setup { } input { } play { } end { } }";
    let errors = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse()
        .unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "Functions must be declared after the game declaration."
    );
    assert_eq!((errors[0].line, errors[0].column), (1, 1));
}

#[test]
fn test_for_statement() {
    let statement = parse_statement("for (x in items) { }").unwrap();

    match statement.kind {
        StatementKind::For {
            variable,
            iterable,
            body,
        } => {
            assert_eq!(variable, "x");
            assert!(matches!(iterable.kind, ExpressionKind::Variable { .. }));
            assert!(matches!(body.kind, StatementKind::Block { .. }));
        }
        other => panic!("expected a for statement, got {:?}", other),
    }
}

#[test]
fn test_method_call_with_arguments() {
    let expression = parse_expression("board.get(1, 2)").unwrap();

    match expression.kind {
        ExpressionKind::FunctionCall { callee, arguments } => {
            match callee.kind {
                ExpressionKind::PropertyGet { object, name } => {
                    assert!(matches!(object.kind, ExpressionKind::Variable { .. }));
                    assert_eq!(name, "get");
                }
                other => panic!("expected a property, got {other:?}"),
            }
            assert_eq!(arguments.len(), 2);
            assert!(matches!(
                &arguments[0].kind,
                ExpressionKind::Literal {
                    value: LiteralValue::Int(1)
                }
            ));
            assert!(matches!(
                &arguments[1].kind,
                ExpressionKind::Literal {
                    value: LiteralValue::Int(2)
                }
            ));
        }
        other => panic!("expected a call, got {other:?}"),
    }
}

#[test]
fn test_array_literal() {
    let expression = parse_expression("[1, 2, 3]").unwrap();

    match expression.kind {
        ExpressionKind::Array { values } => assert_eq!(values.len(), 3),
        other => panic!("expected an array, got {other:?}"),
    }
}

#[test]
fn test_call_binds_tighter_than_binary_operators() {
    // 1 + f(2) doit donner 1 + (f(2)), pas (1 + f)(2).
    let expression = parse_expression("1 + f(2)").unwrap();

    match expression.kind {
        ExpressionKind::Binary { right, .. } => {
            assert!(matches!(right.kind, ExpressionKind::FunctionCall { .. }));
        }
        other => panic!("expected a binary expression, got {other:?}"),
    }
}

#[test]
fn test_for_statement_without_in() {
    let error = parse_statement("for (x items) { }").unwrap_err();

    assert_eq!(
        error.message,
        "Expect 'in' after for variable. Found 'items'."
    );
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_postfix_chain_is_nested_and_positioned_on_the_left_operand() {
    let expression = parse_expression("a.b(1).c").unwrap();

    assert_eq!((expression.line, expression.column), (1, 1));
    match expression.kind {
        ExpressionKind::PropertyGet { object, name } => {
            assert_eq!(name, "c");
            match object.kind {
                ExpressionKind::FunctionCall { callee, arguments } => {
                    assert_eq!(arguments.len(), 1);
                    assert!(matches!(callee.kind, ExpressionKind::PropertyGet { .. }));
                    assert_eq!((callee.line, callee.column), (1, 1));
                }
                other => panic!("expected a call, got {:?}", other),
            }
        }
        other => panic!("expected a property access, got {:?}", other),
    }
}

#[test]
fn test_call_result_can_be_called() {
    let expression = parse_expression("f()(x)").unwrap();

    match expression.kind {
        ExpressionKind::FunctionCall { callee, .. } => {
            assert!(matches!(callee.kind, ExpressionKind::FunctionCall { .. }));
        }
        other => panic!("expected a call, got {other:?}"),
    }
}

#[test]
fn test_empty_call_and_empty_array() {
    let call = parse_expression("f()").unwrap();
    let array = parse_expression("[]").unwrap();

    assert!(matches!(
        call.kind,
        ExpressionKind::FunctionCall { ref arguments, .. } if arguments.is_empty()
    ));
    assert!(matches!(
        array.kind,
        ExpressionKind::Array { ref values } if values.is_empty()
    ));
}

#[test]
fn test_property_assignment_and_invalid_target() {
    let assignment = parse_expression("a.b = 1").unwrap();
    let error = parse_expression("f() = 1").unwrap_err();

    assert!(matches!(
        assignment.kind,
        ExpressionKind::PropertySet { ref name, .. } if name == "b"
    ));
    assert_eq!(error.message, "Invalid assignment target.");
    assert_eq!((error.line, error.column), (1, 1));
}

#[test]
fn test_property_access_binds_tighter_than_unary_minus() {
    let expression = parse_expression("-a.b").unwrap();

    match expression.kind {
        ExpressionKind::Unary { operator, right } => {
            assert_eq!(operator, UnaryOperator::Negate);
            assert!(matches!(right.kind, ExpressionKind::PropertyGet { .. }));
        }
        other => panic!("expected a unary expression, got {:?}", other),
    }
}

#[test]
fn test_property_set_on_a_property() {
    // a.b.c = 1 : PropertySet dont l'objet est un PropertyGet.
    let expression = parse_expression("a.b.c = 1").unwrap();

    match expression.kind {
        ExpressionKind::PropertySet { object, name, .. } => {
            assert_eq!(name, "c");
            assert!(matches!(object.kind, ExpressionKind::PropertyGet { .. }));
        }
        other => panic!("expected a property set, got {other:?}"),
    }
}

#[test]
fn test_unary_applies_to_a_call() {
    // -f(x) doit donner -(f(x)).
    let expression = parse_expression("-f(x)").unwrap();

    match expression.kind {
        ExpressionKind::Unary { right, .. } => {
            assert!(matches!(right.kind, ExpressionKind::FunctionCall { .. }));
        }
        other => panic!("expected a unary expression, got {other:?}"),
    }
}

#[test]
fn test_trailing_comma_is_rejected() {
    assert!(parse_expression("[1, 2,]").is_err());
    assert!(parse_expression("f(1,)").is_err());
}

#[test]
fn test_invalid_game_does_not_flag_the_functions_after_it() {
    let source = "game G { setup { } }\nfun f() { }\nfun g() { }";
    let errors = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse()
        .unwrap_err();

    assert_eq!(errors.len(), 1);
}

#[test]
fn test_functions_without_any_game_report_the_missing_game() {
    let errors = Parser::new(Lexer::new("fun f() { }").tokenize().unwrap())
        .parse()
        .unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].message, "Missing game declaration.");
}

#[test]
fn test_invalid_second_game_reports_only_its_own_error() {
    let source = "game G { setup { } input { } play { } end { } }\ngame H { setup { } }";
    let errors = Parser::new(Lexer::new(source).tokenize().unwrap())
        .parse()
        .unwrap_err();

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "Missing required 'input' phase in game 'H'."
    );
}

#[test]
fn test_too_deeply_nested_parens_error() {
    let source = "(".repeat(129) + "1" + &")".repeat(129);

    let result = parse_expression(&source).unwrap_err();

    assert_eq!(
        result,
        ParseError {
            message: "Expression too deeply nested.".to_string(),
            line: 1,
            column: 129
        }
    )
}

#[test]
fn test_deeply_nested_parens_limit_success() {
    let source = "(".repeat(128) + "1" + &")".repeat(128);

    let result = parse_expression(&source).unwrap();

    assert_eq!(
        result,
        Expression {
            kind: ExpressionKind::Literal {
                value: LiteralValue::Int(1)
            },
            line: 1,
            column: 129
        }
    )
}

#[test]
fn test_too_deeply_nested_brackets_error() {
    let source = "[".repeat(129) + "1" + &"]".repeat(129);

    let result = parse_expression(&source).unwrap_err();

    assert_eq!(
        result,
        ParseError {
            message: "Expression too deeply nested.".to_string(),
            line: 1,
            column: 129
        }
    )
}

#[test]
fn test_depth_is_restored_after_errors() {
    let source = "x = ;\n".repeat(100) + "var y = (1);";

    let result = parse(&source).unwrap_err();

    assert!(
        result
            .iter()
            .all(|e| e.message != "Expression too deeply nested.")
    )
}

#[test]
fn test_too_deeply_nested_mixed_error() {
    let source = "([".repeat(129) + "1" + &"])".repeat(129);

    let result = parse_expression(&source).unwrap_err();

    assert_eq!(
        result,
        ParseError {
            message: "Expression too deeply nested.".to_string(),
            line: 1,
            column: 129
        }
    )
}

fn assert_nested_error(source: &str) {
    let errors = parse(source).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.message.ends_with("too deeply nested.")),
        "expected a nesting error, got {errors:?}"
    );
}

#[test]
fn test_too_deeply_nested_parens_does_not_overflow() {
    let source = "(".repeat(10_000) + "1" + &")".repeat(10_000);

    let error = parse_expression(&source).unwrap_err();

    assert_eq!(error.message, "Expression too deeply nested.");
}

#[test]
fn test_too_deeply_nested_negation_error() {
    let source = "-".repeat(10_000) + "1";

    let error = parse_expression(&source).unwrap_err();

    assert_eq!(error.message, "Expression too deeply nested.");
}

#[test]
fn test_too_deeply_nested_not_error() {
    let source = "not ".repeat(10_000) + "true";

    let error = parse_expression(&source).unwrap_err();

    assert_eq!(error.message, "Expression too deeply nested.");
}

#[test]
fn test_nested_negation_under_limit_success() {
    let source = "-".repeat(100) + "1";

    assert!(parse_expression(&source).is_ok());
}

#[test]
fn test_too_deeply_nested_blocks_error() {
    let source = "{".repeat(10_000) + &"}".repeat(10_000);

    assert_nested_error(&source);
}

#[test]
fn test_too_deeply_nested_if_error() {
    let source = "if (true) {".repeat(10_000) + &"}".repeat(10_000);

    assert_nested_error(&source);
}

#[test]
fn test_nested_blocks_under_limit_success() {
    let source = "{".repeat(100) + &"}".repeat(100);

    assert!(parse(&source).is_ok());
}
