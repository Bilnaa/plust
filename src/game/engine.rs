use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;

use crate::ast::{Module, Program, Statement};
use crate::error::{PlustResult, RuntimeError};
use crate::game::{GameSignal, GameState};
use crate::runtime::interpreter::{Flow, Interpreter};

// Résultat final d'une partie terminée par `Game.win(p)` ou `Game.draw()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOutcome {
    pub winner: Option<String>,
    pub draw: bool,
}

impl GameOutcome {
    pub fn win(winner: impl Into<String>) -> Self {
        Self {
            winner: Some(winner.into()),
            draw: false,
        }
    }

    pub fn draw() -> Self {
        Self {
            winner: None,
            draw: true,
        }
    }
}

enum SignalAction {
    Continue,
    RetryInput,
    Finished(GameOutcome),
}

// Moteur d'exécution d'une partie Plust : orchestre `setup` puis la boucle
// `input -> rules -> play -> end -> joueur suivant` autour d'un `Interpreter` et d'un `GameState`.
pub struct GameEngine {
    program: Program,
    state: Rc<RefCell<GameState>>,
    interpreter: Interpreter,
    // Conservé après fin de partie pour rendre un second appel à `run()` idempotent.
    outcome: Option<GameOutcome>,
}

impl GameEngine {
    pub fn new(program: Program, state: GameState) -> PlustResult<Self> {
        let mut interpreter = Interpreter::from_program(&program)?;
        let shared_state = Rc::new(RefCell::new(state));
        interpreter.attach_game(Rc::clone(&shared_state));
        Ok(Self {
            program,
            state: shared_state,
            interpreter,
            outcome: None,
        })
    }

    // Raccourci pour lancer un programme qui enregistre ses joueurs dans `setup` via `Game.players`.
    pub fn from_program(program: Program) -> PlustResult<Self> {
        Self::new(program, GameState::empty())
    }

    pub fn set_main_file(&mut self, file: &str) {
        self.interpreter.set_main_file(file);
    }

    pub fn register_module(&mut self, name: &str, module: &Module, file: &str) -> PlustResult<()> {
        self.interpreter.register_module(name, module, file)
    }

    pub fn state(&self) -> &Rc<RefCell<GameState>> {
        &self.state
    }

    pub fn run(
        &mut self,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> PlustResult<GameOutcome> {
        // Partie déjà terminée : renvoie le résultat connu sans ré-exécuter `setup`.
        if self.state.borrow().is_over() {
            if let Some(outcome) = &self.outcome {
                return Ok(outcome.clone());
            }
            if let SignalAction::Finished(outcome) = self.consume_signal(output) {
                return Ok(outcome);
            }
            return Err(RuntimeError::new("Game is already over", 1, 1));
        }

        // 1. Phase `setup` exécutée directement dans le scope global (ses `var` sont globales).
        self.interpreter.execute_in_global_with_io(
            Some("setup"),
            &self.program.game.setup,
            input,
            output,
        )?;
        match self.consume_signal(output) {
            SignalAction::Finished(outcome) => return Ok(outcome),
            SignalAction::RetryInput => {
                let (line, col) = self
                    .interpreter
                    .take_last_signal_pos()
                    .unwrap_or_else(|| Self::phase_pos(&self.program.game.setup));
                return Err(RuntimeError::new(
                    "Game.error is not allowed in setup",
                    line,
                    col,
                ));
            }
            SignalAction::Continue => {}
        }

        if !self.state.borrow().has_players() {
            let (line, col) = Self::phase_pos(&self.program.game.setup);
            return Err(RuntimeError::new(
                "No players registered: setup must call Game.players(...)",
                line,
                col,
            ));
        }

        // 2. Boucle par tour : input -> rules (optionnel) -> play -> end -> joueur suivant.
        while !self.state.borrow().is_over() {
            let flow = self.interpreter.execute_phase_with_io(
                "input",
                None,
                &self.program.game.input,
                input,
                output,
            )?;
            match self.consume_signal(output) {
                SignalAction::Finished(outcome) => return Ok(outcome),
                SignalAction::RetryInput => continue,
                SignalAction::Continue => {}
            }

            let move_value = match flow {
                Flow::Return(Some(val)) => val,
                _ => {
                    let (line, col) = Self::phase_pos(&self.program.game.input);
                    return Err(RuntimeError::new(
                        "Input phase must return a move",
                        line,
                        col,
                    ));
                }
            };

            if let Some(rules) = &self.program.game.rules {
                let param = rules
                    .parameter
                    .as_deref()
                    .map(|name| (name, move_value.clone()));
                self.interpreter.execute_phase_with_io(
                    "rules",
                    param,
                    &rules.body,
                    input,
                    output,
                )?;
                match self.consume_signal(output) {
                    SignalAction::Finished(outcome) => return Ok(outcome),
                    SignalAction::RetryInput => continue,
                    SignalAction::Continue => {}
                }
            }

            let play_param = self
                .program
                .game
                .play
                .parameter
                .as_deref()
                .map(|name| (name, move_value.clone()));
            self.interpreter.execute_phase_with_io(
                "play",
                play_param,
                &self.program.game.play.body,
                input,
                output,
            )?;
            match self.consume_signal(output) {
                SignalAction::Finished(outcome) => return Ok(outcome),
                SignalAction::RetryInput => return Err(self.signal_phase_error("play")),
                SignalAction::Continue => {}
            }

            let end_param = self
                .program
                .game
                .end
                .parameter
                .as_deref()
                .map(|name| (name, move_value));
            self.interpreter.execute_phase_with_io(
                "end",
                end_param,
                &self.program.game.end.body,
                input,
                output,
            )?;
            match self.consume_signal(output) {
                SignalAction::Finished(outcome) => return Ok(outcome),
                SignalAction::RetryInput => return Err(self.signal_phase_error("end")),
                SignalAction::Continue => self.state.borrow_mut().advance_turn(),
            }
        }

        Err(RuntimeError::new("Game is already over", 1, 1))
    }

    // Consomme le signal de phase en attente : `Error` est affiché (écriture ignorée comme
    // avec l'ancien `StdConsole`), `Win`/`Draw` terminent la partie et sont mémorisés.
    fn consume_signal(&mut self, output: &mut dyn Write) -> SignalAction {
        let signal = self.state.borrow_mut().take_signal();
        match signal {
            None => SignalAction::Continue,
            Some(GameSignal::Error(msg)) => {
                let _ = writeln!(output, "{msg}");
                SignalAction::RetryInput
            }
            Some(GameSignal::Win(index)) => {
                let winner = self
                    .state
                    .borrow()
                    .player_name(index)
                    .unwrap_or_else(|| format!("Player #{index}"));
                let _ = writeln!(output, "{winner} gagne !");
                let outcome = GameOutcome::win(winner);
                self.outcome = Some(outcome.clone());
                SignalAction::Finished(outcome)
            }
            Some(GameSignal::Draw) => {
                let _ = writeln!(output, "Match nul !");
                let outcome = GameOutcome::draw();
                self.outcome = Some(outcome.clone());
                SignalAction::Finished(outcome)
            }
        }
    }

    // `Game.error` ne rejoue le tour qu'avant que le coup soit appliqué : depuis `play` ou `end`,
    // relancer `input` rejouerait le joueur alors que la pièce est déjà posée et les compteurs
    // avancés. C'est donc une `RuntimeError`, comme dans `setup`.
    fn signal_phase_error(&mut self, phase: &str) -> RuntimeError {
        let (line, column) = self.interpreter.take_last_signal_pos().unwrap_or((1, 1));
        RuntimeError::new(
            format!("Game.error is not allowed in {phase} (only in input and rules)"),
            line,
            column,
        )
    }

    fn phase_pos(statements: &[Statement]) -> (usize, usize) {
        statements
            .first()
            .map(|stmt| (stmt.line, stmt.column))
            .unwrap_or((1, 1))
    }
}

#[cfg(test)]
mod tests;
