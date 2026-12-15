use std::process::{Command, Stdio};

fn run(path: &str) -> std::process::Output {
    run_with(&[path])
}

fn run_with(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_plust"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("lancement du binaire")
}

#[test]
fn test_program_with_nested_imports_runs() {
    let output = run("tests/fixtures/imports/main.plust");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("42"), "sortie: {stdout}");
}

#[test]
fn test_missing_module_is_reported() {
    let output = run("tests/fixtures/imports/missing_import.plust");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Cannot read module"), "erreur: {stderr}");
    assert!(
        stderr.contains("missing_import.plust:1:1"),
        "erreur: {stderr}"
    );
}

#[test]
fn test_runtime_error_in_a_module_names_its_file() {
    let output = run("tests/fixtures/imports/failing.plust");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("lib/boom.plust:2"), "erreur: {stderr}");
    assert!(stderr.contains("failing.plust"), "erreur: {stderr}");
}

// --parser va jusqu'au dernier module : l'erreur de syntaxe de lib/broken.plust
// (importé par lib/relay.plust) est signalée par le parser demandé, reconnaissable
// à son message, avec le fichier et la position du module fautif.
#[test]
fn test_parser_flag_reaches_nested_imports() {
    for (flag, message) in [
        (None, "Expect function parameter."),
        (Some("--parser=custom"), "Expect function parameter."),
        (Some("--parser=generated"), "mismatched input"),
    ] {
        let mut args = Vec::from_iter(flag);
        args.push("tests/fixtures/imports/nested_syntax_error.plust");
        let output = run_with(&args);

        assert_eq!(output.status.code(), Some(1), "{flag:?}");
        // Windows prints the import part of the path with `\`.
        let stderr = String::from_utf8(output.stderr).unwrap().replace('\\', "/");
        assert!(stderr.contains(message), "{flag:?}: {stderr}");
        assert!(
            stderr.contains("lib/broken.plust:1:8"),
            "{flag:?}: {stderr}"
        );
        if flag != Some("--parser=generated") {
            assert!(
                stderr.contains("lib/broken.plust:2:8"),
                "{flag:?}: {stderr}"
            );
        }
    }
}
