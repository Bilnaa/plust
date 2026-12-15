// Propriétés sur `Player`/`Cell`, méthodes natives sur `Player` et parsing des coordonnées.

use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;

use super::{expect_int, expect_string, print_line_at, read_line_at};
use crate::error::{PlustResult, RuntimeError};
use crate::game::{Cell, Player};
use crate::runtime::value::Value;

pub(super) fn get_player_property(
    player: &Rc<RefCell<Player>>,
    name: &str,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    let p = player.borrow();
    match name {
        "name" => Ok(Value::String(p.name().to_string())),
        "symbol" => Ok(Value::String(p.symbol().to_string())),
        other => p.get_prop(other).ok_or_else(|| {
            RuntimeError::new(
                format!("Unknown property '{other}' on Player"),
                line,
                column,
            )
        }),
    }
}

pub(super) fn set_player_property(
    player: &Rc<RefCell<Player>>,
    name: &str,
    value: Value,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    if name == "name" || name == "symbol" {
        return Err(RuntimeError::new(
            format!("Property '{name}' on Player is read-only"),
            line,
            column,
        ));
    }
    player
        .borrow_mut()
        .set_prop(name.to_string(), value.clone());
    Ok(value)
}

pub(super) fn get_cell_property(
    cell: Cell,
    name: &str,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match name {
        "row" => Ok(Value::Int(cell.row as i64)),
        "col" => Ok(Value::Int(cell.column as i64)),
        other => Err(RuntimeError::new(
            format!("Unknown property '{other}' on Cell"),
            line,
            column,
        )),
    }
}

pub(super) fn set_cell_property(name: &str, line: usize, column: usize) -> PlustResult<Value> {
    Err(RuntimeError::new(
        format!("Property '{name}' on Cell is read-only"),
        line,
        column,
    ))
}

pub(super) fn call_player_method(
    player: &Rc<RefCell<Player>>,
    name: &str,
    mut args: Vec<Value>,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match name {
        "skip" => {
            let n = expect_int(&args[0], "Player.skip", line, column)?;
            let count = usize::try_from(n).map_err(|_| {
                RuntimeError::new(
                    format!("Player.skip expects a non-negative Int, got {n}"),
                    line,
                    column,
                )
            })?;
            player.borrow_mut().skip(count);
            Ok(Value::Null)
        }
        "wait" => {
            let msg = expect_string(args.remove(0), "Player.wait", line, column)?;
            print_line_at(output, &msg, line, column)?;
            read_line_at(input, output, "", line, column)?;
            Ok(Value::Null)
        }
        "input_number" => {
            let prompt = format!("{} > ", player.borrow().name());
            loop {
                let raw = read_line_at(input, output, &prompt, line, column)?;
                let trimmed = raw.trim();
                match trimmed.parse::<i64>() {
                    Ok(n) => return Ok(Value::Int(n)),
                    Err(_) => print_line_at(
                        output,
                        &format!("Invalid number input '{trimmed}': expected an integer"),
                        line,
                        column,
                    )?,
                }
            }
        }
        "input_cell" => {
            let prompt = format!("{} > ", player.borrow().name());
            loop {
                let raw = read_line_at(input, output, &prompt, line, column)?;
                match parse_cell(&raw) {
                    Ok(cell) => return Ok(Value::Cell(cell)),
                    Err(message) => print_line_at(output, &message, line, column)?,
                }
            }
        }
        _ => Err(RuntimeError::new(
            format!("Unknown method '{name}' on Player"),
            line,
            column,
        )),
    }
}

// Une saisie invalide n'est jamais fatale : `input_cell` affiche le message et redemande une ligne
// (un EOF reste une `RuntimeError` « Unexpected end of input » remontée par `read_line_at`), pour
// qu'une démo jouable survive à une faute de frappe. Les coordonnées sont parsées en `i64` puis les
// négatifs rejetés avant la conversion en `usize` : empêche qu'un grand `usize` (> i64::MAX)
// devienne négatif à la lecture de `cell.row` / `cell.col`.
fn parse_cell(raw: &str) -> Result<Cell, String> {
    let trimmed = raw.trim();
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    let [row, col] = parts.as_slice() else {
        return Err(format!(
            "Invalid cell input '{trimmed}': expected 'row col'"
        ));
    };
    let row = parse_cell_coord(row).ok_or_else(|| invalid_cell_message(trimmed))?;
    let col = parse_cell_coord(col).ok_or_else(|| invalid_cell_message(trimmed))?;
    Ok(Cell::new(row, col))
}

fn invalid_cell_message(trimmed: &str) -> String {
    format!("Invalid cell input '{trimmed}': expected 'row col' with non-negative integers")
}

fn parse_cell_coord(token: &str) -> Option<usize> {
    token
        .parse::<i64>()
        .ok()
        .filter(|&n| n >= 0)
        .and_then(|n| usize::try_from(n).ok())
}
