use super::*;
use crate::parsing::ParserKind;
use std::path::{Path, PathBuf};

#[test]
fn test_module_name_of_plain_path() {
    assert_eq!(module_name("utils"), Some("utils".to_string()));
}

#[test]
fn test_module_name_keeps_last_segment() {
    assert_eq!(module_name("lib/utils"), Some("utils".to_string()));
    assert_eq!(
        module_name("../shared/geometry"),
        Some("geometry".to_string())
    );
}

#[test]
fn test_module_name_of_empty_path_is_none() {
    assert_eq!(module_name(""), None);
}

#[test]
fn test_resolve_is_relative_to_importing_file() {
    let resolved = resolve_import_path(Path::new("games/morpion.plust"), "utils");

    assert_eq!(resolved, PathBuf::from("games/utils.plust"));
}

#[test]
fn test_resolve_from_a_file_at_the_root() {
    let resolved = resolve_import_path(Path::new("main.plust"), "utils");

    assert_eq!(resolved, PathBuf::from("utils.plust"));
}

#[test]
fn test_resolve_keeps_absolute_path() {
    let resolved = resolve_import_path(Path::new("games/morpion.plust"), "/shared/utils");

    assert_eq!(resolved, PathBuf::from("/shared/utils.plust"));
}

fn import_at(path: &str, line: usize, column: usize) -> Import {
    Import {
        path: path.to_string(),
        line,
        column,
    }
}

#[test]
fn test_read_module_parses_functions() {
    let module = read_module(
        ParserKind::Custom,
        Path::new("tests/fixtures/modules/utils.plust"),
        &import_at("utils", 1, 1),
        Path::new("tests/fixtures/main.plust"),
    )
    .unwrap();

    assert_eq!(module.functions.len(), 2);
    assert_eq!(module.functions[0].name, "double");
}

#[test]
fn test_read_missing_module_points_to_the_import() {
    let error = read_module(
        ParserKind::Custom,
        Path::new("tests/fixtures/modules/missing.plust"),
        &import_at("missing", 3, 1),
        Path::new("tests/fixtures/main.plust"),
    )
    .unwrap_err();

    assert!(error.message.starts_with("Cannot read module"));
    assert_eq!((error.line, error.column), (3, 1));
    assert_eq!(error.file.as_deref(), Some("tests/fixtures/main.plust"));
}

#[test]
fn test_read_broken_module_reports_the_module_file() {
    let error = read_module(
        ParserKind::Custom,
        Path::new("tests/fixtures/modules/broken.plust"),
        &import_at("broken", 1, 1),
        Path::new("tests/fixtures/main.plust"),
    )
    .unwrap_err();

    assert_eq!(
        error.file.as_deref(),
        Some("tests/fixtures/modules/broken.plust")
    );
    assert_eq!(error.line, 2);
}

#[test]
fn test_load_modules_loads_every_import() {
    let imports = vec![import_at("modules/utils", 1, 1)];
    let loaded = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap();

    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].name, "utils");
    assert_eq!(loaded[0].module.functions.len(), 2);
}

#[test]
fn test_load_modules_without_imports_is_empty() {
    let loaded = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &[],
    )
    .unwrap();

    assert!(loaded.is_empty());
}

#[test]
fn test_load_modules_reports_a_missing_import() {
    let imports = vec![import_at("modules/missing", 2, 1)];
    let error = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap_err();

    assert!(error.message.starts_with("Cannot read module"));
    assert_eq!((error.line, error.column), (2, 1));
}

fn names(loaded: &[LoadedModule]) -> Vec<&str> {
    loaded.iter().map(|m| m.name.as_str()).collect()
}

#[test]
fn test_load_modules_follows_nested_imports() {
    let imports = vec![import_at("modules/geometry", 1, 1)];
    let loaded = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap();

    assert_eq!(names(&loaded), vec!["geometry", "utils"]);
}

#[test]
fn test_load_modules_loads_a_shared_module_once() {
    let imports = vec![
        import_at("modules/utils", 1, 1),
        import_at("modules/geometry", 2, 1),
    ];
    let loaded = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap();

    assert_eq!(names(&loaded), vec!["utils", "geometry"]);
}

#[test]
fn test_load_modules_stops_on_cycles() {
    let imports = vec![import_at("modules/cycle_a", 1, 1)];
    let loaded = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap();

    assert_eq!(names(&loaded), vec!["cycle_a", "cycle_b"]);
}

#[test]
fn test_load_modules_rejects_two_files_with_the_same_name() {
    let imports = vec![
        import_at("modules/utils", 1, 1),
        import_at("other/utils", 2, 1),
    ];
    let error = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap_err();

    assert_eq!(
        error.message,
        "Module name 'utils' is already used by another file"
    );
    assert_eq!((error.line, error.column), (2, 1));
}

#[test]
fn test_load_modules_rejects_a_name_that_is_not_an_identifier() {
    let imports = vec![import_at("modules/my-lib", 4, 1)];
    let error = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap_err();

    assert_eq!(
        error.message,
        "Invalid module name in import 'modules/my-lib'"
    );
    assert_eq!((error.line, error.column), (4, 1));
    assert_eq!(error.file.as_deref(), Some("tests/fixtures/main.plust"));
}

#[test]
fn test_load_modules_checks_the_name_before_reading_the_file() {
    let imports = vec![import_at("", 1, 1)];
    let error = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/main.plust"),
        &imports,
    )
    .unwrap_err();

    assert!(error.message.starts_with("Invalid module name"));
}

#[test]
fn test_module_cannot_import_the_main_file() {
    let imports = vec![import_at("lib/uses_main", 1, 1)];
    let error = load_modules(
        ParserKind::Custom,
        Path::new("tests/fixtures/imports/main.plust"),
        &imports,
    )
    .unwrap_err();

    assert!(error.message.starts_with("Cannot import the main file"));
    assert_eq!((error.line, error.column), (1, 1));
    // Compared as paths: on Windows the joined part uses `\`.
    assert_eq!(
        error.file.as_deref().map(Path::new),
        Some(Path::new("tests/fixtures/imports/lib/uses_main.plust"))
    );
}

#[test]
fn test_load_modules_rejects_reserved_names() {
    for path in [
        "lib/Game",
        "lib/print",
        "lib/Player",
        "lib/Board",
        "lib/roll",
        "lib/if",
        "lib/game",
    ] {
        let imports = vec![import_at(path, 3, 1)];
        let error = load_modules(
            ParserKind::Custom,
            Path::new("tests/fixtures/main.plust"),
            &imports,
        )
        .unwrap_err();

        assert!(
            error.message.starts_with("Reserved module name"),
            "{path}: {}",
            error.message
        );
        assert_eq!((error.line, error.column), (3, 1));
        assert_eq!(error.file.as_deref(), Some("tests/fixtures/main.plust"));
    }
}
