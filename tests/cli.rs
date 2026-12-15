// Contrat du binaire : les erreurs d'usage sortent avec le code 2 et un message explicite.

use std::process::{Command, Output, Stdio};

const GAME: &str = "tests/fixtures/morpion.plust";

fn run_with(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_plust"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("lancement du binaire")
}

fn assert_usage_error(args: &[&str], message: &str) {
    let output = run_with(args);

    assert_eq!(output.status.code(), Some(2), "{args:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(message), "{args:?} -> {stderr}");
}

#[test]
fn test_unknown_option_exits_with_2() {
    assert_usage_error(&["--verbose", GAME], "Unknown option '--verbose'");
}

#[test]
fn test_unknown_parser_exits_with_2() {
    assert_usage_error(&["--parser=truc", GAME], "Unknown parser 'truc'");
}

#[test]
fn test_parser_without_value_exits_with_2() {
    assert_usage_error(&["--parser", GAME], "Expected --parser=custom|generated");
}

#[test]
fn test_two_files_exit_with_2() {
    assert_usage_error(&[GAME, GAME], "Only one file can be run");
}

// Un argument vide compte comme un fichier : il ne doit pas laisser passer un second fichier.
#[test]
fn test_empty_argument_counts_as_a_file() {
    assert_usage_error(&["", GAME], "Only one file can be run");
}

#[test]
fn test_repl_refuses_the_generated_parser() {
    assert_usage_error(
        &["--parser=generated"],
        "The REPL only supports the custom parser",
    );
}

#[test]
fn test_missing_file_exits_with_2() {
    assert_usage_error(&["tests/fixtures/absent.plust"], "Cannot read");
}

#[test]
fn test_help_exits_with_0() {
    let output = run_with(&["--help"]);

    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("Usage: plust")
    );
}

#[test]
fn test_check_valid_file_does_not_run_the_game() {
    let output = run_with(&["--check", GAME]);

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty(), "the game must not start");
}

#[test]
fn test_check_reports_syntax_errors_with_position() {
    let dir = std::env::temp_dir().join("plust-check-test");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("missing_semicolon.plust");
    std::fs::write(&file, "var a = 1\nvar b = 2;\n").unwrap();

    let output = run_with(&["--check", file.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("2:1: Expect ';'"), "{stderr}");
}

#[test]
fn test_check_without_file_exits_with_2() {
    assert_usage_error(&["--check"], "--check needs a file");
}
