// Point d'entrée : sans argument, lance le REPL ; avec un fichier `.plust`, exécute le programme.
// Usage : plust [--parser=custom|generated] [--] [file.plust] (parser maison par défaut).
mod antlr;
#[allow(dead_code)]
mod ast;
#[allow(dead_code)]
mod error;
#[allow(dead_code)]
mod game;
#[allow(dead_code)]
mod lexer;
#[allow(dead_code)]
mod modules;
#[allow(dead_code)]
mod parser;
mod parsing;
mod repl;
#[allow(dead_code)]
mod runtime;
#[allow(dead_code)]
mod token;

use std::io::{stdin, stdout};
use std::process::ExitCode;
use std::{env, fs};

use crate::game::engine::GameEngine;
use crate::parsing::{ParserKind, parse_kind, parse_program};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let mut kind = ParserKind::Custom;
    let mut path: Option<String> = None;
    let mut options = true;
    let mut check = false;

    for arg in &args[1..] {
        if options && arg == "--" {
            options = false;
        } else if let Some(value) = arg.strip_prefix("--parser=").filter(|_| options) {
            match parse_kind(value) {
                Ok(chosen) => kind = chosen,
                Err(msg) => {
                    eprintln!("{msg}");
                    return ExitCode::from(2);
                }
            }
        } else if options && arg == "--check" {
            check = true;
        } else if options && (arg == "-h" || arg == "--help") {
            println!("Usage: plust [--parser=custom|generated] [--check] [--] [file.plust]");
            println!("--check: report syntax and loading errors without running the game.");
            println!("Without a file, starts the interactive REPL (custom parser only).");
            return ExitCode::SUCCESS;
        } else if options && arg == "--parser" {
            eprintln!("Expected --parser=custom|generated");
            return ExitCode::from(2);
        } else if options && arg.starts_with("--") {
            eprintln!("Unknown option '{arg}'");
            return ExitCode::from(2);
        } else if path.is_some() {
            eprintln!("Only one file can be run");
            return ExitCode::from(2);
        } else {
            path = Some(arg.clone());
        }
    }

    // Sans fichier : REPL, qui ne connaît que le parser maison.
    let Some(path) = path else {
        if check {
            eprintln!("--check needs a file");
            return ExitCode::from(2);
        }
        if kind == ParserKind::Custom {
            return repl::run();
        }
        eprintln!(
            "The REPL only supports the custom parser; pass a file to use --parser=generated."
        );
        return ExitCode::from(2);
    };

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("Cannot read {path}: {e}");
            return ExitCode::from(2);
        }
    };

    let program = match parse_program(kind, &source) {
        Ok(program) => program,
        Err(errors) => {
            for error in errors {
                eprintln!("{error}");
            }
            return ExitCode::from(1);
        }
    };

    let loaded = match modules::load_modules(kind, std::path::Path::new(&path), &program.imports) {
        Ok(loaded) => loaded,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };

    let mut engine = match GameEngine::from_program(program) {
        Ok(engine) => engine,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };

    engine.set_main_file(&path);
    for module in &loaded {
        let file = module.path.display().to_string();
        if let Err(e) = engine.register_module(&module.name, &module.module, &file) {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    }

    // --check : tout est chargé sans erreur, on s'arrête avant de lancer la partie
    // (utilisé par l'extension VS Code pour afficher les erreurs dans l'éditeur).
    if check {
        return ExitCode::SUCCESS;
    }

    match engine.run(&mut stdin().lock(), &mut stdout().lock()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
