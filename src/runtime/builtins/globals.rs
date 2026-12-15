// Fonctions globales intégrées (`print`, `roll`) et constructeurs natifs (`Player`, `Board`).

use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

use super::{Rng, expect_int, expect_string, print_line_at};
use crate::error::{PlustResult, RuntimeError};
use crate::game::{Player, board::Board};
use crate::runtime::value::Value;

pub fn call_global(
    name: &str,
    mut args: Vec<Value>,
    rng: &mut Rng,
    output: &mut dyn Write,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match name {
        "print" => {
            let value = args.remove(0);
            print_line_at(output, &value.display(), line, column)?;
            Ok(Value::Null)
        }
        "roll" => {
            let sides = expect_int(&args[0], "roll", line, column)?;
            let rolled = rng.roll(sides, line, column)?;
            Ok(Value::Int(rolled))
        }
        "Player" => {
            let mut iter = args.into_iter();
            let player_name = expect_string(iter.next().unwrap(), "Player", line, column)?;
            let symbol = expect_string(iter.next().unwrap(), "Player", line, column)?;
            Ok(Value::Player(Rc::new(RefCell::new(Player::new(
                player_name,
                symbol,
            )))))
        }
        "Board" => {
            let height = expect_int(&args[0], "Board", line, column)?;
            let width = expect_int(&args[1], "Board", line, column)?;
            if height <= 0 || width <= 0 {
                return Err(RuntimeError::new(
                    format!(
                        "Invalid board dimensions: {height}x{width} (height and width must be > 0)."
                    ),
                    line,
                    column,
                ));
            }
            let h = usize::try_from(height).map_err(|_| {
                RuntimeError::new(
                    format!("Board dimensions too large: {height}x{width}."),
                    line,
                    column,
                )
            })?;
            let w = usize::try_from(width).map_err(|_| {
                RuntimeError::new(
                    format!("Board dimensions too large: {height}x{width}."),
                    line,
                    column,
                )
            })?;
            let board = Board::<Value>::new(h, w)
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(Value::Board(Rc::new(RefCell::new(board))))
        }
        _ => Err(RuntimeError::new(
            format!("Unknown function '{name}'"),
            line,
            column,
        )),
    }
}
