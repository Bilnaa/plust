// Propriétés et méthodes statiques sur `Game` (`current`, `players`, `error`, `win`, `draw`).

use std::cell::RefCell;
use std::rc::Rc;

use super::expect_string;
use crate::error::{PlustResult, RuntimeError};
use crate::game::{GameSignal, GameState};
use crate::runtime::value::Value;

// Résultat d'une méthode `Game.*` : soit une valeur normale, soit un signal qui interrompt
// immédiatement la phase en cours (ONE_PAGER : Game.error, Game.win, Game.draw).
pub enum BuiltinOutcome {
    Value(Value),
    Signal,
}

pub fn get_game_property(
    name: &str,
    game: Option<&Rc<RefCell<GameState>>>,
    line: usize,
    column: usize,
) -> PlustResult<Value> {
    match name {
        "current" => {
            let state = require_game(game, line, column)?;
            let player = state
                .borrow()
                .current_handle()
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(Value::Player(player))
        }
        _ => Err(RuntimeError::new(
            format!("Unknown property '{name}' on Game"),
            line,
            column,
        )),
    }
}

pub fn call_game_method(
    name: &str,
    mut args: Vec<Value>,
    game: Option<&Rc<RefCell<GameState>>>,
    line: usize,
    column: usize,
) -> PlustResult<BuiltinOutcome> {
    let state = require_game(game, line, column)?;
    match name {
        "players" => {
            let list = match args.remove(0) {
                Value::Array(items) => items,
                other => {
                    return Err(RuntimeError::new(
                        format!(
                            "Game.players expects an Array of Player, got {}",
                            other.type_name()
                        ),
                        line,
                        column,
                    ));
                }
            };
            let mut players = Vec::with_capacity(list.len());
            for item in list {
                match item {
                    Value::Player(player) => players.push(player),
                    other => {
                        return Err(RuntimeError::new(
                            format!(
                                "Game.players expects an Array of Player, got element of type {}",
                                other.type_name()
                            ),
                            line,
                            column,
                        ));
                    }
                }
            }
            state
                .borrow_mut()
                .register_players(players)
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(BuiltinOutcome::Value(Value::Null))
        }
        "error" => {
            let msg = expect_string(args.remove(0), "Game.error", line, column)?;
            state
                .borrow_mut()
                .set_signal(GameSignal::Error(msg))
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(BuiltinOutcome::Signal)
        }
        "win" => {
            let target = match args.remove(0) {
                Value::Player(player) => player,
                other => {
                    return Err(RuntimeError::new(
                        format!("Game.win expects a Player, got {}", other.type_name()),
                        line,
                        column,
                    ));
                }
            };
            let index = state.borrow().find_player_index(&target).ok_or_else(|| {
                RuntimeError::new("Unknown player passed to Game.win", line, column)
            })?;
            state
                .borrow_mut()
                .set_signal(GameSignal::Win(index))
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(BuiltinOutcome::Signal)
        }
        "draw" => {
            state
                .borrow_mut()
                .set_signal(GameSignal::Draw)
                .map_err(|err| RuntimeError::new(err.message, line, column))?;
            Ok(BuiltinOutcome::Signal)
        }
        _ => Err(RuntimeError::new(
            format!("Unknown method '{name}' on Game"),
            line,
            column,
        )),
    }
}

fn require_game(
    game: Option<&Rc<RefCell<GameState>>>,
    line: usize,
    column: usize,
) -> PlustResult<&Rc<RefCell<GameState>>> {
    game.ok_or_else(|| RuntimeError::new("No game attached to interpreter", line, column))
}
