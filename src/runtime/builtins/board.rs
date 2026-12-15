// Propriétés et méthodes natives sur `Board`, ainsi que la validation des indices.

use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

use super::{expect_int, print_line_at};
use crate::error::{PlustResult, RuntimeError};
use crate::game::board::Board;
use crate::runtime::value::Value;

pub(super) fn get_board_property(
    board: &Rc<RefCell<Board<Value>>>,
    name: &str,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    let b = board.borrow();
    match name {
        "height" => Ok(Value::Int(b.height() as i64)),
        "width" => Ok(Value::Int(b.width() as i64)),
        other => Err(RuntimeError::new(
            format!("Unknown property '{other}' on Board"),
            line,
            column,
        )),
    }
}

pub(super) fn set_board_property(name: &str, line: usize, column: usize) -> PlustResult<Value> {
    Err(RuntimeError::new(
        format!("Property '{name}' on Board is read-only"),
        line,
        column,
    ))
}

pub(super) fn call_board_method(
    board: &Rc<RefCell<Board<Value>>>,
    name: &str,
    args: Vec<Value>,
    output: &mut dyn Write,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match name {
        "show" => {
            let rendered = board.borrow().render(Value::display);
            print_line_at(output, &rendered, line, column)?;
            Ok(Value::Null)
        }
        "get" => {
            let row = expect_int(&args[0], "Board.get", line, column)?;
            let col = expect_int(&args[1], "Board.get", line, column)?;
            let (r, c) = check_cell_indices(board, row, col, line, column)?;
            let cell = board
                .borrow()
                .get(r, c)
                .map_err(|err| RuntimeError::new(err.message, line, column))?
                .cloned();
            Ok(cell.unwrap_or(Value::Null))
        }
        "set" => {
            let mut iter = args.into_iter();
            let row = expect_int(&iter.next().unwrap(), "Board.set", line, column)?;
            let col = expect_int(&iter.next().unwrap(), "Board.set", line, column)?;
            let value = iter.next().unwrap();
            let (r, c) = check_cell_indices(board, row, col, line, column)?;
            // `null` vide la case (`None`), jamais `Some(Value::Null)`.
            let slot = match value {
                Value::Null => None,
                other => Some(other),
            };
            board
                .borrow_mut()
                .set(r, c, slot)
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(Value::Null)
        }
        "top" => {
            let col = expect_int(&args[0], "Board.top", line, column)?;
            let c = check_column_index(board, col, line, column)?;
            let top = board
                .borrow()
                .top(c)
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(top.map_or(Value::Null, Value::Cell))
        }
        "inside" => {
            let row = expect_int(&args[0], "Board.inside", line, column)?;
            let col = expect_int(&args[1], "Board.inside", line, column)?;
            let (Ok(r), Ok(c)) = (usize::try_from(row), usize::try_from(col)) else {
                return Ok(Value::Boolean(false));
            };
            Ok(Value::Boolean(board.borrow().inside(r, c)))
        }
        "is_full" => Ok(Value::Boolean(board.borrow().is_full())),
        "is_column_full" => {
            let col = expect_int(&args[0], "Board.is_column_full", line, column)?;
            let Ok(c) = usize::try_from(col) else {
                return Ok(Value::Boolean(false));
            };
            Ok(Value::Boolean(board.borrow().is_column_full(c)))
        }
        "aligned" => {
            let cell = match &args[0] {
                Value::Cell(c) => *c,
                other => {
                    return Err(RuntimeError::new(
                        format!(
                            "Board.aligned expects a Cell as first argument, got {}",
                            other.type_name()
                        ),
                        line,
                        column,
                    ));
                }
            };
            let n = expect_int(&args[1], "Board.aligned", line, column)?;
            if n <= 1 {
                return Ok(Value::Boolean(false));
            }
            let Ok(n_usize) = usize::try_from(n) else {
                return Ok(Value::Boolean(false));
            };
            Ok(Value::Boolean(board.borrow().aligned(&cell, n_usize)))
        }
        _ => Err(RuntimeError::new(
            format!("Unknown method '{name}' on Board"),
            line,
            column,
        )),
    }
}

fn check_cell_indices(
    board: &Rc<RefCell<Board<Value>>>,
    row: i64,
    col: i64,
    line: usize,
    column: usize,
) -> PlustResult<(usize, usize)> {
    match (usize::try_from(row), usize::try_from(col)) {
        (Ok(r), Ok(c)) => Ok((r, c)),
        _ => {
            let b = board.borrow();
            Err(RuntimeError::new(
                format!(
                    "Cell out of bounds: ({row}, {col}) for a {}x{} board.",
                    b.height(),
                    b.width()
                ),
                line,
                column,
            ))
        }
    }
}

fn check_column_index(
    board: &Rc<RefCell<Board<Value>>>,
    col: i64,
    line: usize,
    column: usize,
) -> PlustResult<usize> {
    usize::try_from(col).map_err(|_| {
        let w = board.borrow().width();
        RuntimeError::new(
            format!("Column out of bounds: {col} (width {w})."),
            line,
            column,
        )
    })
}
