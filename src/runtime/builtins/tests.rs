use std::cell::RefCell;
use std::io::Cursor;
use std::rc::Rc;

use super::*;
use crate::ast::{
    BinaryOperator, Expression, ExpressionKind, LiteralValue, Statement, StatementKind,
};
use crate::runtime::interpreter::Interpreter;

fn expr(kind: ExpressionKind, line: usize, column: usize) -> Expression {
    Expression { kind, line, column }
}

fn lit(value: LiteralValue) -> Expression {
    expr(ExpressionKind::Literal { value }, 1, 1)
}

fn var(name: &str) -> Expression {
    expr(
        ExpressionKind::Variable {
            name: name.to_string(),
        },
        1,
        1,
    )
}

fn prop_get(object: Expression, name: &str, line: usize, column: usize) -> Expression {
    expr(
        ExpressionKind::PropertyGet {
            object: Box::new(object),
            name: name.to_string(),
        },
        line,
        column,
    )
}

fn prop_set(
    object: Expression,
    name: &str,
    value: Expression,
    line: usize,
    column: usize,
) -> Expression {
    expr(
        ExpressionKind::PropertySet {
            object: Box::new(object),
            name: name.to_string(),
            value: Box::new(value),
        },
        line,
        column,
    )
}

fn call(callee: Expression, arguments: Vec<Expression>, line: usize, column: usize) -> Expression {
    expr(
        ExpressionKind::FunctionCall {
            callee: Box::new(callee),
            arguments,
        },
        line,
        column,
    )
}

fn stmt(kind: StatementKind, line: usize, column: usize) -> Statement {
    Statement { kind, line, column }
}

#[test]
fn test_value_display_all_variants() {
    let player = Value::Player(Rc::new(RefCell::new(Player::new("Croix", "X"))));
    let board = Value::Board(Rc::new(RefCell::new(Board::new(6, 7).unwrap())));
    let cell = Value::Cell(Cell::new(2, 3));

    assert_eq!(Value::Int(42).display(), "42");
    assert_eq!(Value::Float(3.0).display(), "3.0");
    assert_eq!(Value::Float(3.5).display(), "3.5");
    assert_eq!(Value::String("bonjour".into()).display(), "bonjour");
    assert_eq!(Value::Boolean(true).display(), "true");
    assert_eq!(Value::Boolean(false).display(), "false");
    assert_eq!(Value::Null.display(), "null");
    assert_eq!(
        Value::Array(vec![Value::Int(1), Value::Float(2.0), player.clone()]).display(),
        "[1, 2.0, X]"
    );
    assert_eq!(player.display(), "X");
    assert_eq!(board.display(), "Board(6x7)");
    assert_eq!(cell.display(), "(2, 3)");

    // `std::fmt::Display` délègue à `display()`.
    for value in [
        Value::Int(42),
        Value::Float(3.0),
        Value::String("bonjour".into()),
        Value::Boolean(true),
        Value::Null,
        player,
        board,
        cell,
    ] {
        assert_eq!(format!("{value}"), value.display());
    }
}

// État de jeu à deux joueurs (Rouge/R, Bleu/B), comme `Game.players([...])`.
fn interp_with_game() -> Interpreter {
    let mut interp = Interpreter::new();
    interp.attach_game(Rc::new(RefCell::new(
        GameState::new(vec![Player::new("Rouge", "R"), Player::new("Bleu", "B")]).unwrap(),
    )));
    interp
}

// Déclare `var <name> = <initializer>`, comme le ferait un programme Plust.
fn declare(interp: &mut Interpreter, name: &str, initializer: Expression) {
    let mut input = Cursor::new(Vec::new());
    let mut output = Vec::new();
    interp
        .execute_with_io(
            &stmt(
                StatementKind::Var {
                    name: name.to_string(),
                    initializer: Some(initializer),
                },
                1,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();
}

// `var b = Board(2, 2); var p = Player("Croix", "X");`
fn board_with_player(interp: &mut Interpreter) {
    declare(
        interp,
        "b",
        call(
            var("Board"),
            vec![lit(LiteralValue::Int(2)), lit(LiteralValue::Int(2))],
            1,
            1,
        ),
    );
    declare(
        interp,
        "p",
        call(
            var("Player"),
            vec![
                lit(LiteralValue::String("Croix".into())),
                lit(LiteralValue::String("X".into())),
            ],
            1,
            1,
        ),
    );
}

#[test]
fn test_game_current_and_free_player_properties() {
    let mut interp = interp_with_game();

    assert_eq!(
        interp.evaluate(&prop_get(
            prop_get(var("Game"), "current", 1, 1),
            "name",
            1,
            1
        )),
        Ok(Value::String("Rouge".into()))
    );
    assert_eq!(
        interp.evaluate(&prop_get(
            prop_get(var("Game"), "current", 1, 1),
            "symbol",
            1,
            1
        )),
        Ok(Value::String("R".into()))
    );

    // Propriété libre sur Player : on l'écrit, puis on la relit.
    assert_eq!(
        interp.evaluate(&prop_set(
            prop_get(var("Game"), "current", 2, 1),
            "pos",
            lit(LiteralValue::Int(7)),
            2,
            1
        )),
        Ok(Value::Int(7))
    );
    assert_eq!(
        interp.evaluate(&prop_get(
            prop_get(var("Game"), "current", 3, 1),
            "pos",
            3,
            1
        )),
        Ok(Value::Int(7))
    );

    let err = interp
        .evaluate(&prop_get(var("Game"), "unknown", 6, 3))
        .unwrap_err();
    assert_eq!(err.message, "Unknown property 'unknown' on Game");
    assert_eq!((err.line, err.column), (6, 3));
}

#[test]
fn test_game_and_player_builtin_properties_are_read_only() {
    let mut interp = interp_with_game();

    let err_game = interp
        .evaluate(&prop_set(
            var("Game"),
            "current",
            lit(LiteralValue::Null),
            4,
            2,
        ))
        .unwrap_err();
    assert_eq!((err_game.line, err_game.column), (4, 2));
    assert!(err_game.message.contains("read-only"));

    let err_name = interp
        .evaluate(&prop_set(
            prop_get(var("Game"), "current", 5, 1),
            "name",
            lit(LiteralValue::String("Hack".into())),
            5,
            1,
        ))
        .unwrap_err();
    assert!(err_name.message.contains("read-only"));
}

#[test]
fn test_board_properties_are_read_only() {
    let mut interp = Interpreter::new();
    declare(
        &mut interp,
        "b",
        call(
            var("Board"),
            vec![lit(LiteralValue::Int(6)), lit(LiteralValue::Int(7))],
            7,
            1,
        ),
    );

    assert_eq!(
        interp.evaluate(&prop_get(var("b"), "height", 8, 1)),
        Ok(Value::Int(6))
    );
    assert_eq!(
        interp.evaluate(&prop_get(var("b"), "width", 8, 1)),
        Ok(Value::Int(7))
    );

    let err = interp
        .evaluate(&prop_set(
            var("b"),
            "height",
            lit(LiteralValue::Int(9)),
            9,
            4,
        ))
        .unwrap_err();
    assert_eq!((err.line, err.column), (9, 4));
    assert!(err.message.contains("read-only"));
}

#[test]
fn test_cell_properties_from_input_cell_are_read_only() {
    let mut interp = interp_with_game();

    let mut input = Cursor::new(b"2 4\n".as_slice());
    let mut output = Vec::new();
    let cell = interp
        .evaluate_with_io(
            &call(
                prop_get(prop_get(var("Game"), "current", 10, 1), "input_cell", 10, 1),
                vec![],
                10,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();
    assert_eq!(cell, Value::Cell(Cell::new(2, 4)));

    // Stockée dans une variable, la Cell expose `row`/`col` en lecture seule.
    let mut input = Cursor::new(b"2 4\n".as_slice());
    let mut output = Vec::new();
    interp
        .execute_with_io(
            &stmt(
                StatementKind::Var {
                    name: "c".to_string(),
                    initializer: Some(call(
                        prop_get(prop_get(var("Game"), "current", 11, 1), "input_cell", 11, 1),
                        vec![],
                        11,
                        1,
                    )),
                },
                11,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();
    assert_eq!(
        interp.evaluate(&prop_get(var("c"), "row", 12, 1)),
        Ok(Value::Int(2))
    );
    assert_eq!(
        interp.evaluate(&prop_get(var("c"), "col", 12, 1)),
        Ok(Value::Int(4))
    );

    let err = interp
        .evaluate(&prop_set(var("c"), "row", lit(LiteralValue::Int(0)), 13, 5))
        .unwrap_err();
    assert_eq!((err.line, err.column), (13, 5));
    assert!(err.message.contains("read-only"));
}

#[test]
fn test_unknown_property_on_primitive_is_rejected() {
    let mut interp = Interpreter::new();

    let err = interp
        .evaluate(&prop_get(lit(LiteralValue::Int(5)), "foo", 14, 1))
        .unwrap_err();
    assert_eq!(err.message, "Unknown property 'foo' on Int");
}

#[test]
fn test_board_get_and_top_on_empty_cells_are_null() {
    let mut interp = Interpreter::new();
    board_with_player(&mut interp);

    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "get", 3, 1),
            vec![lit(LiteralValue::Int(0)), lit(LiteralValue::Int(0))],
            3,
            1
        )),
        Ok(Value::Null)
    );
    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "top", 4, 1),
            vec![lit(LiteralValue::Int(0))],
            4,
            1
        )),
        Ok(Value::Null)
    );
}

#[test]
fn test_board_methods_reject_negative_coordinates() {
    let mut interp = Interpreter::new();
    board_with_player(&mut interp);

    // get/set/top : erreur, la coordonnée négative est refusée avant d'atteindre Board.
    assert!(
        interp
            .evaluate(&call(
                prop_get(var("b"), "get", 5, 1),
                vec![lit(LiteralValue::Int(-1)), lit(LiteralValue::Int(0))],
                5,
                1
            ))
            .is_err()
    );
    assert!(
        interp
            .evaluate(&call(
                prop_get(var("b"), "set", 6, 1),
                vec![
                    lit(LiteralValue::Int(0)),
                    lit(LiteralValue::Int(-1)),
                    var("p")
                ],
                6,
                1
            ))
            .is_err()
    );
    assert!(
        interp
            .evaluate(&call(
                prop_get(var("b"), "top", 7, 1),
                vec![lit(LiteralValue::Int(-1))],
                7,
                1
            ))
            .is_err()
    );

    // inside / is_column_full : simple réponse false, sans erreur.
    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "inside", 8, 1),
            vec![lit(LiteralValue::Int(-1)), lit(LiteralValue::Int(0))],
            8,
            1
        )),
        Ok(Value::Boolean(false))
    );
    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "is_column_full", 9, 1),
            vec![lit(LiteralValue::Int(-1))],
            9,
            1
        )),
        Ok(Value::Boolean(false))
    );
}

#[test]
fn test_board_set_show_and_clear() {
    let mut interp = Interpreter::new();
    board_with_player(&mut interp);

    for (column, line) in [(0, 10), (1, 11)] {
        interp
            .evaluate(&call(
                prop_get(var("b"), "set", line, 1),
                vec![
                    lit(LiteralValue::Int(0)),
                    lit(LiteralValue::Int(column)),
                    var("p"),
                ],
                line,
                1,
            ))
            .unwrap();
    }
    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "top", 12, 1),
            vec![lit(LiteralValue::Int(0))],
            12,
            1
        )),
        Ok(Value::Cell(Cell::new(0, 0)))
    );

    let mut input = Cursor::new(b"".as_slice());
    let mut output = Vec::new();
    assert_eq!(
        interp.evaluate_with_io(
            &call(prop_get(var("b"), "show", 13, 1), vec![], 13, 1),
            &mut input,
            &mut output
        ),
        Ok(Value::Null)
    );
    assert_eq!(
        String::from_utf8(output).unwrap(),
        [
            "    0   1",
            "  +---+---+",
            "0 | X | X |",
            "  +---+---+",
            "1 | . | . |",
            "  +---+---+",
        ]
        .join("\n")
            + "\n"
    );

    // `set(..., null)` vide la case : top redevient Null.
    interp
        .evaluate(&call(
            prop_get(var("b"), "set", 14, 1),
            vec![
                lit(LiteralValue::Int(0)),
                lit(LiteralValue::Int(0)),
                lit(LiteralValue::Null),
            ],
            14,
            1,
        ))
        .unwrap();
    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "top", 15, 1),
            vec![lit(LiteralValue::Int(0))],
            15,
            1
        )),
        Ok(Value::Null)
    );
}

// Un appel refusé ne laisse pas d'état bâtard : après un `set(-1)` rejeté, un `set` valide
// réussit ; après un `prop_set` read-only rejeté, la lecture suivante est intacte.
#[test]
fn test_rejected_calls_leave_state_usable() {
    let mut interp = interp_with_game();
    board_with_player(&mut interp);

    assert!(
        interp
            .evaluate(&call(
                prop_get(var("b"), "set", 20, 1),
                vec![
                    lit(LiteralValue::Int(-1)),
                    lit(LiteralValue::Int(0)),
                    var("p"),
                ],
                20,
                1
            ))
            .is_err()
    );
    interp
        .evaluate(&call(
            prop_get(var("b"), "set", 21, 1),
            vec![
                lit(LiteralValue::Int(1)),
                lit(LiteralValue::Int(1)),
                var("p"),
            ],
            21,
            1,
        ))
        .unwrap();
    assert_eq!(
        interp.evaluate(&call(
            prop_get(var("b"), "top", 22, 1),
            vec![lit(LiteralValue::Int(1))],
            22,
            1
        )),
        Ok(Value::Cell(Cell::new(1, 1)))
    );

    let err = interp
        .evaluate(&prop_set(
            var("Game"),
            "current",
            lit(LiteralValue::Null),
            23,
            1,
        ))
        .unwrap_err();
    assert!(err.message.contains("read-only"));
    assert_eq!(
        interp.evaluate(&prop_get(
            prop_get(var("Game"), "current", 24, 1),
            "name",
            24,
            1
        )),
        Ok(Value::String("Rouge".into()))
    );
}

#[test]
fn test_board_aligned_rejects_non_cell_first_argument() {
    let mut interp = Interpreter::new();
    board_with_player(&mut interp);

    let err = interp
        .evaluate(&call(
            prop_get(var("b"), "aligned", 16, 2),
            vec![lit(LiteralValue::Null), lit(LiteralValue::Int(3))],
            16,
            2,
        ))
        .unwrap_err();
    assert_eq!((err.line, err.column), (16, 2));
    assert!(err.message.contains("Cell"));
}

#[test]
fn test_roll_bounds_distribution_and_errors() {
    let mut rng = Rng::from_seed(123456789);
    let mut seen = [false; 6];
    for _ in 0..10_000 {
        let v = rng.roll(6, 1, 1).unwrap();
        assert!((1..=6).contains(&v), "roll(6) out of bounds: {v}");
        seen[(v - 1) as usize] = true;
    }
    assert!(seen.iter().all(|&hit| hit), "all faces 1..=6 should occur");

    // roll(1) vaut toujours 1.
    for _ in 0..100 {
        assert_eq!(rng.roll(1, 1, 1), Ok(1));
    }

    // roll(0) et roll(-5) sont des erreurs d'exécution.
    let err0 = rng.roll(0, 4, 9).unwrap_err();
    assert_eq!((err0.line, err0.column), (4, 9));
    assert!(rng.roll(-5, 4, 9).is_err());

    // Via l'interpréteur : mauvais type ou mauvaise arité.
    let mut interp = Interpreter::new();
    let err_type = interp
        .evaluate(&call(
            var("roll"),
            vec![lit(LiteralValue::String("6".into()))],
            2,
            3,
        ))
        .unwrap_err();
    assert_eq!((err_type.line, err_type.column), (2, 3));
    let err_arity = interp
        .evaluate(&call(var("roll"), vec![], 3, 4))
        .unwrap_err();
    assert_eq!((err_arity.line, err_arity.column), (3, 4));
    assert!(err_arity.message.contains("1 argument"));
}

#[test]
fn test_builtin_arities_and_io_errors() {
    let mut interp = Interpreter::new();
    let mut input = Cursor::new(b"pas_un_nombre\n42\n99 12\nok\n".as_slice());
    let mut output = Vec::new();

    // print attend exactement 1 argument.
    assert!(
        interp
            .evaluate_with_io(&call(var("print"), vec![], 1, 1), &mut input, &mut output)
            .is_err()
    );
    assert_eq!(
        interp.evaluate_with_io(
            &call(var("print"), vec![lit(LiteralValue::Int(42))], 1, 1),
            &mut input,
            &mut output
        ),
        Ok(Value::Null)
    );
    assert_eq!(String::from_utf8(output.clone()).unwrap(), "42\n");

    // Joueur pour tester input_number, input_cell, wait, skip.
    interp
        .execute_with_io(
            &stmt(
                StatementKind::Var {
                    name: "p".into(),
                    initializer: Some(call(
                        var("Player"),
                        vec![
                            lit(LiteralValue::String("Alice".into())),
                            lit(LiteralValue::String("A".into())),
                        ],
                        2,
                        1,
                    )),
                },
                2,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();

    // input_number : une chaîne invalide affiche un message et redemande une saisie.
    assert_eq!(
        interp.evaluate_with_io(
            &call(prop_get(var("p"), "input_number", 3, 5), vec![], 3, 5),
            &mut input,
            &mut output,
        ),
        Ok(Value::Int(42))
    );
    assert!(
        String::from_utf8(output.clone())
            .unwrap()
            .contains("Invalid number input 'pas_un_nombre': expected an integer")
    );

    // input_cell : la saisie suivante est valide et renvoyée telle quelle.
    assert_eq!(
        interp.evaluate_with_io(
            &call(prop_get(var("p"), "input_cell", 4, 6), vec![], 4, 6),
            &mut input,
            &mut output,
        ),
        Ok(Value::Cell(Cell::new(99, 12)))
    );

    // wait imprime le message et consomme une ligne ("ok").
    assert_eq!(
        interp.evaluate_with_io(
            &call(
                prop_get(var("p"), "wait", 6, 1),
                vec![lit(LiteralValue::String("Appuyer sur Entrée".into()))],
                6,
                1,
            ),
            &mut input,
            &mut output,
        ),
        Ok(Value::Null)
    );
    assert!(
        String::from_utf8(output.clone())
            .unwrap()
            .ends_with("Appuyer sur Entrée\n")
    );

    // skip(-1) rejeté.
    assert!(
        interp
            .evaluate_with_io(
                &call(
                    prop_get(var("p"), "skip", 7, 1),
                    vec![lit(LiteralValue::Int(-1))],
                    7,
                    1,
                ),
                &mut input,
                &mut output,
            )
            .is_err()
    );
}

#[test]
fn test_execute_in_global_keeps_inner_blocks_local() {
    let mut interp = Interpreter::new();
    let stmts = vec![
        stmt(
            StatementKind::Var {
                name: "global_var".into(),
                initializer: Some(lit(LiteralValue::Int(10))),
            },
            1,
            1,
        ),
        stmt(
            StatementKind::Block {
                statements: vec![stmt(
                    StatementKind::Var {
                        name: "local_only".into(),
                        initializer: Some(lit(LiteralValue::Int(99))),
                    },
                    2,
                    3,
                )],
            },
            2,
            1,
        ),
    ];

    interp.execute_in_global(&stmts).unwrap();
    assert_eq!(interp.evaluate(&var("global_var")), Ok(Value::Int(10)));
    assert!(interp.evaluate(&var("local_only")).is_err());
}

#[test]
fn test_self_referential_board_equality_and_nested_arrays() {
    let mut interp = Interpreter::new();
    let mut input = Cursor::new(b"".as_slice());
    let mut output = Vec::new();

    // Crée deux plateaux 2x2 identiques `b1` et `b2`, et place `b1` dans lui-même.
    for name in ["b1", "b2"] {
        interp
            .execute_with_io(
                &stmt(
                    StatementKind::Var {
                        name: name.into(),
                        initializer: Some(call(
                            var("Board"),
                            vec![lit(LiteralValue::Int(2)), lit(LiteralValue::Int(2))],
                            1,
                            1,
                        )),
                    },
                    1,
                    1,
                ),
                &mut input,
                &mut output,
            )
            .unwrap();
    }
    interp
        .evaluate_with_io(
            &call(
                prop_get(var("b1"), "set", 2, 1),
                vec![
                    lit(LiteralValue::Int(0)),
                    lit(LiteralValue::Int(0)),
                    var("b1"),
                ],
                2,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();

    // `b1 == b1` vaut true par identité (sans débordement de pile) ; `b1 == b2` vaut false.
    let eq_self = expr(
        ExpressionKind::Binary {
            left: Box::new(var("b1")),
            operator: BinaryOperator::Equal,
            right: Box::new(var("b1")),
        },
        3,
        1,
    );
    assert_eq!(interp.evaluate(&eq_self), Ok(Value::Boolean(true)));

    let eq_other = expr(
        ExpressionKind::Binary {
            left: Box::new(var("b1")),
            operator: BinaryOperator::Equal,
            right: Box::new(var("b2")),
        },
        4,
        1,
    );
    assert_eq!(interp.evaluate(&eq_other), Ok(Value::Boolean(false)));

    // Égalité récursive Int/Float dans des tableaux imbriqués et tailles différentes.
    assert_eq!(
        Value::Array(vec![Value::Array(vec![Value::Int(1)])]),
        Value::Array(vec![Value::Array(vec![Value::Float(1.0)])])
    );
    assert_ne!(
        Value::Array(vec![Value::Int(1), Value::Int(2)]),
        Value::Array(vec![Value::Int(1)])
    );
}

#[test]
fn test_input_cell_reprompts_and_rejects_out_of_range() {
    let mut interp = Interpreter::new();
    let mut input =
        Cursor::new(b"18446744073709551615 0\n0 18446744073709551615\n1 2\n0 0\n".as_slice());
    let mut output = Vec::new();

    interp
        .execute_with_io(
            &stmt(
                StatementKind::Var {
                    name: "p".into(),
                    initializer: Some(call(
                        var("Player"),
                        vec![
                            lit(LiteralValue::String("Alice".into())),
                            lit(LiteralValue::String("A".into())),
                        ],
                        1,
                        1,
                    )),
                },
                1,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();

    // Les coordonnées hors `i64` sont refusées puis redemandées : jamais de repli modulo.
    assert_eq!(
        interp.evaluate_with_io(
            &call(prop_get(var("p"), "input_cell", 2, 4), vec![], 2, 4),
            &mut input,
            &mut output,
        ),
        Ok(Value::Cell(Cell::new(1, 2)))
    );
    let printed = String::from_utf8(output.clone()).unwrap();
    assert_eq!(printed.matches("Invalid cell input").count(), 2);
    assert!(printed.contains("18446744073709551615"));

    // Une saisie valide continue de fonctionner après les refus.
    assert_eq!(
        interp.evaluate_with_io(
            &call(prop_get(var("p"), "input_cell", 3, 5), vec![], 3, 5),
            &mut input,
            &mut output,
        ),
        Ok(Value::Cell(Cell::new(0, 0)))
    );
}

#[test]
fn test_game_win_unknown_player_and_detached_game_errors() {
    // Sans jeu attaché, tous les accès `Game.*` échouent proprement avec position.
    let mut detached = Interpreter::new();
    let err_current = detached
        .evaluate(&prop_get(var("Game"), "current", 2, 3))
        .unwrap_err();
    assert_eq!((err_current.line, err_current.column), (2, 3));
    assert!(err_current.message.contains("No game attached"));

    let err_draw = detached
        .evaluate(&call(prop_get(var("Game"), "draw", 3, 4), vec![], 3, 4))
        .unwrap_err();
    assert_eq!((err_draw.line, err_draw.column), (3, 4));
    assert!(err_draw.message.contains("No game attached"));

    let err_error = detached
        .evaluate(&call(
            prop_get(var("Game"), "error", 4, 5),
            vec![lit(LiteralValue::String("x".into()))],
            4,
            5,
        ))
        .unwrap_err();
    assert_eq!((err_error.line, err_error.column), (4, 5));
    assert!(err_error.message.contains("No game attached"));

    // Avec un jeu attaché, `Game.win` avec un Player non enregistré renvoie une erreur claire.
    let mut attached = Interpreter::new();
    let state = Rc::new(RefCell::new(
        GameState::new(vec![Player::new("Rouge", "R")]).unwrap(),
    ));
    attached.attach_game(state);

    let intruder = call(
        var("Player"),
        vec![
            lit(LiteralValue::String("Intrus".into())),
            lit(LiteralValue::String("Z".into())),
        ],
        5,
        10,
    );
    let err_unknown = attached
        .evaluate(&call(
            prop_get(var("Game"), "win", 5, 2),
            vec![intruder],
            5,
            2,
        ))
        .unwrap_err();
    assert_eq!((err_unknown.line, err_unknown.column), (5, 2));
    assert!(err_unknown.message.contains("Unknown player"));
}

#[test]
fn test_eof_on_read_line_reports_call_position() {
    let mut interp = Interpreter::new();
    let mut input = Cursor::new(b"".as_slice());
    let mut output = Vec::new();

    interp
        .execute_with_io(
            &stmt(
                StatementKind::Var {
                    name: "p".into(),
                    initializer: Some(call(
                        var("Player"),
                        vec![
                            lit(LiteralValue::String("Alice".into())),
                            lit(LiteralValue::String("A".into())),
                        ],
                        1,
                        1,
                    )),
                },
                1,
                1,
            ),
            &mut input,
            &mut output,
        )
        .unwrap();

    let err_num = interp
        .evaluate_with_io(
            &call(prop_get(var("p"), "input_number", 7, 12), vec![], 7, 12),
            &mut input,
            &mut output,
        )
        .unwrap_err();
    assert_eq!((err_num.line, err_num.column), (7, 12));
    assert!(err_num.message.contains("Unexpected end of input"));

    let err_cell = interp
        .evaluate_with_io(
            &call(prop_get(var("p"), "input_cell", 8, 9), vec![], 8, 9),
            &mut input,
            &mut output,
        )
        .unwrap_err();
    assert_eq!((err_cell.line, err_cell.column), (8, 9));

    let err_wait = interp
        .evaluate_with_io(
            &call(
                prop_get(var("p"), "wait", 9, 3),
                vec![lit(LiteralValue::String("pause".into()))],
                9,
                3,
            ),
            &mut input,
            &mut output,
        )
        .unwrap_err();
    assert_eq!((err_wait.line, err_wait.column), (9, 3));
}

#[test]
fn test_argument_validation_order_player_and_board_set() {
    let mut interp = Interpreter::new();

    // `Player` valide `name` avant `symbol`.
    let err_player = interp
        .evaluate(&call(
            var("Player"),
            vec![lit(LiteralValue::Int(1)), lit(LiteralValue::Boolean(true))],
            2,
            1,
        ))
        .unwrap_err();
    assert!(err_player.message.contains("got Int"));

    // `Board.set` valide `row` avant `col`.
    interp
        .execute(&stmt(
            StatementKind::Var {
                name: "b".into(),
                initializer: Some(call(
                    var("Board"),
                    vec![lit(LiteralValue::Int(2)), lit(LiteralValue::Int(2))],
                    3,
                    1,
                )),
            },
            3,
            1,
        ))
        .unwrap();
    let err_set = interp
        .evaluate(&call(
            prop_get(var("b"), "set", 4, 1),
            vec![
                lit(LiteralValue::String("x".into())),
                lit(LiteralValue::Boolean(false)),
                lit(LiteralValue::Null),
            ],
            4,
            1,
        ))
        .unwrap_err();
    assert!(err_set.message.contains("got String"));
}
