use std::io::Cursor;

use rustyline::history::DefaultHistory;

use super::*;

fn eval(interpreter: &mut Interpreter, source: &str) -> Result<ChunkOutcome, Vec<String>> {
    let mut input = Cursor::new(Vec::<u8>::new());
    let mut output: Vec<u8> = Vec::new();
    eval_chunk(interpreter, source, &mut input, &mut output)
}

fn eval_value(interpreter: &mut Interpreter, source: &str) -> Value {
    match eval(interpreter, source) {
        Ok(ChunkOutcome::Value(value)) => value,
        other => panic!("expected a value, got {other:?}"),
    }
}

// ---------- Entrée incomplète ----------

#[test]
fn test_incomplete_when_a_delimiter_is_open() {
    assert!(is_incomplete("{"));
    assert!(is_incomplete("if (true) {"));
    assert!(is_incomplete("var x = [1, 2"));
    assert!(is_incomplete("fun f(x) {\n  return x;"));
}

#[test]
fn test_incomplete_after_an_operator() {
    assert!(is_incomplete("1 +"));
    assert!(is_incomplete("var x ="));
    assert!(is_incomplete("true and"));
}

#[test]
fn test_incomplete_after_a_keyword_that_needs_a_body() {
    assert!(is_incomplete("if (true) { print(1); } else"));
    assert!(is_incomplete("var"));
    assert!(is_incomplete("fun"));
    assert!(is_incomplete("while"));
}

#[test]
fn test_complete_statements() {
    assert!(!is_incomplete("var x = 1;"));
    assert!(!is_incomplete("print(1);"));
    assert!(!is_incomplete("fun f(x) { return x; }"));
    assert!(!is_incomplete(""));
}

#[test]
fn test_brackets_in_strings_and_comments_are_ignored() {
    assert!(!is_incomplete("var s = \"{\";"));
    assert!(!is_incomplete("// {"));
    assert!(!is_incomplete("print(\"\");"));
}

#[test]
fn test_unterminated_string_is_not_a_continuation() {
    // Comme dans Python : un guillemet non fermé est une erreur immédiate, pas une attente.
    assert!(!is_incomplete("\"abc"));
}

#[test]
fn test_closing_bracket_alone_is_complete_but_wrong() {
    // Fermeture en trop : le parser doit signaler l'erreur, pas attendre la suite.
    assert!(!is_incomplete("}"));
}

// ---------- Évaluation ----------

#[test]
fn test_expression_is_evaluated() {
    let mut interpreter = Interpreter::new();
    assert_eq!(eval_value(&mut interpreter, "1 + 2 * 3;"), Value::Int(7));
}

#[test]
fn test_variables_persist_between_chunks() {
    let mut interpreter = Interpreter::new();

    assert!(matches!(
        eval(&mut interpreter, "var x = 2;"),
        Ok(ChunkOutcome::Done)
    ));
    assert_eq!(eval_value(&mut interpreter, "x * 3;"), Value::Int(6));
}

#[test]
fn test_function_declaration_then_call() {
    let mut interpreter = Interpreter::new();

    eval(&mut interpreter, "fun double(n) { return n * 2; }").unwrap();
    assert_eq!(eval_value(&mut interpreter, "double(21);"), Value::Int(42));
}

#[test]
fn test_function_can_be_redefined() {
    let mut interpreter = Interpreter::new();

    eval(&mut interpreter, "fun f() { return 1; }").unwrap();
    eval(&mut interpreter, "fun f() { return 2; }").unwrap();
    assert_eq!(eval_value(&mut interpreter, "f();"), Value::Int(2));
}

#[test]
fn test_statement_prints_nothing_by_default() {
    let mut interpreter = Interpreter::new();
    assert!(matches!(
        eval(&mut interpreter, "var x = 1;"),
        Ok(ChunkOutcome::Done)
    ));
}

#[test]
fn test_print_output_is_forwarded() {
    let mut interpreter = Interpreter::new();
    let mut input = Cursor::new(Vec::<u8>::new());
    let mut output: Vec<u8> = Vec::new();

    eval_chunk(&mut interpreter, "print(\"hi\");", &mut input, &mut output).unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), "hi\n");
}

#[test]
fn test_syntax_error_is_reported_without_panicking() {
    let mut interpreter = Interpreter::new();

    let errors = eval(&mut interpreter, "var = 1;").unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("Expect variable name"));
}

#[test]
fn test_error_keeps_previous_chunks() {
    let mut interpreter = Interpreter::new();

    eval(&mut interpreter, "var x = 1;").unwrap();
    assert!(eval(&mut interpreter, "unknown;").is_err());
    assert_eq!(eval_value(&mut interpreter, "x;"), Value::Int(1));
}

#[test]
fn test_chunk_is_not_rolled_back_on_error() {
    // Comme en Python : les instructions déjà passées restent appliquées, la suite est
    // abandonnée. Le commentaire de `eval_chunk` décrit ce comportement.
    let mut interpreter = Interpreter::new();

    assert!(eval(&mut interpreter, "var a = 1; var b = unknown; var c = 3;").is_err());
    assert_eq!(eval_value(&mut interpreter, "a;"), Value::Int(1));
    assert!(eval(&mut interpreter, "c;").is_err());
}

// ---------- Complétion ----------

#[test]
fn test_completion_offers_global_variables() {
    let history = DefaultHistory::new();
    let ctx = Context::new(&history);
    let helper = ReplHelper {
        names: vec![String::from("total")],
    };

    let (start, candidates) = helper.complete("tot", 3, &ctx).unwrap();
    assert_eq!(start, 0);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].replacement, "total");
}

#[test]
fn test_completion_names_include_functions_and_builtins() {
    let mut interpreter = Interpreter::new();
    eval(&mut interpreter, "var total = 1;").unwrap();
    eval(&mut interpreter, "fun double(n) { return n * 2; }").unwrap();

    let names = interpreter.completion_names();
    assert!(names.contains(&String::from("total")));
    assert!(names.contains(&String::from("double")));
    assert!(names.contains(&String::from("print")));
}

#[test]
fn test_completion_offers_keywords() {
    let history = DefaultHistory::new();
    let ctx = Context::new(&history);
    let helper = ReplHelper { names: Vec::new() };

    let (start, candidates) = helper.complete("whi", 3, &ctx).unwrap();
    assert_eq!(start, 0);
    assert_eq!(candidates[0].replacement, "while");
}

#[test]
fn test_completion_starts_at_the_current_word() {
    let history = DefaultHistory::new();
    let ctx = Context::new(&history);
    let helper = ReplHelper {
        names: vec![String::from("total")],
    };

    let (start, _) = helper.complete("x + tot", 7, &ctx).unwrap();
    assert_eq!(start, 4);
}

#[test]
fn test_completion_offers_commands() {
    let history = DefaultHistory::new();
    let ctx = Context::new(&history);
    let helper = ReplHelper { names: Vec::new() };

    let (start, candidates) = helper.complete(":he", 3, &ctx).unwrap();
    assert_eq!(start, 0);
    assert_eq!(candidates[0].replacement, ":help");
}

#[test]
fn test_completion_is_empty_on_an_empty_line() {
    let history = DefaultHistory::new();
    let ctx = Context::new(&history);
    let helper = ReplHelper {
        names: vec![String::from("total")],
    };

    // Sinon rustyline insère le premier candidat (`_`).
    let (_, candidates) = helper.complete("", 0, &ctx).unwrap();
    assert!(candidates.is_empty());
}

#[test]
fn test_completion_is_empty_after_a_dot() {
    let history = DefaultHistory::new();
    let ctx = Context::new(&history);
    let helper = ReplHelper {
        names: vec![String::from("total")],
    };

    // `board.se<Tab>` ne doit pas proposer `setup`.
    let (_, candidates) = helper.complete("board.se", 8, &ctx).unwrap();
    assert!(candidates.is_empty());
}

// ---------- Coloration ----------

#[test]
fn test_colorize_keeps_the_text() {
    let line = "var total = 1 + 2; // var";

    assert_eq!(strip_ansi(&highlight::colorize(line)), line);
}

#[test]
fn test_colorize_highlights_keywords_and_numbers() {
    let colored = highlight::colorize("var x = 12;");

    assert!(colored.contains("\x1b[35mvar\x1b[0m"));
    assert!(colored.contains("\x1b[33m12\x1b[0m"));
}

#[test]
fn test_colorize_does_not_highlight_inside_comments() {
    let colored = highlight::colorize("// var 12");

    assert!(!colored.contains("\x1b[35m"));
    assert!(!colored.contains("\x1b[33m"));
}

#[test]
fn test_colorize_does_not_highlight_inside_strings() {
    let colored = highlight::colorize("\"var 12\"");

    assert_eq!(colored.matches("\x1b[33m").count(), 1);
    assert!(!colored.contains("\x1b[35m"));
}

// Retire les séquences ANSI du texte coloré pour comparer au texte d'origine.
fn strip_ansi(text: &str) -> String {
    let mut plain = String::new();
    let mut chars = text.chars();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }

    plain
}

#[test]
fn test_import_is_rejected_instead_of_ignored() {
    let mut interpreter = Interpreter::new();
    let errors = eval(&mut interpreter, "import \"utils\";").err().unwrap();

    assert_eq!(
        errors,
        vec!["1:1: Imports are not supported in the REPL.".to_string()]
    );
}

#[test]
fn test_game_block_is_rejected_with_a_clear_message() {
    let mut interpreter = Interpreter::new();
    let errors = eval(
        &mut interpreter,
        "game G { setup {} input {} play {} end {} }",
    )
    .err()
    .unwrap();

    assert!(errors[0].contains("Game declarations are not supported in the REPL"));
}

// ---------- Mode redirigé (run_lines) ----------

fn run_piped_input(source: &str) -> (bool, String, String) {
    let mut input = Cursor::new(source.as_bytes().to_vec());
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let ok = run_lines(&mut input, &mut out, &mut err);
    (
        ok,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn test_piped_input_accumulates_multi_line_chunks() {
    let (ok, out, err) = run_piped_input("fun f(x) {\n  return x * 2;\n}\nf(21);\n");

    assert!(ok, "stderr: {err}");
    assert_eq!(out, "42\n");
}

#[test]
fn test_piped_input_fails_when_a_chunk_fails() {
    let (ok, out, err) = run_piped_input("1 + ;\n2;\n");

    assert!(!ok);
    assert_eq!(out, "2\n");
    assert!(!err.is_empty());
}

#[test]
fn test_piped_input_reports_an_incomplete_statement_at_eof() {
    let (ok, _, err) = run_piped_input("if (true) {\n");

    assert!(!ok);
    assert!(err.contains("Unexpected end of input"));
}

#[test]
fn test_piped_quit_stops_reading() {
    let (ok, out, _) = run_piped_input("1;\n:quit\n2;\n");

    assert!(ok);
    assert_eq!(out, "1\n");
}

#[test]
fn test_return_outside_a_function_is_an_error() {
    let mut interpreter = Interpreter::new();

    let errors = eval(&mut interpreter, "return 1; print(2);").unwrap_err();

    assert_eq!(
        errors,
        vec!["Cannot return outside a function.".to_string()]
    );
}

#[test]
fn test_incomplete_after_a_match_pipe() {
    assert!(is_incomplete("match (x) {\n  case 1 |"));
    assert!(is_incomplete("var y = 1 |"));
}

#[test]
fn test_globals_cover_every_builtin_function() {
    for name in ["print", "roll", "Player", "Board"] {
        assert!(crate::runtime::builtins::global_arity(name).is_some());
        assert!(crate::runtime::builtins::GLOBALS.contains(&name));
    }
}
