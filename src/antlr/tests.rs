use super::*;
use crate::ast::{
    BinaryOperator, Expression, ExpressionKind, LiteralValue, LogicalOperator, MatchPattern,
    Statement, StatementKind, UnaryOperator,
};

fn parse_in_setup(setup_body: &str) -> Result<Vec<Statement>, PlustParseError> {
    let source = format!(
        "game T {{ setup {{ {} }} input {{}} play {{}} end {{}} }}",
        setup_body
    );
    Ok(parse(&source)?.game.setup)
}

fn parse_single_expr(expr_src: &str) -> Result<Expression, PlustParseError> {
    let mut stmts = parse_in_setup(&format!("{};", expr_src))?;
    match stmts.remove(0).kind {
        StatementKind::Expression { expression } => Ok(expression),
        other => panic!("expected expression statement, got {:?}", other),
    }
}

#[test]
fn test_fixture_morpion() {
    let program = parse(include_str!("../../tests/fixtures/morpion.plust")).unwrap();

    assert_eq!(program.game.name, "Morpion");
    assert_eq!(program.functions.len(), 0);
    assert_eq!(program.game.setup.len(), 2);
    assert_eq!(program.game.input.len(), 2);
    assert_eq!(program.game.play.parameter.as_deref(), Some("cell"));
    assert_eq!(program.game.end.parameter.as_deref(), Some("cell"));

    let rules = program.game.rules.as_ref().unwrap();
    assert_eq!(rules.parameter.as_deref(), Some("cell"));
    assert_eq!(rules.body.len(), 2);

    // 1er statement de rules : `if (not board.inside(...))`
    match &rules.body[0].kind {
        StatementKind::If {
            condition,
            else_branch,
            ..
        } => {
            assert!(else_branch.is_none());
            assert!(matches!(
                condition.kind,
                ExpressionKind::Unary {
                    operator: UnaryOperator::Not,
                    ..
                }
            ));
        }
        other => panic!("expected if statement, got {:?}", other),
    }

    // 2e statement de rules : `match (board.get(...)) { case null => ... case _ => ... };`
    match &rules.body[1].kind {
        StatementKind::Expression { expression } => match &expression.kind {
            ExpressionKind::Match { cases, .. } => {
                assert_eq!(cases.len(), 2);
                assert_eq!(
                    cases[0].pattern,
                    MatchPattern::Literal {
                        value: LiteralValue::Null
                    }
                );
                assert_eq!(cases[1].pattern, MatchPattern::Default);
            }
            other => panic!("expected match expression, got {:?}", other),
        },
        other => panic!("expected expression statement, got {:?}", other),
    }
}

#[test]
fn test_fixture_puissance4() {
    let program = parse(include_str!("../../tests/fixtures/puissance4.plust")).unwrap();

    assert_eq!(program.game.name, "Puissance4");
    assert_eq!(program.functions.len(), 1);

    let rules = program.game.rules.as_ref().unwrap();
    assert_eq!(rules.parameter.as_deref(), Some("col"));
    // `if (col < 0 or col >= board.width)` doit grouper le `or` au sommet
    match &rules.body[0].kind {
        StatementKind::If { condition, .. } => {
            assert!(matches!(
                condition.kind,
                ExpressionKind::Logical {
                    operator: LogicalOperator::Or,
                    ..
                }
            ));
        }
        other => panic!("expected if statement, got {:?}", other),
    }

    let drop_fn = &program.functions[0];
    assert_eq!(drop_fn.name, "drop");
    assert_eq!(drop_fn.parameters, vec!["col", "player"]);
    assert_eq!((drop_fn.line, drop_fn.column), (35, 1));
    assert_eq!(drop_fn.body.len(), 3);
    assert!(matches!(drop_fn.body[1].kind, StatementKind::While { .. }));
}

#[test]
fn test_fixture_jeu_oie() {
    let program = parse(include_str!("../../tests/fixtures/jeu_oie.plust")).unwrap();

    assert_eq!(program.game.name, "JeuOie");
    assert!(program.game.rules.is_none());
    assert_eq!(program.game.play.parameter.as_deref(), Some("de"));
    assert!(program.game.end.parameter.is_none());
    assert_eq!(program.game.setup.len(), 3);
    assert!(matches!(
        program.game.setup[2].kind,
        StatementKind::For { ref variable, .. } if variable == "p"
    ));

    // `Game.current.pos = effet(...)` doit être un PropertySet dont la valeur est un appel
    match &program.game.play.body[0].kind {
        StatementKind::Expression { expression } => match &expression.kind {
            ExpressionKind::PropertySet { name, value, .. } => {
                assert_eq!(name, "pos");
                assert!(matches!(value.kind, ExpressionKind::FunctionCall { .. }));
            }
            other => panic!("expected property set, got {:?}", other),
        },
        other => panic!("expected expression statement, got {:?}", other),
    }

    assert_eq!(program.functions.len(), 1);
    let effet = &program.functions[0];
    assert_eq!(effet.name, "effet");
    assert_eq!(effet.parameters, vec!["pos", "de"]);
    assert_eq!((effet.line, effet.column), (31, 1));

    match &effet.body[0].kind {
        StatementKind::Return { value: Some(expr) } => match &expr.kind {
            ExpressionKind::Match { cases, .. } => {
                assert_eq!(cases.len(), 6);
                assert_eq!(
                    cases[0].pattern,
                    MatchPattern::Binding {
                        name: "c".to_string()
                    }
                );
                assert!(cases[0].guard.is_some());
                assert!(matches!(
                    &cases[1].pattern,
                    MatchPattern::Or { values } if values.len() == 6
                ));
                assert_eq!(cases[5].pattern, MatchPattern::Default);
            }
            other => panic!("expected match expression, got {:?}", other),
        },
        other => panic!("expected return match, got {:?}", other),
    }
}

#[test]
fn test_precedence_and_associativity() {
    // 1 + 2 * 3 -> 1 + (2 * 3)
    let expr = parse_single_expr("1 + 2 * 3").unwrap();
    match expr.kind {
        ExpressionKind::Binary {
            operator: BinaryOperator::Add,
            right,
            ..
        } => {
            assert!(matches!(
                right.kind,
                ExpressionKind::Binary {
                    operator: BinaryOperator::Mul,
                    ..
                }
            ));
        }
        other => panic!("expected Add at root, got {:?}", other),
    }

    // a = b = 1 -> a = (b = 1)
    let assign = parse_single_expr("a = b = 1").unwrap();
    match assign.kind {
        ExpressionKind::VariableAssignment { name, value } => {
            assert_eq!(name, "a");
            assert!(matches!(
                value.kind,
                ExpressionKind::VariableAssignment { .. }
            ));
        }
        other => panic!("expected assignment, got {:?}", other),
    }
}

#[test]
fn test_literals_and_string_quotes_stripped() {
    let stmts = parse_in_setup(
        "var a = 42; var b = 3.14; var c = \"bonjour\"; var d = true; var e = false; var f = null;",
    )
    .unwrap();

    assert_eq!(stmts.len(), 6);
    match &stmts[2].kind {
        StatementKind::Var {
            name,
            initializer: Some(expr),
        } => {
            assert_eq!(name, "c");
            assert_eq!(
                expr.kind,
                ExpressionKind::Literal {
                    value: LiteralValue::String("bonjour".to_string())
                }
            );
        }
        other => panic!("expected string var, got {:?}", other),
    }
}

#[test]
fn test_syntax_error_position() {
    let source = "game Test {\n  setup { var x = ; }\n  input {}\n  play {}\n  end {}\n}";
    let err = parse(source).unwrap_err();

    assert_eq!((err.line, err.column), (2, 19));
}

#[test]
fn test_invalid_assignment_target_error() {
    let err = parse_single_expr("42 = x").unwrap_err();

    assert_eq!(err.message, "Invalid assignment target.");
    // Préfixe `"game T { setup { "` = 17 caractères -> `42` en colonne 18
    assert_eq!((err.line, err.column), (1, 18));
}

#[test]
fn test_int_overflow_error() {
    let err = parse_single_expr("99999999999999999999").unwrap_err();

    assert!(err.message.contains("Invalid number"));
    assert_eq!(err.line, 1);
}

#[test]
fn test_missing_required_phase_error() {
    let source = "game Incomplet { setup {} input {} play {} }";
    let err = parse(source).unwrap_err();

    assert!(err.message.contains("Incomplet"));
    assert!(err.message.contains("end"));
}

#[test]
fn test_duplicate_phase_error() {
    let source = "game Doublon { setup {} setup {} input {} play {} end {} }";
    let err = parse(source).unwrap_err();

    assert!(err.message.contains("Doublon"));
    assert!(err.message.contains("setup"));
}

#[test]
fn test_statements_and_operators() {
    let stmts =
        parse_in_setup("var x; if (a and b) { return; } else { x = -1 % 2; } var arr = [1, 2];")
            .unwrap();

    assert_eq!(stmts.len(), 3);
    assert!(matches!(
        stmts[0].kind,
        StatementKind::Var {
            ref name,
            initializer: None
        } if name == "x"
    ));
    match &stmts[1].kind {
        StatementKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            assert!(matches!(
                condition.kind,
                ExpressionKind::Logical {
                    operator: LogicalOperator::And,
                    ..
                }
            ));
            assert!(matches!(then_branch.kind, StatementKind::Block { .. }));
            assert!(else_branch.is_some());
        }
        other => panic!("expected if/else, got {:?}", other),
    }
    assert!(matches!(
        stmts[2].kind,
        StatementKind::Var {
            initializer: Some(Expression {
                kind: ExpressionKind::Array { ref values },
                ..
            }),
            ..
        } if values.len() == 2
    ));
}

// Neutralise les positions : mêmes colonnes, mais lignes décalées par le préfixe
// `game ... { setup {` côté ANTLR. Permet de comparer l'AST complet, pas seulement
// quelques `kind`.
fn without_positions(stmts: &mut [Statement]) {
    for statement in stmts.iter_mut() {
        statement.line = 0;
        statement.column = 0;
        match &mut statement.kind {
            StatementKind::Expression { expression } => without_positions_in_expr(expression),
            StatementKind::Var { initializer, .. } => {
                if let Some(initializer) = initializer {
                    without_positions_in_expr(initializer);
                }
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                without_positions_in_expr(condition);
                without_positions(std::slice::from_mut(then_branch.as_mut()));
                if let Some(else_branch) = else_branch {
                    without_positions(std::slice::from_mut(else_branch.as_mut()));
                }
            }
            StatementKind::While { condition, body } => {
                without_positions_in_expr(condition);
                without_positions(std::slice::from_mut(body.as_mut()));
            }
            StatementKind::For { iterable, body, .. } => {
                without_positions_in_expr(iterable);
                without_positions(std::slice::from_mut(body.as_mut()));
            }
            StatementKind::Block { statements } => without_positions(statements),
            StatementKind::Return { value } => {
                if let Some(value) = value {
                    without_positions_in_expr(value);
                }
            }
        }
    }
}

fn without_positions_in_expr(expr: &mut Expression) {
    expr.line = 0;
    expr.column = 0;
    match &mut expr.kind {
        ExpressionKind::Literal { .. } | ExpressionKind::Variable { .. } => {}
        ExpressionKind::Binary { left, right, .. }
        | ExpressionKind::Logical { left, right, .. } => {
            without_positions_in_expr(left);
            without_positions_in_expr(right);
        }
        ExpressionKind::Unary { right, .. } => without_positions_in_expr(right),
        ExpressionKind::VariableAssignment { value, .. } => without_positions_in_expr(value),
        ExpressionKind::Array { values } => values.iter_mut().for_each(without_positions_in_expr),
        ExpressionKind::FunctionCall { callee, arguments } => {
            without_positions_in_expr(callee);
            arguments.iter_mut().for_each(without_positions_in_expr);
        }
        ExpressionKind::PropertyGet { object, .. } => without_positions_in_expr(object),
        ExpressionKind::PropertySet { object, value, .. } => {
            without_positions_in_expr(object);
            without_positions_in_expr(value);
        }
        ExpressionKind::Match { subject, cases } => {
            without_positions_in_expr(subject);
            for case in cases.iter_mut() {
                if let Some(guard) = &mut case.guard {
                    without_positions_in_expr(guard);
                }
                without_positions_in_expr(&mut case.result);
            }
        }
    }
}

#[test]
fn test_matches_manual_parser_ast() {
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    let body = concat!(
        "var x = 1;\n",
        "var f = 1.5;\n",
        "var s = \"hi\";\n",
        "var t = true;\n",
        "var n = null;\n",
        "x = 2;\n",
        "{ var a; a = b = 3; }\n",
        "x = y;\n",
        "x = 1 + 2 - 3 * 4 / 5;\n",
        "x = 1 - 2 - 3;\n",
        "y = (1 + 2) * 3 % 4;\n",
        "z = -1 + not 4 + not not 6 + --3;\n",
        "x = 1 and 2 or 3 < 4 == 5;\n",
        "var y = match (x) { case 1 => 2 case n if n > 3 => n case 1 | 2 | 3 => 0 case _ => -1 };\n",
        "var z = match (match (a) { case \"X\" | null => 1.5 case true => 2 }) {\n",
        "  case 1.5 if z => match (b) { case _ => 0 }\n",
        "  case false => 1 + 2 * 3\n",
        "};"
    );
    let tokens = Lexer::new(body).tokenize().unwrap();
    let mut manual = Parser::new(tokens).parse_file(false).unwrap().statements;

    // Le préfixe ajoute le `game` et une ligne : on compare sur une ligne décalée.
    let wrapped = format!(
        "game G {{ setup {{\n{}\n}} input {{}} play {{}} end {{}} }}",
        body
    );
    let mut antlr_stmts = parse(&wrapped).unwrap().game.setup;

    assert_eq!(antlr_stmts.len(), manual.len());
    for (a, m) in antlr_stmts.iter().zip(manual.iter()) {
        assert_eq!((a.line, a.column), (m.line + 1, m.column));
    }

    // Et l'AST complet doit être identique, pas seulement les `kind` de surface.
    without_positions(&mut antlr_stmts);
    without_positions(&mut manual);
    assert_eq!(antlr_stmts, manual);
}

#[test]
fn test_prefix_operator_nesting() {
    // Les opérateurs préfixes s'empilent librement, dans les deux sens.
    assert_eq!(
        unary_ops(&parse_single_expr("- -1").unwrap()),
        ["Negate", "Negate"]
    );
    assert_eq!(
        unary_ops(&parse_single_expr("not not not a").unwrap()),
        ["Not", "Not", "Not"]
    );

    // ...y compris mélangés : un `-` peut porter un `not`, et réciproquement.
    assert_eq!(
        unary_ops(&parse_single_expr("- not a").unwrap()),
        ["Negate", "Not"]
    );
    assert_eq!(
        unary_ops(&parse_single_expr("not -a").unwrap()),
        ["Not", "Negate"]
    );

    // L'opérande le plus interne reste la variable.
    let expr = parse_single_expr("not -a").unwrap();
    let mut inner = &expr;
    while let ExpressionKind::Unary { right, .. } = &inner.kind {
        inner = right;
    }
    assert_eq!(
        inner.kind,
        ExpressionKind::Variable {
            name: "a".to_string()
        }
    );
}

// Chaîne des opérateurs préfixes, du plus externe au plus interne.
fn unary_ops(expr: &Expression) -> Vec<String> {
    let mut ops = Vec::new();
    let mut current = expr;
    while let ExpressionKind::Unary { operator, right } = &current.kind {
        ops.push(format!("{:?}", operator));
        current = right;
    }
    ops
}

#[test]
fn test_lexical_errors() {
    // `!` isolé n'est pas un token valide
    let bang = parse_single_expr("!a").unwrap_err();
    assert_eq!((bang.line, bang.column), (1, 18));

    // Caractère inconnu `@`
    let at = parse_single_expr("a @ b").unwrap_err();
    assert_eq!((at.line, at.column), (1, 20));

    // Chaîne non terminée : position sur le `"` ouvrant
    let source =
        "game T {\n  setup {\n    var s = \"pas fini\n  }\n  input {}\n  play {}\n  end {}\n}";
    let unterminated = parse(source).unwrap_err();
    assert_eq!((unterminated.line, unterminated.column), (3, 13));
}

#[test]
fn test_unicode_identifier() {
    let expr = parse_single_expr("dé").unwrap();
    assert_eq!(
        expr.kind,
        ExpressionKind::Variable {
            name: "dé".to_string()
        }
    );
}

#[test]
fn test_multiline_string() {
    let expr = parse_single_expr("\"ligne 1\nligne 2\"").unwrap();
    assert_eq!(
        expr.kind,
        ExpressionKind::Literal {
            value: LiteralValue::String("ligne 1\nligne 2".to_string())
        }
    );
}

#[test]
fn test_more_precedence_and_associativity() {
    // 1 - 2 - 3 -> (1 - 2) - 3
    let sub = parse_single_expr("1 - 2 - 3").unwrap();
    match sub.kind {
        ExpressionKind::Binary {
            operator: BinaryOperator::Sub,
            left,
            right,
        } => {
            assert!(matches!(
                left.kind,
                ExpressionKind::Binary {
                    operator: BinaryOperator::Sub,
                    ..
                }
            ));
            assert_eq!(
                right.kind,
                ExpressionKind::Literal {
                    value: LiteralValue::Int(3)
                }
            );
        }
        other => panic!("expected left-associative Sub, got {:?}", other),
    }

    // a or b and c -> a or (b and c)
    let logic = parse_single_expr("a or b and c").unwrap();
    match logic.kind {
        ExpressionKind::Logical {
            operator: LogicalOperator::Or,
            right,
            ..
        } => {
            assert!(matches!(
                right.kind,
                ExpressionKind::Logical {
                    operator: LogicalOperator::And,
                    ..
                }
            ));
        }
        other => panic!("expected Or at root, got {:?}", other),
    }

    // not a == b -> (not a) == b
    let not_eq = parse_single_expr("not a == b").unwrap();
    match not_eq.kind {
        ExpressionKind::Binary {
            operator: BinaryOperator::Equal,
            left,
            ..
        } => {
            assert!(matches!(
                left.kind,
                ExpressionKind::Unary {
                    operator: UnaryOperator::Not,
                    ..
                }
            ));
        }
        other => panic!("expected Equal at root, got {:?}", other),
    }

    // -a.b -> -(a.b)
    let neg_prop = parse_single_expr("-a.b").unwrap();
    match neg_prop.kind {
        ExpressionKind::Unary {
            operator: UnaryOperator::Negate,
            right,
        } => {
            assert!(matches!(
                right.kind,
                ExpressionKind::PropertyGet { ref name, .. } if name == "b"
            ));
        }
        other => panic!("expected Negate(PropertyGet), got {:?}", other),
    }
}

#[test]
fn test_parenthesized_binary_position() {
    // Préfixe `"game T { setup { "` = 17 caractères -> `(` en col 18, `1` en col 19
    let expr = parse_single_expr("(1 + 2) * 3").unwrap();
    assert_eq!((expr.line, expr.column), (1, 19));
    match expr.kind {
        ExpressionKind::Binary {
            operator: BinaryOperator::Mul,
            left,
            ..
        } => {
            assert_eq!((left.line, left.column), (1, 19));
            assert!(matches!(
                left.kind,
                ExpressionKind::Binary {
                    operator: BinaryOperator::Add,
                    ..
                }
            ));
        }
        other => panic!("expected Mul at root, got {:?}", other),
    }
}

#[test]
fn test_chained_property_set() {
    // a.x = b.y = 1 -> a.x = (b.y = 1)
    let expr = parse_single_expr("a.x = b.y = 1").unwrap();
    match expr.kind {
        ExpressionKind::PropertySet { name, value, .. } => {
            assert_eq!(name, "x");
            assert!(matches!(
                value.kind,
                ExpressionKind::PropertySet { ref name, .. } if name == "y"
            ));
        }
        other => panic!("expected chained PropertySet, got {:?}", other),
    }
}

#[test]
fn test_empty_array() {
    let expr = parse_single_expr("[]").unwrap();
    assert_eq!(expr.kind, ExpressionKind::Array { values: vec![] });
}

#[test]
fn test_setup_with_parameter_rejected() {
    let source = "game T { setup(x) {} input {} play {} end {} }";
    assert!(parse(source).is_err());
}

#[test]
fn test_missing_play_phase_error() {
    let source = "game Incomplet { setup {} input {} end {} }";
    let err = parse(source).unwrap_err();

    assert!(err.message.contains("Incomplet"));
    assert!(err.message.contains("play"));
}

#[test]
fn test_int_overflow_in_match_pattern() {
    let err = parse_single_expr("match (x) { case 99999999999999999999 => 1 }").unwrap_err();

    assert!(err.message.contains("Invalid number"));
    assert_eq!(err.line, 1);
}

#[test]
fn test_program_with_imports() {
    let source = "import \"utils\";\nimport \"lib/geometry\";\n\
                    game G { setup {} input {} play {} end {} }";
    let program = parse(source).unwrap();

    assert_eq!(program.imports.len(), 2);
    assert_eq!(program.imports[0].path, "utils");
    assert_eq!((program.imports[0].line, program.imports[0].column), (1, 1));
    assert_eq!(program.imports[1].path, "lib/geometry");
    assert_eq!((program.imports[1].line, program.imports[1].column), (2, 1));
}

#[test]
fn test_program_without_imports_has_empty_list() {
    let program = parse("game G { setup {} input {} play {} end {} }").unwrap();

    assert!(program.imports.is_empty());
}

#[test]
fn test_import_after_game_is_rejected() {
    let source = "game G { setup {} input {} play {} end {} }\nimport \"utils\";";

    assert!(parse(source).is_err());
}

#[test]
fn test_import_requires_semicolon() {
    let source = "import \"utils\"\ngame G { setup {} input {} play {} end {} }";

    assert!(parse(source).is_err());
}

#[test]
fn test_parse_module_with_imports_and_functions() {
    let source = "import \"geometry\";\n\
                    fun double(x) { return x * 2; }\n\
                    fun add(a, b) { return a + b; }";
    let module = parse_module(source).unwrap();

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
fn test_module_rejects_game_block() {
    let source = "game G { setup {} input {} play {} end {} }";

    assert!(parse_module(source).is_err());
}

#[test]
fn test_program_without_game_is_still_rejected() {
    assert!(parse("fun double(x) { return x * 2; }").is_err());
}

#[test]
fn test_module_matches_manual_parser() {
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    let source = concat!(
        "import \"geometry\";\n",
        "import \"lib/utils\";\n",
        "fun double(x) { return x * 2; }\n",
        "fun add(a, b) { return a + b; }\n",
        "fun sign(n) {\n",
        "    var r = 0;\n",
        "    if (n < 0) { r = -1; } else if (n > 0) { r = 1; }\n",
        "    while (r != 0 and not (r == 2)) { r = r - 1; }\n",
        "    return (r + 1) * 2 % 3;\n",
        "}\n",
    );

    let tokens = Lexer::new(source).tokenize().unwrap();
    let manual = Parser::new(tokens).parse_module().unwrap();
    let oracle = parse_module(source).unwrap();

    assert_eq!(oracle, manual);
}

#[test]
fn test_import_empty_path_is_rejected() {
    let source = "import \"\";\ngame G { setup {} input {} play {} end {} }";
    let error = parse(source).unwrap_err();

    assert_eq!(error.message, "Import path cannot be empty.");
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_import_with_extension_is_rejected() {
    let source = "import \"utils.plust\";\ngame G { setup {} input {} play {} end {} }";
    let error = parse(source).unwrap_err();

    assert_eq!(
        error.message,
        "Import path must not include the '.plust' extension."
    );
    assert_eq!((error.line, error.column), (1, 8));
}

#[test]
fn test_custom_parser_matches_the_oracle_on_the_game_files() {
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    for source in [
        include_str!("../../tests/fixtures/morpion.plust"),
        include_str!("../../tests/fixtures/puissance4.plust"),
        include_str!("../../tests/fixtures/jeu_oie.plust"),
        include_str!("../../examples/morpion.plust"),
    ] {
        let tokens = Lexer::new(source).tokenize().unwrap();
        let custom = Parser::new(tokens).parse().unwrap();
        let oracle = parse(source).unwrap();

        assert_eq!(custom, oracle);
    }
}
