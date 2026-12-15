use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;

use crate::error::{PlustResult, RuntimeError};
use crate::game::{Cell, Player, board::Board};

// Valeur pendant l'exécution (≠ LiteralValue de ast.rs, valeur écrite dans le code).
// Player et Board utilisent Rc<RefCell<...>> pour partager leur état mutable entre variables,
// tableaux et GameState (ex. Jeu de l'oie : `for (p in players) { p.pos = 0; }`).
#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Null,
    Array(Vec<Value>),
    Player(Rc<RefCell<Player>>),
    Board(Rc<RefCell<Board<Value>>>),
    Cell(Cell),
}

// Implémentation manuelle pour unifier l'égalité numérique (`1 == 1.0`, y compris dans les
// tableaux) et comparer `Board` par identité (`Rc::ptr_eq`) afin d'éviter un débordement de pile
// sur un plateau auto-référentiel (`b.set(0, 0, b); b == b`).
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => {
                int_equals_float(*a, *b)
            }
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Boolean(a), Value::Boolean(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Player(a), Value::Player(b)) => Rc::ptr_eq(a, b) || *a.borrow() == *b.borrow(),
            (Value::Board(a), Value::Board(b)) => Rc::ptr_eq(a, b),
            (Value::Cell(a), Value::Cell(b)) => a == b,
            _ => false,
        }
    }
}

// `Eq` repose sur deux invariants tenus à la création des flottants : aucun `Float` non fini
// (littéraux refusés par les parsers, résultats refusés par `float_op`) et égalité `Int`/`Float`
// exacte (voir `int_equals_float`), ce qui rend la relation réflexive et transitive.
impl Eq for Value {}

// Égalité exacte entre un entier et un flottant : `a as f64 == b` perd de la précision au-delà de
// 2^53 et rendrait l'égalité non transitive (`9007199254740993 == 9007199254740992.0` serait vrai
// en même temps que `9007199254740992 == 9007199254740992.0`).
fn int_equals_float(value: i64, float: f64) -> bool {
    compare_int_float(value, float) == Some(Ordering::Equal)
}

// Ordre exact entre un entier et un flottant, sans passer par `value as f64` (qui perd la précision
// au-delà de 2^53). `None` seulement pour `NaN`, que Plust n'autorise pas à la création.
pub(crate) fn compare_int_float(value: i64, float: f64) -> Option<Ordering> {
    // 2^63, borne haute exacte en `f64` : à cette valeur `as i64` saturerait et confondrait
    // `i64::MAX` avec 2^63.
    const I64_UPPER_BOUND: f64 = 9_223_372_036_854_775_808.0;
    if float.is_nan() {
        return None;
    }
    if float >= I64_UPPER_BOUND {
        return Some(Ordering::Less);
    }
    if float < -I64_UPPER_BOUND {
        return Some(Ordering::Greater);
    }
    // Ici `trunc()` est dans la plage `i64` : la conversion est exacte.
    let truncated = float.trunc() as i64;
    match value.cmp(&truncated) {
        Ordering::Equal if float.fract() > 0.0 => Some(Ordering::Less),
        Ordering::Equal if float.fract() < 0.0 => Some(Ordering::Greater),
        ordering => Some(ordering),
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

// Largeur au-delà de laquelle une liste passe sur plusieurs lignes dans le REPL.
const PRETTY_WIDTH: usize = 72;

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "Int",
            Value::Float(_) => "Float",
            Value::String(_) => "String",
            Value::Boolean(_) => "Boolean",
            Value::Null => "Null",
            Value::Array(_) => "Array",
            Value::Player(_) => "Player",
            Value::Board(_) => "Board",
            Value::Cell(_) => "Cell",
        }
    }

    // Représentation textuelle partagée par `print`, `board.show()` et l'affichage de valeurs.
    // Les flottants finis entiers gardent toujours `.0` (ex. `3.0`).
    pub fn display(&self) -> String {
        match self {
            Value::Int(n) => n.to_string(),
            Value::Float(x) => {
                let s = x.to_string();
                if x.is_finite() && !s.contains('.') {
                    format!("{s}.0")
                } else {
                    s
                }
            }
            Value::String(s) => s.clone(),
            Value::Boolean(b) => b.to_string(),
            Value::Null => String::from("null"),
            Value::Array(items) => {
                let parts: Vec<String> = items.iter().map(Value::display).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Player(player) => player.borrow().symbol().to_string(),
            Value::Board(board) => {
                let b = board.borrow();
                format!("Board({}x{})", b.height(), b.width())
            }
            Value::Cell(cell) => format!("({}, {})", cell.row, cell.column),
        }
    }

    // Rendu du REPL, plus lisible que `display` : chaînes entre guillemets (on distingue
    // `"abc"` de la valeur `abc`), listes longues sur plusieurs lignes, plateau dessiné.
    // `display` reste le contrat de `print` et de `board.show` (voir DECISIONS).
    pub fn pretty(&self) -> String {
        self.pretty_inner(true)
    }

    fn pretty_inner(&self, top_level: bool) -> String {
        match self {
            // Pas d'échappement Rust : le langage n'a pas de séquences d'échappement, donc
            // `{:?}` afficherait des antislashs qui n'existent pas dans la valeur.
            Value::String(s) => format!("\"{s}\""),
            // Une liste vide s'affiche comme `display` : `[]`.
            Value::Array(items) if !items.is_empty() => {
                let parts: Vec<String> =
                    items.iter().map(|item| item.pretty_inner(false)).collect();
                let inline = format!("[{}]", parts.join(", "));
                if inline.chars().count() <= PRETTY_WIDTH && !inline.contains('\n') {
                    inline
                } else {
                    // Une entrée par ligne, décalée de deux espaces.
                    let lines: Vec<String> = parts.iter().map(|part| indent(part, 2)).collect();
                    format!("[\n{}\n]", lines.join(",\n"))
                }
            }
            // La grille n'est dessinée qu'au premier niveau : dans une liste, un plateau
            // prendrait plusieurs lignes au milieu d'une valeur.
            Value::Board(board) if top_level => board.borrow().render(Value::display),
            _ => self.display(),
        }
    }

    // Conditions strictes : seul un booléen est accepté.
    pub fn check_condition(&self, line: usize, column: usize) -> PlustResult<bool> {
        match self {
            // b est une référence vers le bool : *b lit la valeur
            Value::Boolean(b) => Ok(*b),
            _ => Err(RuntimeError::new(
                format!("Condition must be a Boolean, got {}", self.type_name()),
                line,
                column,
            )),
        }
    }
}

// Décale chaque ligne de `n` espaces : les listes imbriquées restent alignées.
fn indent(text: &str, n: usize) -> String {
    let pad = " ".repeat(n);
    text.lines()
        .map(|line| format!("{pad}{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
