use std::cell::RefCell;
use std::rc::Rc;

use crate::game::board::Board;

use super::environment::Environment;
use super::value::Value;

// ---------- Conditions ----------

// Un booléen est accepté et donne sa propre valeur.
#[test]
fn test_check_condition_accepts_booleans() {
    let vrai = Value::Boolean(true);
    let faux = Value::Boolean(false);

    assert_eq!(vrai.check_condition(1, 1), Ok(true));
    assert_eq!(faux.check_condition(1, 1), Ok(false));
}

// Tout le reste est refusé, même 0, "" et null.
#[test]
fn test_check_condition_rejects_non_booleans() {
    // `if (0)` écrit ligne 12, colonne 5 du fichier .plust
    let erreur = Value::Int(0).check_condition(12, 5).unwrap_err();
    assert_eq!(erreur.line, 12);
    assert_eq!(erreur.column, 5);
    assert!(erreur.message.contains("Int"));

    assert!(Value::Float(0.0).check_condition(1, 1).is_err());
    assert!(
        Value::String(String::from(""))
            .check_condition(1, 1)
            .is_err()
    );
    assert!(Value::Null.check_condition(1, 1).is_err());
}

// ---------- Variables et scopes ----------

// `var score = 5;` puis lire `score` ; lire `scor` (faute de frappe) est une erreur.
#[test]
fn test_get_defined_and_unknown_variable() {
    let mut env = Environment::new();
    env.define(String::from("score"), Value::Int(5));

    assert_eq!(env.get("score", 1, 1), Ok(Value::Int(5)));

    let erreur = env.get("scor", 3, 7).unwrap_err();
    assert_eq!(erreur.line, 3);
    assert_eq!(erreur.column, 7);
    assert!(erreur.message.contains("scor"));
}

// `score = 10;` modifie une variable existante,
// mais `total = 1;` sans `var total` avant est une erreur et ne crée rien.
#[test]
fn test_assign_requires_declaration() {
    let mut env = Environment::new();
    env.define(String::from("score"), Value::Int(5));

    assert_eq!(env.assign("score", Value::Int(10), 2, 1), Ok(()));
    assert_eq!(env.get("score", 2, 1), Ok(Value::Int(10)));

    assert!(env.assign("total", Value::Int(1), 4, 3).is_err());
    assert!(env.get("total", 4, 3).is_err()); // total n'a pas été créé
}

// Équivalent Plust :
//   var x = 1;  var total = 0;
//   {
//       var x = 2;        // nouveau x, cache celui du dehors
//       var tmp = true;   // n'existe que dans le bloc
//       total = 42;       // modifie le total du dehors
//   }
#[test]
fn test_nested_scopes() {
    let mut env = Environment::new();
    env.define(String::from("x"), Value::Int(1));
    env.define(String::from("total"), Value::Int(0));

    env.push_scope(); // {
    env.define(String::from("x"), Value::Int(2));
    env.define(String::from("tmp"), Value::Boolean(true));
    env.assign("total", Value::Int(42), 1, 1).unwrap();

    // dans le bloc : on voit le x du bloc
    assert_eq!(env.get("x", 1, 1), Ok(Value::Int(2)));

    env.pop_scope(); // }

    // après le bloc
    assert_eq!(env.get("x", 1, 1), Ok(Value::Int(1))); // le x du dehors est intact
    assert_eq!(env.get("total", 1, 1), Ok(Value::Int(42))); // total a bien été modifié
    assert!(env.get("tmp", 1, 1).is_err()); // tmp a disparu avec le bloc

    // un appel de fonction ne voit que le global, puis l'appelant retrouve ses variables
    env.push_scope(); // variables locales de la phase
    env.define(String::from("coup"), Value::Int(3));
    let appelant = env.enter_function();
    assert!(env.get("coup", 1, 1).is_err()); // la fonction ne voit pas `coup`
    assert_eq!(env.get("x", 1, 1), Ok(Value::Int(1))); // mais voit le global
    env.exit_function(appelant);
    assert_eq!(env.get("coup", 1, 1), Ok(Value::Int(3)));
    env.pop_scope();

    // un `}` de trop ne doit jamais retirer le carnet global
    env.pop_scope();
    assert_eq!(env.get("x", 1, 1), Ok(Value::Int(1)));
}

// Équivalent Plust (redéclaration dans le même scope) :
//   var x = 1;
//   var x = 2;   // même scope : remplace la valeur, pas d'erreur
#[test]
fn test_redeclaration_same_scope_replaces_value() {
    let mut env = Environment::new();
    env.define(String::from("x"), Value::Int(1));
    env.define(String::from("x"), Value::Int(2));

    assert_eq!(env.get("x", 1, 1), Ok(Value::Int(2)));
}

// Équivalent Plust : la phase appelle f, qui appelle g.
//   var total = 0;                 // global
//   fun g() { total = 42; }        // g ne voit pas `coup`, mais modifie le global
//   fun f() { var coup = 3; g(); } // f retrouve `coup` après l'appel
#[test]
fn test_nested_function_calls_restore_scopes() {
    let mut env = Environment::new();
    env.define(String::from("total"), Value::Int(0));

    let appelant_de_f = env.enter_function(); // entrée dans f
    env.define(String::from("coup"), Value::Int(3));

    let appelant_de_g = env.enter_function(); // f appelle g
    assert!(env.get("coup", 1, 1).is_err()); // g ne voit pas les locales de f
    env.assign("total", Value::Int(42), 1, 1).unwrap();
    env.exit_function(appelant_de_g); // retour dans f

    assert_eq!(env.get("coup", 1, 1), Ok(Value::Int(3))); // f retrouve sa locale
    env.exit_function(appelant_de_f); // retour à l'appelant

    assert!(env.get("coup", 1, 1).is_err()); // coup a disparu avec f
    assert_eq!(env.get("total", 1, 1), Ok(Value::Int(42))); // la modif de g persiste
}

// ---------- Noms globaux et affichage du REPL ----------

// Seul le scope global est proposé à l'auto-complétion, et dans l'ordre alphabétique.
#[test]
fn test_global_names_ignore_local_scopes() {
    let mut env = Environment::new();
    env.define(String::from("total"), Value::Int(1));
    env.define(String::from("board"), Value::Null);
    env.push_scope();
    env.define(String::from("local"), Value::Int(2));

    assert_eq!(
        env.global_names(),
        vec![String::from("board"), String::from("total")]
    );
}

#[test]
fn test_pretty_quotes_strings_and_keeps_short_arrays_inline() {
    let value = Value::Array(vec![
        Value::Int(1),
        Value::String(String::from("deux")),
        Value::Null,
    ]);

    assert_eq!(value.pretty(), "[1, \"deux\", null]");
}

#[test]
fn test_pretty_breaks_long_arrays() {
    let value = Value::Array((1..=30).map(Value::Int).collect());

    assert!(value.pretty().starts_with("[\n  1,\n"));
}

#[test]
fn test_pretty_draws_boards() {
    let mut board = Board::new(2, 2).unwrap();
    board
        .set(0, 0, Some(Value::String(String::from("X"))))
        .unwrap();
    let value = Value::Board(Rc::new(RefCell::new(board)));

    assert!(value.pretty().contains("| X | . |"));
}

#[test]
fn test_pretty_only_draws_boards_at_top_level() {
    // Dans une liste, la grille casserait la ligne : on garde la forme courte.
    let board = Board::new(2, 2).unwrap();
    let value = Value::Array(vec![
        Value::Board(Rc::new(RefCell::new(board))),
        Value::Int(1),
    ]);

    assert_eq!(value.pretty(), "[Board(2x2), 1]");
}

#[test]
fn test_pretty_counts_characters_not_bytes() {
    // 40 `é` = 40 caractères mais 80 octets : la liste doit rester sur une ligne.
    let value = Value::Array(vec![Value::String("é".repeat(40))]);

    assert!(!value.pretty().contains('\n'));
}
