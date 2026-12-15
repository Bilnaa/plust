use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use crate::{
    ast::{Import, Module},
    error::{PlustResult, RuntimeError},
    parsing::ParserKind,
};

#[derive(Debug)]
pub struct LoadedModule {
    pub name: String,
    pub module: Module,
    pub path: PathBuf,
}

pub fn module_name(import_path: &str) -> Option<String> {
    std::path::Path::new(import_path)
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_alphabetic() || first == '_' => {
            chars.all(|c| c.is_alphanumeric() || c == '_')
        }
        _ => false,
    }
}

fn is_reserved_name(name: &str) -> bool {
    crate::token::keyword(name).is_some() || crate::runtime::builtins::GLOBALS.contains(&name)
}

fn resolve_import_path(importing_file: &Path, import_path: &str) -> PathBuf {
    let directory = importing_file.parent().unwrap_or(Path::new(""));
    directory.join(format!("{import_path}.plust"))
}

fn read_module(
    kind: ParserKind,
    path: &Path,
    import: &Import,
    importing_file: &Path,
) -> PlustResult<Module> {
    let source = std::fs::read_to_string(path).map_err(|e| {
        RuntimeError::new(
            format!("Cannot read module '{}': {e}", path.display()),
            import.line,
            import.column,
        )
        .with_file(importing_file.display().to_string())
    })?;
    crate::parsing::parse_module(kind, &source).map_err(|errors| {
        let file = path.display().to_string();
        let mut errors = errors.into_iter().map(|error| {
            RuntimeError::new(error.message, error.line, error.column).with_file(file.clone())
        });
        let mut first = errors.next().unwrap_or_else(|| {
            RuntimeError::new("Cannot parse module", 1, 1).with_file(file.clone())
        });
        first.related.extend(errors);
        first
    })
}

pub fn load_modules(
    kind: ParserKind,
    main_file: &Path,
    imports: &[Import],
) -> PlustResult<Vec<LoadedModule>> {
    let mut loaded = Vec::new();
    let mut visited = HashSet::new();
    let main_key = std::fs::canonicalize(main_file).unwrap_or_else(|_| main_file.to_path_buf());
    load_imports(
        kind,
        main_file,
        &main_key,
        imports,
        &mut loaded,
        &mut visited,
    )?;
    Ok(loaded)
}

fn load_imports(
    kind: ParserKind,
    importing_file: &Path,
    main_key: &Path,
    imports: &[Import],
    loaded: &mut Vec<LoadedModule>,
    visited: &mut HashSet<PathBuf>,
) -> PlustResult<()> {
    for import in imports {
        let path = resolve_import_path(importing_file, &import.path);
        let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if key == main_key {
            return Err(RuntimeError::new(
                format!("Cannot import the main file '{}'", path.display()),
                import.line,
                import.column,
            )
            .with_file(importing_file.display().to_string()));
        }
        if !visited.insert(key) {
            continue;
        }
        let name = module_name(&import.path)
            .filter(|name| is_identifier(name))
            .ok_or_else(|| {
                RuntimeError::new(
                    format!("Invalid module name in import '{}'", import.path),
                    import.line,
                    import.column,
                )
                .with_file(importing_file.display().to_string())
            })?;
        if is_reserved_name(&name) {
            return Err(RuntimeError::new(
                format!("Reserved module name '{name}' in import '{}'", import.path),
                import.line,
                import.column,
            )
            .with_file(importing_file.display().to_string()));
        }
        let module = read_module(kind, &path, import, importing_file)?;
        if loaded.iter().any(|m| m.name == name) {
            return Err(RuntimeError::new(
                format!("Module name '{name}' is already used by another file"),
                import.line,
                import.column,
            )
            .with_file(importing_file.display().to_string()));
        }
        let nested = module.imports.clone();
        loaded.push(LoadedModule {
            name,
            module,
            path: path.clone(),
        });
        load_imports(kind, &path, main_key, &nested, loaded, visited)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
