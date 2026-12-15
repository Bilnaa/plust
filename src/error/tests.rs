use super::*;

#[test]
fn test_new_runtime_error() {
    let err = RuntimeError::new("Division par zéro", 12, 5);

    assert_eq!(err.message, "Division par zéro");
    assert_eq!(err.line, 12);
    assert_eq!(err.column, 5);
    assert_eq!(err.file, None);
    assert!(err.stack.is_empty());
}

#[test]
fn test_with_file() {
    let err = RuntimeError::new("Case hors du plateau", 8, 14).with_file("morpion.plust");

    assert_eq!(err.file.as_deref(), Some("morpion.plust"));
    assert_eq!((err.line, err.column), (8, 14));
}

#[test]
fn test_stack_frame_file_default_and_builder() {
    let frame = StackFrame::new("drop", 42, 7);
    assert_eq!(frame.file, None);

    let frame_with_file = frame.with_file("board.plust");
    assert_eq!(frame_with_file.file.as_deref(), Some("board.plust"));
}

#[test]
fn test_push_frame_appends_in_unwinding_order() {
    let mut err = RuntimeError::new("Case hors du plateau", 146, 10);
    // Au déroulage, la fonction la plus profonde empile sa frame en premier
    err.push_frame(StackFrame::new("drop", 146, 10));
    err.push_frame(StackFrame::new("play", 131, 5));

    assert_eq!(
        err.stack,
        vec![
            StackFrame::new("drop", 146, 10),
            StackFrame::new("play", 131, 5),
        ]
    );
}

#[test]
fn test_one_based_positions_preserved_in_display() {
    let err =
        RuntimeError::new("Variable inconnue", 1, 1).with_frame(StackFrame::new("setup", 1, 1));

    let expected = "\
RuntimeError: Variable inconnue (1:1)
  at setup (1:1)";

    assert_eq!(err.to_string(), expected);
}

#[test]
fn test_display_without_file() {
    let err = RuntimeError::new("Division par zéro", 12, 5);

    assert_eq!(err.to_string(), "RuntimeError: Division par zéro (12:5)");
}

#[test]
fn test_display_with_file() {
    let err = RuntimeError::new("Division par zéro", 12, 5).with_file("jeu.plust");

    assert_eq!(
        err.to_string(),
        "RuntimeError: Division par zéro (jeu.plust:12:5)"
    );
}

#[test]
fn test_display_nested_error_without_file() {
    let mut err = RuntimeError::new("Case hors du plateau", 146, 10);
    err.push_frame(StackFrame::new("drop", 146, 10));
    err.push_frame(StackFrame::new("play", 131, 5));

    let expected = "\
RuntimeError: Case hors du plateau (146:10)
  at drop (146:10)
  at play (131:5)";

    assert_eq!(err.to_string(), expected);
}

#[test]
fn test_display_nested_error_with_file() {
    let mut err = RuntimeError::new("Case hors du plateau", 146, 10).with_file("puissance4.plust");
    err.push_frame(StackFrame::new("drop", 146, 10));
    err.push_frame(StackFrame::new("play", 131, 5));

    let expected = "\
RuntimeError: Case hors du plateau (puissance4.plust:146:10)
  at drop (puissance4.plust:146:10)
  at play (puissance4.plust:131:5)";

    assert_eq!(err.to_string(), expected);
}

#[test]
fn test_display_multi_file_stack_with_fallback() {
    let err = RuntimeError::new("Case hors du plateau", 42, 8)
        .with_file("board.plust")
        .with_frame(StackFrame::new("place_piece", 30, 5))
        .with_frame(StackFrame::new("play_turn", 18, 12).with_file("game.plust"));

    let expected = "\
RuntimeError: Case hors du plateau (board.plust:42:8)
  at place_piece (board.plust:30:5)
  at play_turn (game.plust:18:12)";

    assert_eq!(err.to_string(), expected);
}

#[test]
fn test_display_frame_file_when_error_has_no_file() {
    let err = RuntimeError::new("Index invalide", 9, 4)
        .with_frame(StackFrame::new("helper", 7, 3).with_file("utils.plust"))
        .with_frame(StackFrame::new("main_loop", 2, 1));

    let expected = "\
RuntimeError: Index invalide (9:4)
  at helper (utils.plust:7:3)
  at main_loop (2:1)";

    assert_eq!(err.to_string(), expected);
}

#[test]
fn test_nested_propagation_unwinding() {
    fn failing_op(divisor: i64) -> PlustResult<i64> {
        if divisor == 0 {
            return Err(RuntimeError::new("Division par zéro", 35, 12));
        }
        Ok(100 / divisor)
    }

    fn caller_b() -> PlustResult<i64> {
        failing_op(0).map_err(|e| e.with_frame(StackFrame::new("caller_b", 22, 9)))
    }

    fn caller_a() -> PlustResult<i64> {
        caller_b().map_err(|e| e.with_frame(StackFrame::new("caller_a", 10, 5)))
    }

    let err = caller_a().unwrap_err();

    assert_eq!(
        err.stack,
        vec![
            StackFrame::new("caller_b", 22, 9),
            StackFrame::new("caller_a", 10, 5),
        ]
    );

    let expected = "\
RuntimeError: Division par zéro (35:12)
  at caller_b (22:9)
  at caller_a (10:5)";

    assert_eq!(err.to_string(), expected);
}

#[test]
fn test_runtime_error_partial_eq() {
    let err_a = RuntimeError::new("Division par zéro", 12, 5)
        .with_file("jeu.plust")
        .with_frame(StackFrame::new("calc", 10, 3));
    let err_b = RuntimeError::new("Division par zéro", 12, 5)
        .with_file("jeu.plust")
        .with_frame(StackFrame::new("calc", 10, 3));
    let err_diff_stack = RuntimeError::new("Division par zéro", 12, 5)
        .with_file("jeu.plust")
        .with_frame(StackFrame::new("calc", 10, 3))
        .with_frame(StackFrame::new("play", 4, 1));

    assert_eq!(err_a, err_b);
    assert_ne!(err_a, err_diff_stack);
}

#[test]
fn test_plust_result_propagation() {
    fn divide(a: i64, b: i64) -> PlustResult<f64> {
        if b == 0 {
            return Err(RuntimeError::new("Division par zéro", 3, 9));
        }
        Ok(a as f64 / b as f64)
    }

    fn caller() -> PlustResult<f64> {
        let value = divide(10, 0)?;
        Ok(value)
    }

    let err = caller().unwrap_err();
    assert_eq!(err.message, "Division par zéro");
    assert_eq!((err.line, err.column), (3, 9));
}
