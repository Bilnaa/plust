use super::{Flow, Interpreter};
use crate::ast::{
    BinaryOperator, Expression, ExpressionKind, FunctionDeclaration, LiteralValue, LogicalOperator,
    MatchCase, MatchPattern, Statement, StatementKind, UnaryOperator,
};
use crate::error::StackFrame;
use crate::game::{GameSignal, GameState, Player};
use crate::runtime::value::Value;
use std::cell::RefCell;
use std::io::Cursor;
use std::rc::Rc;

// Fabrique une expression placée ligne/colonne données, sans passer par le parser :
// on teste l'interpréteur seul, sur un AST construit à la main.
fn expr(kind: ExpressionKind, line: usize, column: usize) -> Expression {
    Expression { kind, line, column }
}

fn literal(value: LiteralValue) -> Expression {
    expr(ExpressionKind::Literal { value }, 1, 1)
}

// ---------- Opérateurs binaires (bloc 1) ----------

fn binary(left: LiteralValue, operator: BinaryOperator, right: LiteralValue) -> Expression {
    expr(
        ExpressionKind::Binary {
            left: Box::new(literal(left)),
            operator,
            right: Box::new(literal(right)),
        },
        1,
        1,
    )
}

// Int op Int reste Int, un Float dans l'opération donne un Float, `/` donne toujours un
// Float (7 / 2 = 3.5) ; une comparaison donne un Boolean.
#[test]
fn test_arithmetic_keeps_operand_type() {
    use BinaryOperator::*;
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let cases = [
        (L::Int(7), Add, L::Int(2), Value::Int(9)),
        (L::Int(7), Sub, L::Int(2), Value::Int(5)),
        (L::Int(7), Mul, L::Int(2), Value::Int(14)),
        (L::Int(7), Div, L::Int(2), Value::Float(3.5)),
        (L::Int(6), Div, L::Int(2), Value::Float(3.0)),
        (L::Int(1), Add, L::Float(0.5), Value::Float(1.5)),
        (L::Float(2.5), Mul, L::Int(2), Value::Float(5.0)),
        (L::Int(1), Less, L::Float(1.5), Value::Boolean(true)),
        (L::Int(7), Mod, L::Int(2), Value::Int(1)),
        (L::Float(1.5), Add, L::Float(2.0), Value::Float(3.5)),
        (L::Float(5.0), Div, L::Float(2.0), Value::Float(2.5)),
        (L::Int(2), LessEqual, L::Int(2), Value::Boolean(true)),
        (L::Float(2.5), Greater, L::Float(3.0), Value::Boolean(false)),
        (L::Int(7), Mod, L::Float(2.0), Value::Float(1.0)),
        (
            L::String(String::from("Score : ")),
            Add,
            L::String(String::from("A1")),
            Value::String(String::from("Score : A1")),
        ),
    ];

    for (a, op, b, attendu) in cases {
        assert_eq!(interp.evaluate(&binary(a, op, b)), Ok(attendu));
    }
}

// == et != marchent sur tous les types ; deux types différents ne sont égaux que pour Int/Float.
#[test]
fn test_equality_on_any_type() {
    use BinaryOperator::*;
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let cases = [
        (
            L::String(String::from("X")),
            Equal,
            L::String(String::from("X")),
            true,
        ),
        (L::Boolean(true), NotEqual, L::Boolean(false), true),
        (L::Null, Equal, L::Null, true),
        (L::Int(1), Equal, L::String(String::from("1")), false),
        // Int et Float se comparent par valeur : 6 / 2 (= 3.0) == 3
        (L::Int(1), Equal, L::Float(1.0), true),
        (L::Float(3.0), Equal, L::Int(3), true),
        (L::Int(1), NotEqual, L::Float(1.5), true),
    ];

    for (a, op, b, attendu) in cases {
        assert_eq!(
            interp.evaluate(&binary(a, op, b)),
            Ok(Value::Boolean(attendu))
        );
    }
}

// Diviser par zéro ou dépasser i64 est une erreur d'exécution, pas un panic.
#[test]
fn test_int_errors_do_not_panic() {
    use BinaryOperator::*;
    let mut interp = Interpreter::new();

    use LiteralValue as L;
    let zeros = [
        (L::Int(4), Div, L::Int(0)),
        (L::Int(4), Mod, L::Int(0)),
        (L::Float(4.0), Div, L::Float(0.0)),
        (L::Float(4.0), Mod, L::Float(0.0)),
        (L::Int(4), Div, L::Float(0.0)),
    ];
    for (a, op, b) in zeros {
        let erreur = interp.evaluate(&binary(a, op, b)).unwrap_err();
        assert!(erreur.message.contains("Division by zero"));
    }

    let depassements = [
        (L::Int(i64::MAX), Add, L::Int(1)),
        (L::Int(i64::MIN), Sub, L::Int(1)),
        (L::Int(i64::MAX), Mul, L::Int(2)),
        (L::Int(i64::MIN), Mod, L::Int(-1)),
    ];
    for (a, op, b) in depassements {
        let erreur = interp.evaluate(&binary(a, op, b)).unwrap_err();
        assert!(erreur.message.contains("Integer overflow"));
    }
    let negation = interp.evaluate(&unary(UnaryOperator::Negate, L::Int(i64::MIN)));
    assert!(negation.unwrap_err().message.contains("Integer overflow"));

    // L'erreur est placée sur l'expression binaire (ici ligne 4, colonne 9).
    let mut division = binary(L::Int(1), Div, L::Int(0));
    (division.line, division.column) = (4, 9);
    let erreur = interp.evaluate(&division).unwrap_err();
    assert_eq!((erreur.line, erreur.column), (4, 9));
}

// ---------- Unaire et logique (bloc 2) ----------

fn unary(operator: UnaryOperator, right: LiteralValue) -> Expression {
    expr(
        ExpressionKind::Unary {
            operator,
            right: Box::new(literal(right)),
        },
        1,
        1,
    )
}

fn logical(left: Expression, operator: LogicalOperator, right: Expression) -> Expression {
    expr(
        ExpressionKind::Logical {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        },
        1,
        1,
    )
}

// -5, -2.5 et not true ; `-true` est une erreur de type.
#[test]
fn test_unary_negate_and_not() {
    let mut interp = Interpreter::new();

    assert_eq!(
        interp.evaluate(&unary(UnaryOperator::Negate, LiteralValue::Int(5))),
        Ok(Value::Int(-5))
    );
    assert_eq!(
        interp.evaluate(&unary(UnaryOperator::Negate, LiteralValue::Float(2.5))),
        Ok(Value::Float(-2.5))
    );
    assert_eq!(
        interp.evaluate(&unary(UnaryOperator::Not, LiteralValue::Boolean(true))),
        Ok(Value::Boolean(false))
    );
    assert!(
        interp
            .evaluate(&unary(UnaryOperator::Negate, LiteralValue::Boolean(true)))
            .is_err()
    );
    assert!(
        interp
            .evaluate(&unary(UnaryOperator::Not, LiteralValue::Int(5)))
            .is_err()
    );
    // "a" + 1 : pas de conversion implicite, c'est une erreur de type.
    let melange = binary(
        LiteralValue::String(String::from("a")),
        BinaryOperator::Add,
        LiteralValue::Int(1),
    );
    assert!(interp.evaluate(&melange).is_err());
}

// and et or : la droite décide quand la gauche ne suffit pas ; sinon elle n'est
// jamais évaluée (court-circuit, la variable inconnue provoquerait une erreur).
#[test]
fn test_logical_short_circuit() {
    let mut interp = Interpreter::new();
    let inconnue = || {
        expr(
            ExpressionKind::Variable {
                name: String::from("inconnue"),
            },
            1,
            1,
        )
    };

    let et = logical(
        literal(LiteralValue::Boolean(false)),
        LogicalOperator::And,
        inconnue(),
    );
    assert_eq!(interp.evaluate(&et), Ok(Value::Boolean(false)));

    let ou = logical(
        literal(LiteralValue::Boolean(true)),
        LogicalOperator::Or,
        inconnue(),
    );
    assert_eq!(interp.evaluate(&ou), Ok(Value::Boolean(true)));

    let b = |v| literal(LiteralValue::Boolean(v));
    assert_eq!(
        interp.evaluate(&logical(b(true), LogicalOperator::And, b(false))),
        Ok(Value::Boolean(false))
    );
    assert_eq!(
        interp.evaluate(&logical(b(false), LogicalOperator::Or, b(true))),
        Ok(Value::Boolean(true))
    );

    // Les opérandes de and / or doivent être des Boolean.
    let cinq = || literal(LiteralValue::Int(5));
    assert!(
        interp
            .evaluate(&logical(b(true), LogicalOperator::And, cinq()))
            .is_err()
    );
    assert!(
        interp
            .evaluate(&logical(cinq(), LogicalOperator::Or, b(true)))
            .is_err()
    );
}

// ---------- Statements (bloc 3) ----------

fn stmt(kind: StatementKind) -> Statement {
    Statement {
        kind,
        line: 1,
        column: 1,
    }
}

fn var(name: &str, value: Expression) -> Statement {
    stmt(StatementKind::Var {
        name: String::from(name),
        initializer: Some(value),
    })
}

fn variable(name: &str) -> Expression {
    expr(
        ExpressionKind::Variable {
            name: String::from(name),
        },
        1,
        1,
    )
}

// `nom = valeur;` en tant qu'instruction
fn assign(name: &str, value: Expression) -> Statement {
    let assignment = expr(
        ExpressionKind::VariableAssignment {
            name: String::from(name),
            value: Box::new(value),
        },
        1,
        1,
    );
    stmt(StatementKind::Expression {
        expression: assignment,
    })
}

fn block(statements: Vec<Statement>) -> Statement {
    stmt(StatementKind::Block { statements })
}

// var score = 1; { var score = 99; } { score = 5; }
// Le `var` du bloc masque puis disparaît ; l'affectation remonte modifier la variable extérieure.
// Lire `scor` (faute de frappe, ligne 7 colonne 3) est une erreur placée sur l'expression fautive.
#[test]
fn test_var_assignment_and_block_scope() {
    let mut interp = Interpreter::new();
    let int = |n| literal(LiteralValue::Int(n));

    interp.execute(&var("score", int(1))).unwrap();
    interp.execute(&block(vec![var("score", int(99))])).unwrap();
    assert_eq!(interp.evaluate(&variable("score")), Ok(Value::Int(1)));

    interp
        .execute(&block(vec![assign("score", int(5))]))
        .unwrap();
    assert_eq!(interp.evaluate(&variable("score")), Ok(Value::Int(5)));

    // affecter une variable jamais déclarée est une erreur
    assert!(interp.execute(&assign("inconnue", int(0))).is_err());
    let faute = expr(
        ExpressionKind::Variable {
            name: String::from("scor"),
        },
        7,
        3,
    );
    let erreur = interp.evaluate(&faute).unwrap_err();
    assert_eq!((erreur.line, erreur.column), (7, 3));
}

// { var tmp = 1; inconnue; } échoue au milieu : le scope du bloc doit quand même être fermé,
// sinon `tmp` fuit dans la suite du programme.
#[test]
fn test_block_closes_scope_even_on_error() {
    let mut interp = Interpreter::new();
    let fautif = stmt(StatementKind::Expression {
        expression: variable("inconnue"),
    });

    let resultat = interp.execute(&block(vec![
        var("tmp", literal(LiteralValue::Int(1))),
        fautif,
    ]));
    assert!(resultat.is_err());
    assert!(interp.evaluate(&variable("tmp")).is_err());
}

// var i = 0; while (i < 3) { i = i + 1; }  → i vaut 3.
// if (5) { } est une erreur de type : une condition doit être un Boolean.
#[test]
fn test_while_and_if_condition_must_be_boolean() {
    let mut interp = Interpreter::new();
    let int = |n| literal(LiteralValue::Int(n));
    let i = || variable("i");

    interp.execute(&var("i", int(0))).unwrap();
    let condition = expr(
        ExpressionKind::Binary {
            left: Box::new(i()),
            operator: BinaryOperator::Less,
            right: Box::new(int(3)),
        },
        1,
        1,
    );
    let increment = expr(
        ExpressionKind::Binary {
            left: Box::new(i()),
            operator: BinaryOperator::Add,
            right: Box::new(int(1)),
        },
        1,
        1,
    );
    let boucle = stmt(StatementKind::While {
        condition,
        body: Box::new(block(vec![assign("i", increment)])),
    });
    interp.execute(&boucle).unwrap();
    assert_eq!(interp.evaluate(&i()), Ok(Value::Int(3)));

    let si = stmt(StatementKind::If {
        condition: int(5),
        then_branch: Box::new(block(vec![])),
        else_branch: None,
    });
    assert!(interp.execute(&si).is_err());
}

// ---------- Tableaux, fonctions, appels, return et for (story #10) ----------

fn int(n: i64) -> Expression {
    literal(LiteralValue::Int(n))
}

fn bin_expr(left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
    expr(
        ExpressionKind::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        },
        1,
        1,
    )
}

fn call_at(name: &str, arguments: Vec<Expression>, line: usize, column: usize) -> Expression {
    expr(
        ExpressionKind::FunctionCall {
            callee: Box::new(expr(
                ExpressionKind::Variable {
                    name: String::from(name),
                },
                line,
                column,
            )),
            arguments,
        },
        line,
        column,
    )
}

fn call(name: &str, arguments: Vec<Expression>) -> Expression {
    call_at(name, arguments, 1, 1)
}

fn ret(value: Option<Expression>) -> Statement {
    stmt(StatementKind::Return { value })
}

fn func(name: &str, parameters: &[&str], body: Vec<Statement>) -> FunctionDeclaration {
    FunctionDeclaration {
        name: String::from(name),
        parameters: parameters.iter().map(|p| String::from(*p)).collect(),
        body,
        line: 1,
        column: 1,
    }
}

fn array_expr(values: Vec<Expression>) -> Expression {
    expr(ExpressionKind::Array { values }, 1, 1)
}

// Évaluation d'un tableau littéral dans l'ordre, `type_name` == "Array" et égalité élément par élément.
#[test]
fn test_array_literal_and_type_name() {
    let mut interp = Interpreter::new();
    interp
        .execute(&var("log", literal(LiteralValue::String(String::new()))))
        .unwrap();

    // Chaque élément est évalué de gauche à droite.
    let append = |s: &str| {
        expr(
            ExpressionKind::VariableAssignment {
                name: String::from("log"),
                value: Box::new(bin_expr(
                    variable("log"),
                    BinaryOperator::Add,
                    literal(LiteralValue::String(String::from(s))),
                )),
            },
            1,
            1,
        )
    };
    let arr = array_expr(vec![append("a"), append("b"), append("c")]);
    let val = interp.evaluate(&arr).unwrap();
    assert_eq!(val.type_name(), "Array");
    assert_eq!(
        val,
        Value::Array(vec![
            Value::String(String::from("a")),
            Value::String(String::from("ab")),
            Value::String(String::from("abc")),
        ])
    );

    // Tableau vide et égalité numérique Int/Float à l'intérieur des tableaux.
    assert_eq!(
        interp.evaluate(&array_expr(vec![])),
        Ok(Value::Array(vec![]))
    );
    let eq_arr = bin_expr(
        array_expr(vec![int(1), int(2)]),
        BinaryOperator::Equal,
        array_expr(vec![literal(LiteralValue::Float(1.0)), int(2)]),
    );
    assert_eq!(interp.evaluate(&eq_arr), Ok(Value::Boolean(true)));
}

// fun fact(n) { if (n <= 1) { return 1; } return n * fact(n - 1); } → fact(5) == 120.
#[test]
fn test_factorial_recursive() {
    let mut interp = Interpreter::new();
    let fact_decl = func(
        "fact",
        &["n"],
        vec![
            stmt(StatementKind::If {
                condition: bin_expr(variable("n"), BinaryOperator::LessEqual, int(1)),
                then_branch: Box::new(block(vec![ret(Some(int(1)))])),
                else_branch: None,
            }),
            ret(Some(bin_expr(
                variable("n"),
                BinaryOperator::Mul,
                call(
                    "fact",
                    vec![bin_expr(variable("n"), BinaryOperator::Sub, int(1))],
                ),
            ))),
        ],
    );
    interp.define_function(fact_decl);

    assert_eq!(
        interp.evaluate(&call("fact", vec![int(0)])),
        Ok(Value::Int(1))
    );
    assert_eq!(
        interp.evaluate(&call("fact", vec![int(5)])),
        Ok(Value::Int(120))
    );
}

// fun fib(n) { if (n <= 1) { return n; } return fib(n - 1) + fib(n - 2); } → fib(7) == 13.
#[test]
fn test_fibonacci_recursive() {
    let mut interp = Interpreter::new();
    let fib_decl = func(
        "fib",
        &["n"],
        vec![
            stmt(StatementKind::If {
                condition: bin_expr(variable("n"), BinaryOperator::LessEqual, int(1)),
                then_branch: Box::new(block(vec![ret(Some(variable("n")))])),
                else_branch: None,
            }),
            ret(Some(bin_expr(
                call(
                    "fib",
                    vec![bin_expr(variable("n"), BinaryOperator::Sub, int(1))],
                ),
                BinaryOperator::Add,
                call(
                    "fib",
                    vec![bin_expr(variable("n"), BinaryOperator::Sub, int(2))],
                ),
            ))),
        ],
    );
    interp.define_function(fib_decl);

    assert_eq!(
        interp.evaluate(&call("fib", vec![int(0)])),
        Ok(Value::Int(0))
    );
    assert_eq!(
        interp.evaluate(&call("fib", vec![int(1)])),
        Ok(Value::Int(1))
    );
    assert_eq!(
        interp.evaluate(&call("fib", vec![int(7)])),
        Ok(Value::Int(13))
    );
}

// Return anticipé dans un `if`, un `while`, un `for` et un bloc :
// les instructions restantes ne s'exécutent pas et les scopes ouverts sont bien fermés.
#[test]
fn test_early_return_in_if_while_for_and_block() {
    let mut interp = Interpreter::new();
    interp
        .execute(&var("touched", literal(LiteralValue::Boolean(false))))
        .unwrap();

    // Return dans `if` : n'exécute ni `else` ni la suite du corps.
    let in_if = func(
        "in_if",
        &["cond"],
        vec![
            stmt(StatementKind::If {
                condition: variable("cond"),
                then_branch: Box::new(block(vec![ret(Some(int(10)))])),
                else_branch: Some(Box::new(block(vec![
                    assign("touched", literal(LiteralValue::Boolean(true))),
                    ret(Some(int(20))),
                ]))),
            }),
            assign("touched", literal(LiteralValue::Boolean(true))),
            ret(Some(int(99))),
        ],
    );
    interp.define_function(in_if);
    assert_eq!(
        interp.evaluate(&call("in_if", vec![literal(LiteralValue::Boolean(true))])),
        Ok(Value::Int(10))
    );
    assert_eq!(
        interp.evaluate(&variable("touched")),
        Ok(Value::Boolean(false))
    );

    // Return au milieu d'un `while` : sort immédiatement de la boucle.
    let in_while = func(
        "in_while",
        &[],
        vec![
            var("i", int(0)),
            stmt(StatementKind::While {
                condition: bin_expr(variable("i"), BinaryOperator::Less, int(10)),
                body: Box::new(block(vec![
                    assign("i", bin_expr(variable("i"), BinaryOperator::Add, int(1))),
                    stmt(StatementKind::If {
                        condition: bin_expr(variable("i"), BinaryOperator::Equal, int(3)),
                        then_branch: Box::new(block(vec![ret(Some(variable("i")))])),
                        else_branch: None,
                    }),
                ])),
            }),
            ret(Some(int(-1))),
        ],
    );
    interp.define_function(in_while);
    assert_eq!(
        interp.evaluate(&call("in_while", vec![])),
        Ok(Value::Int(3))
    );

    // Return au milieu d'un `for` : sort immédiatement et ferme le scope d'itération.
    let in_for = func(
        "in_for",
        &[],
        vec![
            stmt(StatementKind::For {
                variable: String::from("x"),
                iterable: array_expr(vec![int(5), int(7), int(9)]),
                body: Box::new(block(vec![stmt(StatementKind::If {
                    condition: bin_expr(variable("x"), BinaryOperator::Equal, int(7)),
                    then_branch: Box::new(block(vec![ret(Some(variable("x")))])),
                    else_branch: None,
                })])),
            }),
            ret(Some(int(-1))),
        ],
    );
    interp.define_function(in_for);
    assert_eq!(interp.evaluate(&call("in_for", vec![])), Ok(Value::Int(7)));

    // Return au top-level (comme la phase `input` en #15) : ferme le bloc et propage `Flow::Return`.
    let flow = interp
        .execute(&block(vec![
            var("local_tmp", int(42)),
            ret(Some(variable("local_tmp"))),
            assign("touched", literal(LiteralValue::Boolean(true))),
        ]))
        .unwrap();
    assert_eq!(flow, Flow::Return(Some(Value::Int(42))));
    assert!(interp.evaluate(&variable("local_tmp")).is_err());
    assert_eq!(
        interp.evaluate(&variable("touched")),
        Ok(Value::Boolean(false))
    );
}

// `return;` sans valeur et fonction sans `return` renvoient tous deux `Value::Null`.
#[test]
fn test_return_without_value_and_implicit_null() {
    let mut interp = Interpreter::new();
    interp.define_function(func("empty_return", &[], vec![ret(None)]));
    interp.define_function(func("no_return", &[], vec![var("x", int(1))]));

    assert_eq!(
        interp.evaluate(&call("empty_return", vec![])),
        Ok(Value::Null)
    );
    assert_eq!(interp.evaluate(&call("no_return", vec![])), Ok(Value::Null));
    assert_eq!(interp.execute(&ret(None)), Ok(Flow::Return(None)));
}

// Erreurs d'arité (trop ou pas assez d'arguments), fonction inconnue et callee non variable.
#[test]
fn test_function_call_errors() {
    let mut interp = Interpreter::new();
    interp.define_function(func(
        "add",
        &["a", "b"],
        vec![ret(Some(bin_expr(
            variable("a"),
            BinaryOperator::Add,
            variable("b"),
        )))],
    ));

    // Pas assez d'arguments
    let err_few = interp
        .evaluate(&call_at("add", vec![int(1)], 4, 2))
        .unwrap_err();
    assert_eq!(
        err_few.message,
        "Function 'add' expects 2 argument(s), got 1"
    );
    assert_eq!((err_few.line, err_few.column), (4, 2));

    // Trop d'arguments
    let err_many = interp
        .evaluate(&call_at("add", vec![int(1), int(2), int(3)], 6, 8))
        .unwrap_err();
    assert_eq!(
        err_many.message,
        "Function 'add' expects 2 argument(s), got 3"
    );
    assert_eq!((err_many.line, err_many.column), (6, 8));

    // Fonction inconnue
    let err_unknown = interp
        .evaluate(&call_at("ghost", vec![], 9, 5))
        .unwrap_err();
    assert_eq!(err_unknown.message, "Unknown function 'ghost'");
    assert_eq!((err_unknown.line, err_unknown.column), (9, 5));

    // Callee non variable (ex. `1()`)
    let non_var_call = expr(
        ExpressionKind::FunctionCall {
            callee: Box::new(int(1)),
            arguments: vec![],
        },
        11,
        3,
    );
    let err_callee = interp.evaluate(&non_var_call).unwrap_err();
    assert_eq!((err_callee.line, err_callee.column), (11, 3));
}

// `for (x in [1, 2, 3, 4]) { total = total + x; }` → total == 10, et `x` ne fuit pas.
#[test]
fn test_for_loop_sum_and_scope_cleanup() {
    let mut interp = Interpreter::new();
    interp.execute(&var("total", int(0))).unwrap();

    let loop_stmt = stmt(StatementKind::For {
        variable: String::from("x"),
        iterable: array_expr(vec![int(1), int(2), int(3), int(4)]),
        body: Box::new(block(vec![assign(
            "total",
            bin_expr(variable("total"), BinaryOperator::Add, variable("x")),
        )])),
    });
    assert_eq!(interp.execute(&loop_stmt), Ok(Flow::Normal));
    assert_eq!(interp.evaluate(&variable("total")), Ok(Value::Int(10)));
    // La variable de boucle disparaît après le `for`.
    assert!(interp.evaluate(&variable("x")).is_err());

    // Tableau vide : corps jamais exécuté.
    let empty_loop = stmt(StatementKind::For {
        variable: String::from("x"),
        iterable: array_expr(vec![]),
        body: Box::new(stmt(StatementKind::Expression {
            expression: variable("inconnue"),
        })),
    });
    assert_eq!(interp.execute(&empty_loop), Ok(Flow::Normal));

    // Erreur dans le corps d'un `for` : le scope d'itération est quand même refermé.
    let failing_loop = stmt(StatementKind::For {
        variable: String::from("leaked"),
        iterable: array_expr(vec![int(1)]),
        body: Box::new(stmt(StatementKind::Expression {
            expression: variable("inconnue"),
        })),
    });
    assert!(interp.execute(&failing_loop).is_err());
    assert!(interp.evaluate(&variable("leaked")).is_err());
}

// `for` sur un non-Array renvoie une erreur à la position de l'iterable.
#[test]
fn test_for_loop_non_array_error() {
    let mut interp = Interpreter::new();
    let bad_iterable = expr(
        ExpressionKind::Literal {
            value: LiteralValue::Int(42),
        },
        8,
        12,
    );
    let loop_stmt = stmt(StatementKind::For {
        variable: String::from("x"),
        iterable: bad_iterable,
        body: Box::new(block(vec![])),
    });

    let err = interp.execute(&loop_stmt).unwrap_err();
    assert_eq!(err.message, "for expects an Array, got Int");
    assert_eq!((err.line, err.column), (8, 12));
}

// Une fonction ne voit que le scope global, jamais les locales de l'appelant ;
// celles-ci sont restaurées même en cas d'erreur.
#[test]
fn test_function_scope_isolation() {
    let mut interp = Interpreter::new();
    interp.execute(&var("global_v", int(10))).unwrap();

    // Tente de lire la variable locale `secret` de l'appelant → doit échouer.
    interp.define_function(func(
        "peek_secret",
        &[],
        vec![ret(Some(variable("secret")))],
    ));
    // Modifie le global et renvoie sa nouvelle valeur.
    interp.define_function(func(
        "bump_global",
        &[],
        vec![
            assign(
                "global_v",
                bin_expr(variable("global_v"), BinaryOperator::Add, int(5)),
            ),
            ret(Some(variable("global_v"))),
        ],
    ));

    // Bloc appelant avec une variable locale `secret`.
    let caller_ok = block(vec![
        var("secret", int(99)),
        assign("global_v", call("bump_global", vec![])),
        // `secret` est toujours intact après l'appel.
        ret(Some(variable("secret"))),
    ]);
    assert_eq!(
        interp.execute(&caller_ok),
        Ok(Flow::Return(Some(Value::Int(99))))
    );
    assert_eq!(interp.evaluate(&variable("global_v")), Ok(Value::Int(15)));

    // Appel qui échoue parce que `secret` n'est pas visible dans `peek_secret` :
    // le scope de l'appelant et le scope global restent cohérents ensuite.
    let caller_err = block(vec![
        var("secret", int(99)),
        stmt(StatementKind::Expression {
            expression: call("peek_secret", vec![]),
        }),
    ]);
    let err = interp.execute(&caller_err).unwrap_err();
    assert!(err.message.contains("Unknown variable 'secret'"));
    assert!(interp.evaluate(&variable("secret")).is_err());
    assert_eq!(interp.evaluate(&variable("global_v")), Ok(Value::Int(15)));
}

// Le paramètre d'une fonction masque une globale homonyme sans la modifier :
// `var x = 10; fun f(x) { x = 99; return x; }` → f() == 99 et la globale x reste 10.
#[test]
fn test_parameter_shadows_global() {
    let mut interp = Interpreter::new();
    interp.execute(&var("x", int(10))).unwrap();

    interp.define_function(func(
        "f",
        &["x"],
        vec![assign("x", int(99)), ret(Some(variable("x")))],
    ));

    assert_eq!(
        interp.evaluate(&call("f", vec![int(1)])),
        Ok(Value::Int(99))
    );
    // L'affectation visait le paramètre : la globale est intacte.
    assert_eq!(interp.evaluate(&variable("x")), Ok(Value::Int(10)));
}

// Isolation entre appels imbriqués : `b()` appelé depuis `a()` ne voit ni les paramètres
// ni les locales de `a()`, et les scopes restent propres après un retour comme après une erreur.
#[test]
fn test_nested_calls_do_not_see_caller_locals() {
    let mut interp = Interpreter::new();

    // b_param / b_local tentent de lire des variables qui n'existent que chez l'appelant.
    interp.define_function(func("b_param", &[], vec![ret(Some(variable("p")))]));
    interp.define_function(func("b_local", &[], vec![ret(Some(variable("secret")))]));

    // a_ok(p) : paramètre + locale, retourne p + secret sans appeler b.
    interp.define_function(func(
        "a_ok",
        &["p"],
        vec![
            var("secret", int(7)),
            ret(Some(bin_expr(
                variable("p"),
                BinaryOperator::Add,
                variable("secret"),
            ))),
        ],
    ));
    assert_eq!(
        interp.evaluate(&call("a_ok", vec![int(1)])),
        Ok(Value::Int(8))
    );
    // Après le retour, ni le paramètre ni la locale de a_ok ne fuient.
    assert!(interp.evaluate(&variable("p")).is_err());
    assert!(interp.evaluate(&variable("secret")).is_err());

    // a_err(p) appelle b_local : `secret` n'est pas visible → erreur, et les scopes
    // de a_err sont quand même refermés.
    interp.define_function(func(
        "a_err",
        &["p"],
        vec![
            var("secret", int(7)),
            stmt(StatementKind::Expression {
                expression: call("b_local", vec![]),
            }),
            ret(Some(int(0))),
        ],
    ));
    let err = interp.evaluate(&call("a_err", vec![int(1)])).unwrap_err();
    assert!(err.message.contains("Unknown variable 'secret'"));
    assert!(interp.evaluate(&variable("secret")).is_err());
    assert!(interp.evaluate(&variable("p")).is_err());

    // b_param ne voit pas non plus le paramètre `p` de son appelant.
    interp.define_function(func(
        "a_param",
        &["p"],
        vec![stmt(StatementKind::Expression {
            expression: call("b_param", vec![]),
        })],
    ));
    let err = interp.evaluate(&call("a_param", vec![int(3)])).unwrap_err();
    assert!(err.message.contains("Unknown variable 'p'"));

    // L'interpréteur reste sain : un appel normal réussit encore.
    assert_eq!(
        interp.evaluate(&call("a_ok", vec![int(2)])),
        Ok(Value::Int(9))
    );
}

// `return` dans un `for` au top-level (comme la phase `input` en #15) : le scope
// d'itération est refermé et la variable de boucle masque la variable externe sans la modifier.
#[test]
fn test_for_return_at_top_level_pops_scope_and_masks() {
    let mut interp = Interpreter::new();
    interp.execute(&var("x", int(100))).unwrap();

    let boucle = stmt(StatementKind::For {
        variable: String::from("x"),
        iterable: array_expr(vec![int(1), int(2), int(3)]),
        body: Box::new(block(vec![stmt(StatementKind::If {
            condition: bin_expr(variable("x"), BinaryOperator::Equal, int(2)),
            then_branch: Box::new(block(vec![ret(Some(variable("x")))])),
            else_branch: None,
        })])),
    });
    // Le `return` sort du `for` au top-level et renvoie la valeur de la variable de boucle.
    assert_eq!(
        interp.execute(&boucle),
        Ok(Flow::Return(Some(Value::Int(2))))
    );
    // La variable de boucle a masqué `x` sans la modifier : 100 est intact après le `for`.
    assert_eq!(interp.evaluate(&variable("x")), Ok(Value::Int(100)));

    // La variable de boucle ne fuit jamais non plus sans `return`.
    let boucle2 = stmt(StatementKind::For {
        variable: String::from("y"),
        iterable: array_expr(vec![int(5)]),
        body: Box::new(block(vec![assign("y", int(6))])),
    });
    assert_eq!(interp.execute(&boucle2), Ok(Flow::Normal));
    assert!(interp.evaluate(&variable("y")).is_err());
    assert_eq!(interp.evaluate(&variable("x")), Ok(Value::Int(100)));
}

// Erreur pendant l'évaluation d'un argument : l'appel n'a pas lieu, aucune frame pour la
// fonction appelée n'apparaît, et l'interpréteur reste sain pour un appel suivant.
#[test]
fn test_error_in_argument_skips_call_and_keeps_state_sane() {
    let mut interp = Interpreter::new();
    let div_zero = expr(
        ExpressionKind::Binary {
            left: Box::new(int(1)),
            operator: BinaryOperator::Div,
            right: Box::new(int(0)),
        },
        2,
        7,
    );
    interp.define_function(func("inner", &["x"], vec![ret(Some(variable("x")))]));
    interp.define_function(func(
        "outer",
        &[],
        vec![ret(Some(call_at("inner", vec![div_zero], 5, 3)))],
    ));
    interp.define_function(func("ok_fn", &[], vec![ret(Some(int(42)))]));

    let err = interp
        .evaluate(&call_at("outer", vec![], 10, 1))
        .unwrap_err();
    assert_eq!(err.message, "Division by zero");
    assert_eq!((err.line, err.column), (2, 7));
    // `inner` n'a jamais été appelée : aucune frame ne la mentionne. La seule frame est
    // celle du site d'appel de `outer` dans `<main>` (l'erreur traverse le corps d'`outer`
    // sans franchir de frontière d'appel supplémentaire).
    assert_eq!(err.stack, vec![StackFrame::new("<main>", 10, 1)]);

    // call_depth, current_function et scopes sont sains : tout appel suivant réussit.
    assert_eq!(interp.evaluate(&call("ok_fn", vec![])), Ok(Value::Int(42)));
    assert_eq!(
        interp.evaluate(&call("inner", vec![int(7)])),
        Ok(Value::Int(7))
    );
}

// Bornes exactes de MAX_CALL_DEPTH (256) : 255 niveaux de récursion réussissent,
// 256 échouent avec l'erreur de plafond (pas d'off-by-one).
#[test]
fn test_call_depth_exact_bounds() {
    let mut interp = Interpreter::new();
    interp.define_function(func(
        "count",
        &["n"],
        vec![
            stmt(StatementKind::If {
                condition: bin_expr(variable("n"), BinaryOperator::Equal, int(0)),
                then_branch: Box::new(block(vec![ret(Some(int(0)))])),
                else_branch: None,
            }),
            ret(Some(call(
                "count",
                vec![bin_expr(variable("n"), BinaryOperator::Sub, int(1))],
            ))),
        ],
    ));

    // count(255) : 256 frames imbriquées (count(255) … count(0)), la limite n'est pas atteinte.
    assert_eq!(
        interp.evaluate(&call("count", vec![int(255)])),
        Ok(Value::Int(0))
    );
    // count(256) : un appel de plus, le plafond est atteint au moment d'entrer dans count(0).
    let err = interp.evaluate(&call("count", vec![int(256)])).unwrap_err();
    assert_eq!(err.message, "Maximum call depth exceeded (256)");
}

// `from_program` refuse deux fonctions homonymes : l'ambiguïté ne doit pas être silencieuse.
#[test]
fn test_from_program_rejects_duplicate_functions() {
    let source = "\
game T {
  setup {}
  input {}
  play {}
  end {}
}

fun x() { return 1; }
fun x() { return 2; }
";
    let program = crate::antlr::parse(source).expect("programme valide");
    let err = match Interpreter::from_program(&program) {
        Err(e) => e,
        Ok(_) => panic!("les fonctions homonymes doivent être rejetées"),
    };
    assert_eq!(err.message, "Function 'x' declared multiple times");
}

// Les arguments sont évalués strictement de gauche à droite avant l'entrée dans la fonction.
#[test]
fn test_argument_evaluation_order_left_to_right() {
    let mut interp = Interpreter::new();
    interp
        .execute(&var("trace", literal(LiteralValue::String(String::new()))))
        .unwrap();

    interp.define_function(func(
        "record",
        &["tag"],
        vec![
            assign(
                "trace",
                bin_expr(variable("trace"), BinaryOperator::Add, variable("tag")),
            ),
            ret(Some(variable("tag"))),
        ],
    ));
    interp.define_function(func(
        "join3",
        &["a", "b", "c"],
        vec![ret(Some(bin_expr(
            bin_expr(variable("a"), BinaryOperator::Add, variable("b")),
            BinaryOperator::Add,
            variable("c"),
        )))],
    ));

    let s = |txt: &str| literal(LiteralValue::String(String::from(txt)));
    let res = interp
        .evaluate(&call(
            "join3",
            vec![
                call("record", vec![s("1")]),
                call("record", vec![s("2")]),
                call("record", vec![s("3")]),
            ],
        ))
        .unwrap();

    assert_eq!(res, Value::String(String::from("123")));
    assert_eq!(
        interp.evaluate(&variable("trace")),
        Ok(Value::String(String::from("123")))
    );
}

// Récursion infinie → RuntimeError au plafond (256), jamais de stack overflow Rust ;
// l'interpréteur reste utilisable après l'erreur (`call_depth` remis à 0).
#[test]
fn test_max_call_depth_prevents_stack_overflow() {
    let mut interp = Interpreter::new();
    interp.define_function(func(
        "inf",
        &[],
        vec![ret(Some(call_at("inf", vec![], 20, 5)))],
    ));
    interp.define_function(func("ok_fn", &[], vec![ret(Some(int(42)))]));

    let err = interp.evaluate(&call_at("inf", vec![], 10, 1)).unwrap_err();
    assert_eq!(err.message, "Maximum call depth exceeded (256)");
    assert_eq!((err.line, err.column), (20, 5));
    // La frame la plus profonde est au sommet (index 0) et `<main>` est en bas.
    assert_eq!(err.stack.len(), 256);
    assert_eq!(err.stack.first(), Some(&StackFrame::new("inf", 20, 5)));
    assert_eq!(err.stack.last(), Some(&StackFrame::new("<main>", 10, 1)));

    // Après l'erreur, la profondeur est revenue à 0 : un appel normal réussit.
    assert_eq!(interp.evaluate(&call("ok_fn", vec![])), Ok(Value::Int(42)));

    // Récursion profonde passant par `if` + `block` + `binary` + `return` : ne déborde pas la pile Rust.
    interp.define_function(func(
        "deep",
        &["n"],
        vec![
            stmt(StatementKind::If {
                condition: bin_expr(variable("n"), BinaryOperator::Greater, int(0)),
                then_branch: Box::new(block(vec![ret(Some(bin_expr(
                    int(1),
                    BinaryOperator::Add,
                    call_at(
                        "deep",
                        vec![bin_expr(variable("n"), BinaryOperator::Sub, int(1))],
                        30,
                        9,
                    ),
                )))])),
                else_branch: None,
            }),
            ret(Some(int(0))),
        ],
    ));
    let err_deep = interp
        .evaluate(&call_at("deep", vec![int(300)], 12, 1))
        .unwrap_err();
    assert_eq!(err_deep.message, "Maximum call depth exceeded (256)");
}

// Stack trace sur erreur imbriquée : `<main>` (10:1) → `outer` (5:3) → `inner` (division par zéro en 2:7).
// Vérifie l'ordre sommet d'abord et le format `Display`.
#[test]
fn test_nested_error_stack_frames_display() {
    let mut interp = Interpreter::new();
    let div_zero = expr(
        ExpressionKind::Binary {
            left: Box::new(int(1)),
            operator: BinaryOperator::Div,
            right: Box::new(int(0)),
        },
        2,
        7,
    );
    interp.define_function(func("inner", &[], vec![ret(Some(div_zero))]));
    interp.define_function(func(
        "outer",
        &[],
        vec![ret(Some(call_at("inner", vec![], 5, 3)))],
    ));

    let err = interp
        .evaluate(&call_at("outer", vec![], 10, 1))
        .unwrap_err();
    assert_eq!(
        err.stack,
        vec![
            StackFrame::new("outer", 5, 3),
            StackFrame::new("<main>", 10, 1),
        ]
    );
    let expected = "\
RuntimeError: Division by zero (2:7)
  at outer (5:3)
  at <main> (10:1)";
    assert_eq!(err.to_string(), expected);
}

// ---------- Intégration avec l'oracle ANTLR (crate::antlr::parse) ----------

// Programme minimal parsé par l'oracle ANTLR, fonctions enregistrées via `from_program`,
// appel évalué via une expression statement et résultat vérifié.
#[test]
fn test_antlr_integration_factorial_and_for() {
    let source = r#"
game T {
  setup {
    var resultat = fact(5);
    var somme = 0;
    for (n in [1, 2, 3, 4]) {
      somme = somme + fact(n);
    }
  }
  input {}
  play {}
  end {}
}

fun fact(n) {
  if (n <= 1) {
    return 1;
  }
  return n * fact(n - 1);
}
"#;

    let program = crate::antlr::parse(source).expect("le programme minimal doit se parser");
    let mut interp = Interpreter::from_program(&program).unwrap();

    // Exécution des instructions de `setup` (contenant des appels de fonction et un `for`).
    for statement in &program.game.setup {
        assert_eq!(interp.execute(statement), Ok(Flow::Normal));
    }
    assert_eq!(interp.evaluate(&variable("resultat")), Ok(Value::Int(120)));
    // 1! + 2! + 3! + 4! = 1 + 2 + 6 + 24 = 33
    assert_eq!(interp.evaluate(&variable("somme")), Ok(Value::Int(33)));

    // Appel supplémentaire via une expression statement.
    let call_stmt = stmt(StatementKind::Expression {
        expression: expr(
            ExpressionKind::VariableAssignment {
                name: String::from("resultat"),
                value: Box::new(call("fact", vec![int(6)])),
            },
            1,
            1,
        ),
    });
    assert_eq!(interp.execute(&call_stmt), Ok(Flow::Normal));
    assert_eq!(interp.evaluate(&variable("resultat")), Ok(Value::Int(720)));
}

// Stack trace sur un vrai programme parsé par l'oracle ANTLR avec positions 1-based réelles.
#[test]
fn test_antlr_integration_nested_stack_trace() {
    let source = "\
game T {
  setup {
    a();
  }
  input {}
  play {}
  end {}
}

fun a() {
  return b();
}

fun b() {
  return 1 / 0;
}
";

    let program = crate::antlr::parse(source).expect("programme valide");
    let mut interp = Interpreter::from_program(&program).unwrap();

    let err = interp.execute(&program.game.setup[0]).unwrap_err();
    let expected = "\
RuntimeError: Division by zero (15:10)
  at a (11:10)
  at <main> (3:5)";
    assert_eq!(err.to_string(), expected);
}

// Un flottant non fini rendrait `Eq` incohérent (`x == x` faux) : le débordement est refusé.
#[test]
fn test_float_overflow_is_runtime_error() {
    use BinaryOperator::*;
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let mut big = 10f64;
    for _ in 0..308 {
        big *= 10.0;
    }
    let err = interp
        .evaluate(&binary(L::Float(big), Mul, L::Float(10.0)))
        .unwrap_err();
    assert!(err.message.contains("Float overflow"), "{}", err.message);

    // Les valeurs finies restent acceptées.
    assert_eq!(
        interp.evaluate(&binary(L::Float(1.5), Mul, L::Float(2.0))),
        Ok(Value::Float(3.0))
    );
}

// Égalité `Int`/`Float` exacte : la conversion `as f64` perdrait la précision au-delà de 2^53.
#[test]
fn test_int_float_equality_is_exact_beyond_2_pow_53() {
    use BinaryOperator::*;
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let two_pow_53 = 9_007_199_254_740_992_i64;
    assert_eq!(
        interp.evaluate(&binary(
            L::Int(two_pow_53),
            Equal,
            L::Float(two_pow_53 as f64)
        )),
        Ok(Value::Boolean(true))
    );
    // 2^53 + 1 n'est pas représentable en f64 : `as f64` retomberait sur 2^53.
    assert_eq!(
        interp.evaluate(&binary(
            L::Int(two_pow_53 + 1),
            Equal,
            L::Float(two_pow_53 as f64)
        )),
        Ok(Value::Boolean(false))
    );
    assert_eq!(
        interp.evaluate(&binary(
            L::Int(two_pow_53 + 1),
            NotEqual,
            L::Float(two_pow_53 as f64)
        )),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Int(1), Equal, L::Float(1.5))),
        Ok(Value::Boolean(false))
    );
    // 2^63 est hors de la plage `i64` : jamais égal à `i64::MAX`.
    assert_eq!(
        interp.evaluate(&binary(
            L::Int(i64::MAX),
            Equal,
            L::Float(9_223_372_036_854_775_808.0)
        )),
        Ok(Value::Boolean(false))
    );
}

// Les comparaisons `Int`/`Float` suivent la même règle exacte que `==`.
#[test]
fn test_int_float_comparisons_follow_exact_equality_beyond_2_pow_53() {
    use BinaryOperator::*;
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let two_pow_53 = 9_007_199_254_740_992_i64;
    let above = two_pow_53 + 1;

    // 2^53 + 1 n'est pas représentable en `f64` : l'entier est strictement supérieur à 2^53.0, donc
    // `>` et `>=` sont vrais, `<` et `<=` faux — cohérent avec `==` qui vaut faux.
    for (op, integer_is_greater) in [
        (Less, false),
        (LessEqual, false),
        (Greater, true),
        (GreaterEqual, true),
    ] {
        assert_eq!(
            interp.evaluate(&binary(L::Int(above), op, L::Float(two_pow_53 as f64))),
            Ok(Value::Boolean(integer_is_greater)),
            "{op:?} Int({above}) vs Float(2^53) : l'entier est plus grand"
        );
        assert_eq!(
            interp.evaluate(&binary(L::Float(two_pow_53 as f64), op, L::Int(above))),
            Ok(Value::Boolean(!integer_is_greater)),
            "{op:?} Float(2^53) vs Int({above}) : le flottant est plus petit"
        );
    }

    // Cas courants, dans les deux sens et avec des valeurs négatives fractionnaires.
    assert_eq!(
        interp.evaluate(&binary(L::Int(1), Less, L::Float(1.5))),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Int(2), Greater, L::Float(1.5))),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Float(1.5), LessEqual, L::Int(2))),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Int(-1), Greater, L::Float(-1.5))),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Int(-2), Less, L::Float(-1.5))),
        Ok(Value::Boolean(true))
    );
    // Valeur entière représentable : égalité et comparaisons larges cohérentes.
    assert_eq!(
        interp.evaluate(&binary(L::Int(4), LessEqual, L::Float(4.0))),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Int(4), GreaterEqual, L::Float(4.0))),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(L::Int(4), Greater, L::Float(4.0))),
        Ok(Value::Boolean(false))
    );
    // i64::MAX reste inférieur à 2^63.
    assert_eq!(
        interp.evaluate(&binary(
            L::Int(i64::MAX),
            Less,
            L::Float(9_223_372_036_854_775_808.0)
        )),
        Ok(Value::Boolean(true))
    );
    assert_eq!(
        interp.evaluate(&binary(
            L::Int(i64::MIN),
            Greater,
            L::Float(-9_223_372_036_854_775_808.0)
        )),
        Ok(Value::Boolean(false))
    );
}

// ---------- Pattern matching (#14) ----------

const MATCH_POS: (usize, usize) = (7, 3);

fn match_case(pattern: MatchPattern, guard: Option<Expression>, result: Expression) -> MatchCase {
    MatchCase {
        pattern,
        guard,
        result,
    }
}

fn match_expr_at(
    subject: Expression,
    cases: Vec<MatchCase>,
    line: usize,
    column: usize,
) -> Expression {
    expr(
        ExpressionKind::Match {
            subject: Box::new(subject),
            cases,
        },
        line,
        column,
    )
}

fn match_expr(subject: Expression, cases: Vec<MatchCase>) -> Expression {
    match_expr_at(subject, cases, MATCH_POS.0, MATCH_POS.1)
}

fn literal_pattern(value: LiteralValue) -> MatchPattern {
    MatchPattern::Literal { value }
}

#[test]
fn test_match_first_matching_case_wins() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    let m = match_expr(
        literal(L::Int(2)),
        vec![
            match_case(
                literal_pattern(L::Int(1)),
                None,
                literal(L::String(String::from("un"))),
            ),
            match_case(
                literal_pattern(L::Int(2)),
                None,
                literal(L::String(String::from("deux"))),
            ),
            match_case(
                MatchPattern::Default,
                None,
                literal(L::String(String::from("autre"))),
            ),
        ],
    );

    assert_eq!(interp.evaluate(&m), Ok(Value::String(String::from("deux"))));
}

#[test]
fn test_match_default_and_every_literal_type() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let cases = [
        (
            L::String(String::from("a")),
            L::String(String::from("a")),
            1,
        ),
        (L::Boolean(true), L::Boolean(true), 2),
        (L::Boolean(false), L::Boolean(false), 3),
        (L::Null, L::Null, 4),
    ];

    for (subject, pattern, expected) in cases {
        let m = match_expr(
            literal(subject),
            vec![match_case(
                literal_pattern(pattern),
                None,
                literal(L::Int(expected)),
            )],
        );
        assert_eq!(interp.evaluate(&m), Ok(Value::Int(expected)));
    }

    // Aucun cas ne correspond : `_` prend le relais.
    let m = match_expr(
        literal(L::Int(9)),
        vec![
            match_case(
                literal_pattern(L::Int(1)),
                None,
                literal(L::String(String::from("un"))),
            ),
            match_case(
                MatchPattern::Default,
                None,
                literal(L::String(String::from("autre"))),
            ),
        ],
    );
    assert_eq!(
        interp.evaluate(&m),
        Ok(Value::String(String::from("autre")))
    );
}

// DECISIONS.md « Égalité » : `case 1` doit filtrer `1.0`.
#[test]
fn test_match_literal_follows_int_float_equality() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let m = match_expr(
        literal(L::Float(1.0)),
        vec![match_case(
            literal_pattern(L::Int(1)),
            None,
            literal(L::String(String::from("un"))),
        )],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::String(String::from("un"))));

    let m = match_expr(
        literal(L::Int(2)),
        vec![match_case(
            literal_pattern(L::Float(2.0)),
            None,
            literal(L::String(String::from("deux"))),
        )],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::String(String::from("deux"))));
}

#[test]
fn test_match_or_pattern() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    for value in [1, 2, 3] {
        let m = match_expr(
            literal(L::Int(value)),
            vec![
                match_case(
                    MatchPattern::Or {
                        values: vec![
                            literal_pattern(L::Int(1)),
                            literal_pattern(L::Int(2)),
                            literal_pattern(L::Int(3)),
                        ],
                    },
                    None,
                    literal(L::String(String::from("petit"))),
                ),
                match_case(
                    MatchPattern::Default,
                    None,
                    literal(L::String(String::from("autre"))),
                ),
            ],
        );
        assert_eq!(
            interp.evaluate(&m),
            Ok(Value::String(String::from("petit")))
        );
    }
}

#[test]
fn test_match_binding_and_guard() {
    use BinaryOperator::*;
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let binding = MatchPattern::Binding {
        name: String::from("n"),
    };
    let guard = expr(
        ExpressionKind::Binary {
            left: Box::new(variable("n")),
            operator: Greater,
            right: Box::new(literal(L::Int(10))),
        },
        1,
        1,
    );
    let result = expr(
        ExpressionKind::Binary {
            left: Box::new(variable("n")),
            operator: Add,
            right: Box::new(literal(L::Int(1))),
        },
        1,
        1,
    );

    let m = match_expr(
        literal(L::Int(12)),
        vec![
            match_case(binding.clone(), Some(guard), result),
            match_case(MatchPattern::Default, None, literal(L::Int(0))),
        ],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::Int(13)));

    // Garde fausse : la branche suivante s'applique.
    let m = match_expr(
        literal(L::Int(5)),
        vec![
            match_case(
                binding,
                Some(expr(
                    ExpressionKind::Binary {
                        left: Box::new(variable("n")),
                        operator: Greater,
                        right: Box::new(literal(L::Int(10))),
                    },
                    1,
                    1,
                )),
                literal(L::Int(1)),
            ),
            match_case(MatchPattern::Default, None, literal(L::Int(0))),
        ],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::Int(0)));
}

#[test]
fn test_match_binding_is_local_and_does_not_shadow_forever() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    interp.execute(&var("n", literal(L::Int(7)))).unwrap();

    let m = match_expr(
        literal(L::Int(3)),
        vec![match_case(
            MatchPattern::Binding {
                name: String::from("n"),
            },
            None,
            variable("n"),
        )],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::Int(3)));
    assert_eq!(interp.evaluate(&variable("n")), Ok(Value::Int(7)));

    // Une variable liée n'existe pas après le match.
    let m = match_expr(
        literal(L::Int(3)),
        vec![match_case(
            MatchPattern::Binding {
                name: String::from("temporaire"),
            },
            None,
            variable("temporaire"),
        )],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::Int(3)));
    assert!(interp.evaluate(&variable("temporaire")).is_err());
}

#[test]
fn test_match_guard_must_be_boolean() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    let m = match_expr(
        literal(L::Int(1)),
        vec![match_case(
            MatchPattern::Default,
            Some(literal(L::Int(1))),
            literal(L::Null),
        )],
    );

    let error = interp.evaluate(&m).unwrap_err();
    assert_eq!(error.message, "Condition must be a Boolean, got Int");
    assert_eq!((error.line, error.column), (1, 1));
}

#[test]
fn test_match_closes_scope_when_guard_fails() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    interp.execute(&var("x", literal(L::Int(99)))).unwrap();

    let m = match_expr(
        literal(L::Int(1)),
        vec![match_case(
            MatchPattern::Binding {
                name: String::from("x"),
            },
            Some(variable("inconnue")),
            literal(L::Null),
        )],
    );
    let error = interp.evaluate(&m).unwrap_err();
    assert_eq!(error.message, "Unknown variable 'inconnue'");
    assert_eq!(interp.evaluate(&variable("x")), Ok(Value::Int(99)));
}

#[test]
fn test_match_without_matching_case_is_runtime_error() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();

    let m = match_expr(
        literal(L::Int(9)),
        vec![match_case(
            literal_pattern(L::Int(1)),
            None,
            literal(L::Null),
        )],
    );
    let error = interp.evaluate(&m).unwrap_err();
    assert_eq!(error.message, "No match case matched 9");
    assert_eq!((error.line, error.column), MATCH_POS);

    // `match (x) {}` est accepté par le parser mais n'a aucune valeur au runtime.
    let vide = match_expr(literal(L::Int(9)), Vec::new());
    let error = interp.evaluate(&vide).unwrap_err();
    assert_eq!(error.message, "No match case matched 9");

    // Une String est quotée pour ne pas se confondre avec `null` ou un nombre.
    let m = match_expr(
        literal(L::String(String::from("null"))),
        vec![match_case(
            literal_pattern(L::Int(1)),
            None,
            literal(L::Null),
        )],
    );
    let error = interp.evaluate(&m).unwrap_err();
    assert_eq!(error.message, "No match case matched \"null\"");

    let m = match_expr(
        literal(L::Null),
        vec![match_case(
            literal_pattern(L::Int(1)),
            None,
            literal(L::Null),
        )],
    );
    let error = interp.evaluate(&m).unwrap_err();
    assert_eq!(error.message, "No match case matched null");
}

#[test]
fn test_match_or_binds_only_the_matching_alternative() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    let pattern = MatchPattern::Or {
        values: vec![
            literal_pattern(L::Int(1)),
            MatchPattern::Binding {
                name: String::from("n"),
            },
        ],
    };

    // Sujet 1 : c'est l'alternative littérale qui matche, `n` n'est jamais lié.
    let m = match_expr(
        literal(L::Int(1)),
        vec![match_case(pattern.clone(), None, variable("n"))],
    );
    let error = interp.evaluate(&m).unwrap_err();
    assert_eq!(error.message, "Unknown variable 'n'");

    // Sujet 2 : c'est l'alternative de liaison qui matche, `n` vaut le sujet.
    let m = match_expr(
        literal(L::Int(2)),
        vec![match_case(pattern, None, variable("n"))],
    );
    assert_eq!(interp.evaluate(&m), Ok(Value::Int(2)));
}

#[test]
fn test_match_signal_in_guard_closes_case_scope() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    let state = Rc::new(RefCell::new(
        GameState::new(vec![Player::new("A", "X")]).unwrap(),
    ));
    interp.attach_game(Rc::clone(&state));
    interp.execute(&var("x", literal(L::Int(99)))).unwrap();

    let guard = expr(
        ExpressionKind::FunctionCall {
            callee: Box::new(expr(
                ExpressionKind::PropertyGet {
                    object: Box::new(variable("Game")),
                    name: String::from("error"),
                },
                1,
                1,
            )),
            arguments: vec![literal(L::String(String::from("stop")))],
        },
        1,
        1,
    );
    let m = match_expr(
        literal(L::Int(1)),
        vec![
            match_case(
                MatchPattern::Binding {
                    name: String::from("x"),
                },
                Some(guard),
                literal(L::Null),
            ),
            match_case(MatchPattern::Default, None, literal(L::Int(0))),
        ],
    );

    let mut input = Cursor::new(Vec::new());
    let mut output = Vec::new();
    assert_eq!(
        interp.evaluate_with_io(&m, &mut input, &mut output),
        Ok(Value::Null)
    );
    assert_eq!(
        state.borrow_mut().take_signal(),
        Some(GameSignal::Error(String::from("stop")))
    );
    // Le signal a interrompu la garde : le scope du cas est refermé et `x` global est intact.
    assert_eq!(interp.evaluate(&variable("x")), Ok(Value::Int(99)));
}

#[test]
fn test_match_failure_keeps_stack_frames() {
    use LiteralValue as L;
    let mut interp = Interpreter::new();
    let failing = match_expr_at(
        literal(L::Int(9)),
        vec![match_case(
            literal_pattern(L::Int(1)),
            None,
            literal(L::Null),
        )],
        2,
        7,
    );
    interp.define_function(func("inner", &[], vec![ret(Some(failing))]));
    interp.define_function(func(
        "outer",
        &[],
        vec![ret(Some(call_at("inner", vec![], 5, 3)))],
    ));

    let error = interp
        .evaluate(&call_at("outer", vec![], 10, 1))
        .unwrap_err();
    assert_eq!(error.message, "No match case matched 9");
    assert_eq!((error.line, error.column), (2, 7));
    assert_eq!(
        error.stack,
        vec![
            StackFrame::new("outer", 5, 3),
            StackFrame::new("<main>", 10, 1),
        ]
    );
}

#[test]
fn test_register_module_prefixes_function_names() {
    let module = crate::antlr::parse_module(
        "fun double(x) { return x * 2; }\nfun add(a, b) { return a + b; }",
    )
    .expect("module valide");
    let mut interp = Interpreter::new();

    interp
        .register_module("utils", &module, "utils.plust")
        .unwrap();

    assert!(interp.functions.contains_key("utils.double"));
    assert!(interp.functions.contains_key("utils.add"));
    assert!(!interp.functions.contains_key("double"));
}

#[test]
fn test_register_module_rejects_duplicate_functions() {
    let module = crate::antlr::parse_module("fun f() { }\nfun f() { }").expect("module valide");
    let mut interp = Interpreter::new();

    let error = interp
        .register_module("utils", &module, "utils.plust")
        .unwrap_err();

    assert_eq!(error.message, "Function 'utils.f' declared multiple times");
    assert_eq!((error.line, error.column), (2, 1));
}

#[test]
fn test_same_function_name_in_two_modules_does_not_clash() {
    let first = crate::antlr::parse_module("fun f() { return 1; }").expect("module valide");
    let second = crate::antlr::parse_module("fun f() { return 2; }").expect("module valide");
    let mut interp = Interpreter::new();

    interp.register_module("a", &first, "a.plust").unwrap();
    interp.register_module("b", &second, "b.plust").unwrap();

    assert!(interp.functions.contains_key("a.f"));
    assert!(interp.functions.contains_key("b.f"));
}

fn run_with_modules(
    main_source: &str,
    modules: &[(&str, &str)],
    variable_name: &str,
) -> Result<Value, crate::error::RuntimeError> {
    let imports: Vec<&str> = modules.iter().map(|(name, _)| *name).collect();
    run_importing(&imports, main_source, modules, variable_name)
}

fn run_importing(
    main_imports: &[&str],
    main_source: &str,
    modules: &[(&str, &str)],
    variable_name: &str,
) -> Result<Value, crate::error::RuntimeError> {
    let header: String = main_imports
        .iter()
        .map(|name| format!("import \"{name}\";\n"))
        .collect();
    let program = crate::antlr::parse(&format!("{header}{main_source}")).expect("programme valide");
    let mut interp = Interpreter::from_program(&program).unwrap();
    for (name, source) in modules {
        let module = crate::antlr::parse_module(source).expect("module valide");
        interp
            .register_module(name, &module, &format!("{name}.plust"))
            .unwrap();
    }
    for statement in &program.game.setup {
        interp.execute(statement)?;
    }
    interp.evaluate(&variable(variable_name))
}

fn main_with(setup: &str) -> String {
    format!("game T {{ setup {{ {setup} }} input {{}} play {{}} end {{}} }}")
}

#[test]
fn test_call_module_function() {
    let main = main_with("var r = utils.double(21);");
    let result = run_with_modules(&main, &[("utils", "fun double(x) { return x * 2; }")], "r");

    assert_eq!(result, Ok(Value::Int(42)));
}

#[test]
fn test_module_function_calls_its_own_helper() {
    let main = main_with("var r = utils.double(3);");
    let utils = "fun helper(x) { return x + 1; }\nfun double(x) { return helper(x) * 2; }";
    let result = run_with_modules(&main, &[("utils", utils)], "r");

    assert_eq!(result, Ok(Value::Int(8)));
}

#[test]
fn test_two_modules_keep_their_own_helper() {
    let main = main_with("var r = a.f() + b.f();");
    let a = "fun helper() { return 1; }\nfun f() { return helper(); }";
    let b = "fun helper() { return 2; }\nfun f() { return helper(); }";
    let result = run_with_modules(&main, &[("a", a), ("b", b)], "r");

    assert_eq!(result, Ok(Value::Int(3)));
}

#[test]
fn test_module_cannot_call_a_main_function() {
    let main = format!(
        "{}\nfun secret() {{ return 1; }}",
        main_with("var r = utils.f();")
    );
    let utils = "fun f() { return secret(); }";
    let error = run_with_modules(&main, &[("utils", utils)], "r").unwrap_err();

    assert_eq!(error.message, "Unknown function 'secret'");
}

#[test]
fn test_unknown_module_function_is_reported() {
    let main = main_with("var r = utils.nothing();");
    let error = run_with_modules(&main, &[("utils", "fun f() { return 1; }")], "r").unwrap_err();

    assert_eq!(error.message, "Module 'utils' has no function 'nothing'");
}

#[test]
fn test_module_function_can_call_a_builtin() {
    let main = main_with("var r = utils.f();");
    let result = run_with_modules(&main, &[("utils", "fun f() { return roll(1); }")], "r");

    assert_eq!(result, Ok(Value::Int(1)));
}

#[test]
fn test_main_function_still_calls_main_functions() {
    let main = format!("{}\nfun g() {{ return 7; }}", main_with("var r = g();"));
    let result = run_with_modules(&main, &[], "r");

    assert_eq!(result, Ok(Value::Int(7)));
}

#[test]
fn test_duplicate_function_in_a_module_names_the_module_file() {
    let module = crate::antlr::parse_module("fun f() { }\nfun f() { }").unwrap();
    let mut interp = Interpreter::new();

    let error = interp
        .register_module("dup", &module, "lib/dup.plust")
        .unwrap_err();

    assert_eq!(error.file.as_deref(), Some("lib/dup.plust"));
}

#[test]
fn test_error_in_a_module_function_names_the_module_file() {
    let program = crate::antlr::parse(&format!(
        "import \"utils\";\n{}",
        main_with("var r = utils.g();")
    ))
    .unwrap();
    let mut interp = Interpreter::from_program(&program).unwrap();
    interp.set_main_file("main.plust");
    let module =
        crate::antlr::parse_module("fun f() { return 1 / 0; }\nfun g() { return f(); }").unwrap();
    interp
        .register_module("utils", &module, "lib/utils.plust")
        .unwrap();

    let error = interp.execute(&program.game.setup[0]).unwrap_err();

    assert_eq!(error.message, "Division by zero");
    assert_eq!(error.file.as_deref(), Some("lib/utils.plust"));
    assert_eq!(error.stack.len(), 2);
    assert_eq!(error.stack[0].name, "utils.g");
    assert_eq!(error.stack[0].file.as_deref(), Some("lib/utils.plust"));
    assert_eq!(error.stack[1].name, "<main>");
    assert_eq!(error.stack[1].file.as_deref(), Some("main.plust"));
    assert!(error.to_string().contains("lib/utils.plust:"));
}

#[test]
fn test_local_variable_wins_over_a_module_of_the_same_name() {
    let main = main_with("var utils = Board(2, 2); var r = utils.is_full();");
    let result = run_with_modules(&main, &[("utils", "fun double(x) { return x * 2; }")], "r");

    assert_eq!(result, Ok(Value::Boolean(false)));
}

const UTILS_USING_MATH: &str = "import \"math\";\nfun double(x) { return math.twice(x); }";
const MATH: &str = "fun twice(x) { return x * 2; }";

#[test]
fn test_file_cannot_call_a_module_it_did_not_import() {
    let main = main_with("var r = math.twice(21);");
    let modules = [("utils", UTILS_USING_MATH), ("math", MATH)];
    let error = run_importing(&["utils"], &main, &modules, "r").unwrap_err();

    assert_eq!(error.message, "Module 'math' is not imported in this file");
}

#[test]
fn test_module_can_call_the_modules_it_imports() {
    let main = main_with("var r = utils.double(21);");
    let modules = [("utils", UTILS_USING_MATH), ("math", MATH)];
    let result = run_importing(&["utils"], &main, &modules, "r");

    assert_eq!(result, Ok(Value::Int(42)));
}

#[test]
fn test_module_cannot_call_a_module_it_did_not_import() {
    let main = main_with("var r = utils.double(21);");
    let modules = [
        ("utils", "fun double(x) { return math.twice(x); }"),
        ("math", MATH),
    ];
    let error = run_importing(&["utils", "math"], &main, &modules, "r").unwrap_err();

    assert_eq!(error.message, "Module 'math' is not imported in this file");
}
