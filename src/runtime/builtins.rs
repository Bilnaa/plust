// Point d'entrée des builtins : tables d'arité, dispatch propriétés/méthodes et helpers partagés.
// Les E/S passent par `std::io::{BufRead, Write}` (tests via `Cursor`/`Vec<u8>`).

use std::io::{BufRead, Write};

mod board;
mod game;
mod globals;
mod player;
mod rng;

pub use game::{BuiltinOutcome, call_game_method, get_game_property};
pub use globals::call_global;
pub use rng::Rng;

use crate::error::{PlustResult, RuntimeError};
#[cfg(test)]
use crate::game::{Cell, GameState, Player, board::Board};
use crate::runtime::value::Value;

pub fn global_arity(name: &str) -> Option<usize> {
    match name {
        "print" | "roll" => Some(1),
        "Player" | "Board" => Some(2),
        _ => None,
    }
}

// Noms globaux toujours disponibles, pour la complétion du REPL. `Game` n'est pas une
// fonction mais l'objet de la couche moteur ; les autres sont dans `global_arity`.
pub const GLOBALS: [&str; 5] = ["print", "roll", "Player", "Board", "Game"];

pub fn game_method_arity(name: &str) -> Option<usize> {
    match name {
        "players" | "error" | "win" => Some(1),
        "draw" => Some(0),
        _ => None,
    }
}

pub fn method_arity(receiver: &Value, name: &str) -> Option<usize> {
    match receiver {
        Value::Board(_) => match name {
            "show" | "is_full" => Some(0),
            "top" | "is_column_full" => Some(1),
            "get" | "inside" | "aligned" => Some(2),
            "set" => Some(3),
            _ => None,
        },
        Value::Player(_) => match name {
            "input_number" | "input_cell" => Some(0),
            "skip" | "wait" => Some(1),
            _ => None,
        },
        _ => None,
    }
}

pub fn get_property(object: Value, name: &str, line: usize, column: usize) -> PlustResult<Value> {
    match object {
        Value::Player(player) => player::get_player_property(&player, name, line, column),
        Value::Board(board) => board::get_board_property(&board, name, line, column),
        Value::Cell(cell) => player::get_cell_property(cell, name, line, column),
        other => Err(RuntimeError::new(
            format!("Unknown property '{name}' on {}", other.type_name()),
            line,
            column,
        )),
    }
}

pub fn set_property(
    object: Value,
    name: &str,
    value: Value,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match object {
        Value::Player(player) => player::set_player_property(&player, name, value, line, column),
        Value::Board(_) => board::set_board_property(name, line, column),
        Value::Cell(_) => player::set_cell_property(name, line, column),
        other => Err(RuntimeError::new(
            format!("Cannot set property '{name}' on {}", other.type_name()),
            line,
            column,
        )),
    }
}

pub fn call_method(
    receiver: Value,
    name: &str,
    args: Vec<Value>,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match receiver {
        Value::Board(board) => board::call_board_method(&board, name, args, output, line, column),
        Value::Player(player) => {
            player::call_player_method(&player, name, args, input, output, line, column)
        }
        other => Err(RuntimeError::new(
            format!("Unknown method '{name}' on {}", other.type_name()),
            line,
            column,
        )),
    }
}

fn expect_int(value: &Value, context: &str, line: usize, column: usize) -> PlustResult<i64> {
    match value {
        Value::Int(n) => Ok(*n),
        other => Err(RuntimeError::new(
            format!("{context} expects an Int, got {}", other.type_name()),
            line,
            column,
        )),
    }
}

fn expect_string(value: Value, context: &str, line: usize, column: usize) -> PlustResult<String> {
    match value {
        Value::String(s) => Ok(s),
        other => Err(RuntimeError::new(
            format!("{context} expects a String, got {}", other.type_name()),
            line,
            column,
        )),
    }
}

// Écrit une ligne sur la sortie (message suivi de `\n`) ; une erreur d'écriture devient une
// `RuntimeError` « I/O error: … » à la position de l'appel.
fn print_line_at(
    output: &mut dyn Write,
    text: &str,
    line: usize,
    column: usize,
) -> PlustResult<()> {
    writeln!(output, "{text}")
        .map_err(|err| RuntimeError::new(format!("I/O error: {err}"), line, column))
}

// Écrit le prompt sans retour à la ligne puis lit une ligne sur l'entrée ; EOF (0 octet) →
// « Unexpected end of input », à la position de l'appel comme toute erreur d'E/S.
fn read_line_at(
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    prompt: &str,
    line: usize,
    column: usize,
) -> PlustResult<String> {
    if !prompt.is_empty() {
        output
            .write_all(prompt.as_bytes())
            .and_then(|()| output.flush())
            .map_err(|err| RuntimeError::new(format!("I/O error: {err}"), line, column))?;
    }
    let mut raw = String::new();
    let bytes = input
        .read_line(&mut raw)
        .map_err(|err| RuntimeError::new(format!("I/O error: {err}"), line, column))?;
    if bytes == 0 {
        return Err(RuntimeError::new("Unexpected end of input", line, column));
    }
    Ok(raw.trim_end_matches(['\r', '\n']).to_string())
}

#[cfg(test)]
mod tests;
