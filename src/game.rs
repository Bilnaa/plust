use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use crate::runtime::value::Value;

pub mod board;
pub mod engine;

// Positions 0-based : row 0 en haut, board.height - 1 en bas (cohérent avec Puissance 4).
// Le champ `column` correspond à la propriété `col` côté langage Plust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
}

impl Cell {
    pub fn new(row: usize, column: usize) -> Self {
        Cell { row, column }
    }
}

#[derive(Debug, Clone)]
pub struct Player {
    // Privés pour préserver l'invariant d'unicité de `GameState`.
    name: String,
    symbol: String,
    skip: usize,
    // Propriétés libres attachées au joueur côté Plust (ex. `p.pos = 0`).
    props: HashMap<String, Value>,
}

impl Player {
    pub fn new(name: impl Into<String>, symbol: impl Into<String>) -> Self {
        Player {
            name: name.into(),
            symbol: symbol.into(),
            skip: 0,
            props: HashMap::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub fn skip_remaining(&self) -> usize {
        self.skip
    }

    pub fn skip(&mut self, n: usize) {
        self.skip = self.skip.saturating_add(n);
    }

    pub fn get_prop(&self, name: &str) -> Option<Value> {
        self.props.get(name).cloned()
    }

    pub fn set_prop(&mut self, name: String, value: Value) {
        self.props.insert(name, value);
    }

    pub(crate) fn consume_skip(&mut self) -> bool {
        if self.skip > 0 {
            self.skip -= 1;
            true
        } else {
            false
        }
    }
}

// Deux joueurs sont considérés comme la même pièce sur le plateau s'ils ont
// le même (name, symbol) ; `skip` et `props` sont des états transitoires, ignorés ici.
impl PartialEq for Player {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.symbol == other.symbol
    }
}

impl Eq for Player {}

// Cohérent avec `PartialEq` : seul `(name, symbol)` entre dans le hash, `skip` et `props` sont ignorés.
impl Hash for Player {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.symbol.hash(state);
    }
}

// Erreur locale au moteur de jeu et au plateau (convertie en RuntimeError par l'évaluateur).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameError {
    pub message: String,
}

impl GameError {
    pub fn new(message: impl Into<String>) -> Self {
        GameError {
            message: message.into(),
        }
    }
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for GameError {}

// Signaux de contrôle de flux du moteur (`Game.error`, `Game.win`, `Game.draw`).
// Ce ne sont PAS des `RuntimeError` (décision #12) : ils interrompent la phase
// courante pour redonner la main à la boucle du moteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameSignal {
    Error(String),
    // Index du vainqueur dans `GameState::players`.
    Win(usize),
    Draw,
}

#[derive(Debug, Clone)]
pub struct GameState {
    // Handles partagés avec les `Value::Player` côté script (Jeu de l'oie : `p.pos = 0`).
    players: Vec<Rc<RefCell<Player>>>,
    current: usize,
    signal: Option<GameSignal>,
    // Conservé indépendamment de `signal` pour rester `true` après `take_signal()`.
    over: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self::empty()
    }
}

impl GameState {
    // État initial sans joueurs, destiné au moteur avant l'appel à `Game.players(...)` dans `setup`.
    pub fn empty() -> Self {
        GameState {
            players: Vec::new(),
            current: 0,
            signal: None,
            over: false,
        }
    }

    pub fn new(players: Vec<Player>) -> Result<Self, GameError> {
        let shared = players
            .into_iter()
            .map(|p| Rc::new(RefCell::new(p)))
            .collect();
        Self::from_shared(shared)
    }

    pub fn from_shared(players: Vec<Rc<RefCell<Player>>>) -> Result<Self, GameError> {
        let mut state = Self::empty();
        state.register_players(players)?;
        Ok(state)
    }

    // Enregistre la liste des joueurs une unique fois (appelé par `Game.players(...)`).
    pub fn register_players(&mut self, players: Vec<Rc<RefCell<Player>>>) -> Result<(), GameError> {
        if !self.players.is_empty() {
            return Err(GameError::new("Players have already been registered."));
        }
        Self::validate_players(&players)?;
        self.players = players;
        self.current = 0;
        Ok(())
    }

    fn validate_players(players: &[Rc<RefCell<Player>>]) -> Result<(), GameError> {
        if players.is_empty() {
            return Err(GameError::new("The player list cannot be empty."));
        }

        for (i, player_rc) in players.iter().enumerate() {
            let player = player_rc.borrow();
            for other_rc in &players[i + 1..] {
                let other = other_rc.borrow();
                if *other == *player {
                    return Err(GameError::new(format!(
                        "Duplicate player: '{}' ({}).",
                        player.name, player.symbol
                    )));
                }
                if other.symbol == player.symbol {
                    return Err(GameError::new(format!(
                        "Duplicate symbol: '{}' (used by '{}' and '{}').",
                        player.symbol, player.name, other.name
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn has_players(&self) -> bool {
        !self.players.is_empty()
    }

    pub fn players(&self) -> &[Rc<RefCell<Player>>] {
        &self.players
    }

    pub fn current(&self) -> Option<Ref<'_, Player>> {
        self.players.get(self.current).map(|p| p.borrow())
    }

    pub fn current_mut(&mut self) -> Option<RefMut<'_, Player>> {
        self.players.get(self.current).map(|p| p.borrow_mut())
    }

    pub fn current_handle(&self) -> Result<Rc<RefCell<Player>>, GameError> {
        self.players
            .get(self.current)
            .map(Rc::clone)
            .ok_or_else(|| GameError::new("No players registered yet."))
    }

    pub fn current_index(&self) -> usize {
        self.current
    }

    pub fn find_player_index(&self, target: &Rc<RefCell<Player>>) -> Option<usize> {
        self.players
            .iter()
            .position(|p| Rc::ptr_eq(p, target) || *p.borrow() == *target.borrow())
    }

    pub fn player_name(&self, index: usize) -> Option<String> {
        self.players
            .get(index)
            .map(|p| p.borrow().name().to_string())
    }

    pub fn advance_turn(&mut self) {
        if self.over || self.players.is_empty() {
            return;
        }

        // Si tous les joueurs sont skippés, on saute `min_skip` tours complets d'un coup
        // afin qu'au moins un joueur atteigne 0 et joue effectivement.
        let min_skip = self
            .players
            .iter()
            .map(|p| p.borrow().skip)
            .min()
            .unwrap_or(0);
        if min_skip > 0 {
            for player in &self.players {
                player.borrow_mut().skip -= min_skip;
            }
        }

        let count = self.players.len();
        for offset in 1..=count {
            let index = (self.current + offset) % count;
            if !self.players[index].borrow_mut().consume_skip() {
                self.current = index;
                return;
            }
        }
        unreachable!("at least one player has skip == 0 after the fast-forward");
    }

    pub fn set_signal(&mut self, signal: GameSignal) -> Result<(), GameError> {
        if self.over {
            return Err(GameError::new(
                "Cannot set a signal: the game is already over.",
            ));
        }
        if self.signal.is_some() {
            return Err(GameError::new(
                "Cannot set a signal: a signal is already pending.",
            ));
        }
        if let GameSignal::Win(index) = signal
            && index >= self.players.len()
        {
            return Err(GameError::new(format!(
                "Winner index out of bounds: {index} (player count: {}).",
                self.players.len()
            )));
        }
        if matches!(signal, GameSignal::Win(_) | GameSignal::Draw) {
            self.over = true;
        }
        self.signal = Some(signal);
        Ok(())
    }

    pub fn take_signal(&mut self) -> Option<GameSignal> {
        self.signal.take()
    }

    pub fn is_over(&self) -> bool {
        self.over
    }
}

#[cfg(test)]
mod tests;
