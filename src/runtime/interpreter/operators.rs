// Opérateurs : calculs purs sur des Value déjà évaluées (pas d'accès à l'environnement).
use std::cmp::Ordering;

use super::Interpreter;
use crate::{
    ast::{BinaryOperator, UnaryOperator},
    error::{PlustResult, RuntimeError},
    runtime::value::{Value, compare_int_float},
};

impl Interpreter {
    pub(super) fn binary(
        operator: &BinaryOperator,
        left: Value,
        right: Value,
        line: usize,
        column: usize,
    ) -> PlustResult<Value> {
        match (operator, left, right) {
            // `PartialEq` de `Value` gère l'égalité numérique `Int`/`Float` (y compris dans les
            // tableaux) ainsi que l'égalité par identité sur `Board`.
            (BinaryOperator::Equal, l, r) => Ok(Value::Boolean(Self::equal(&l, &r))),
            (BinaryOperator::NotEqual, l, r) => Ok(Value::Boolean(!Self::equal(&l, &r))),
            // `+` concatène deux chaînes ; "a" + 1 reste une erreur de type.
            (BinaryOperator::Add, Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),
            // `<`, `<=`, `>`, `>=` comparent `Int`/`Float` par valeur exacte, comme `==` : convertir
            // l'entier en `f64` rendrait `a <= f` et `a >= f` vrais en même temps que `a == f` faux
            // au-delà de 2^53.
            (
                op @ (BinaryOperator::Less
                | BinaryOperator::LessEqual
                | BinaryOperator::Greater
                | BinaryOperator::GreaterEqual),
                Value::Int(a),
                Value::Float(b),
            ) => Ok(Value::Boolean(Self::ordering_holds(
                op,
                compare_int_float(a, b),
            ))),
            (
                op @ (BinaryOperator::Less
                | BinaryOperator::LessEqual
                | BinaryOperator::Greater
                | BinaryOperator::GreaterEqual),
                Value::Float(a),
                Value::Int(b),
            ) => Ok(Value::Boolean(Self::ordering_holds(
                op,
                compare_int_float(b, a).map(Ordering::reverse),
            ))),
            (_, Value::Int(a), Value::Int(b)) => Self::int_op(operator, a, b, line, column),
            (_, Value::Float(a), Value::Float(b)) => Self::float_op(operator, a, b, line, column),
            // Si l'un des deux est décimal, le calcul est décimal.
            (_, Value::Int(a), Value::Float(b)) => {
                Self::float_op(operator, a as f64, b, line, column)
            }
            (_, Value::Float(a), Value::Int(b)) => {
                Self::float_op(operator, a, b as f64, line, column)
            }
            (op, l, r) => Err(RuntimeError::new(
                format!(
                    "Cannot apply {:?} to {} and {}",
                    op,
                    l.type_name(),
                    r.type_name()
                ),
                line,
                column,
            )),
        }
    }

    // Délégué au `PartialEq` de `Value`, qui unifie déjà `Int`/`Float`.
    fn equal(left: &Value, right: &Value) -> bool {
        left == right
    }

    // Traduit un ordre exact `Int`/`Float` en résultat de comparaison. `None` (NaN, impossible en
    // Plust) donne `false` pour les quatre opérateurs, comme IEEE 754.
    fn ordering_holds(operator: &BinaryOperator, ordering: Option<Ordering>) -> bool {
        match (operator, ordering) {
            (BinaryOperator::Less, Some(ordering)) => ordering == Ordering::Less,
            (BinaryOperator::LessEqual, Some(ordering)) => ordering != Ordering::Greater,
            (BinaryOperator::Greater, Some(ordering)) => ordering == Ordering::Greater,
            (BinaryOperator::GreaterEqual, Some(ordering)) => ordering != Ordering::Less,
            _ => false,
        }
    }

    fn int_op(
        operator: &BinaryOperator,
        a: i64,
        b: i64,
        line: usize,
        column: usize,
    ) -> PlustResult<Value> {
        match operator {
            BinaryOperator::Div | BinaryOperator::Mod if b == 0 => {
                Err(RuntimeError::new("Division by zero", line, column))
            }
            BinaryOperator::Add => a.checked_add(b).map(Value::Int).ok_or_else(|| {
                RuntimeError::new(format!("Integer overflow: {} + {}", a, b), line, column)
            }),
            BinaryOperator::Sub => a.checked_sub(b).map(Value::Int).ok_or_else(|| {
                RuntimeError::new(format!("Integer overflow: {} - {}", a, b), line, column)
            }),
            BinaryOperator::Mul => a.checked_mul(b).map(Value::Int).ok_or_else(|| {
                RuntimeError::new(format!("Integer overflow: {} * {}", a, b), line, column)
            }),
            BinaryOperator::Div => Ok(Value::Float(a as f64 / b as f64)),
            BinaryOperator::Mod => a.checked_rem(b).map(Value::Int).ok_or_else(|| {
                RuntimeError::new(format!("Integer overflow: {} % {}", a, b), line, column)
            }),
            BinaryOperator::Less => Ok(Value::Boolean(a < b)),
            BinaryOperator::LessEqual => Ok(Value::Boolean(a <= b)),
            BinaryOperator::Greater => Ok(Value::Boolean(a > b)),
            BinaryOperator::GreaterEqual => Ok(Value::Boolean(a >= b)),
            _ => unreachable!("Equal/NotEqual gérés dans binary"),
        }
    }

    fn float_op(
        operator: &BinaryOperator,
        a: f64,
        b: f64,
        line: usize,
        column: usize,
    ) -> PlustResult<Value> {
        match operator {
            BinaryOperator::Div | BinaryOperator::Mod if b == 0.0 => {
                Err(RuntimeError::new("Division by zero", line, column))
            }
            BinaryOperator::Add => finite_float(a + b, line, column),
            BinaryOperator::Sub => finite_float(a - b, line, column),
            BinaryOperator::Mul => finite_float(a * b, line, column),
            BinaryOperator::Div => finite_float(a / b, line, column),
            BinaryOperator::Mod => finite_float(a % b, line, column),
            BinaryOperator::LessEqual => Ok(Value::Boolean(a <= b)),
            BinaryOperator::Less => Ok(Value::Boolean(a < b)),
            BinaryOperator::GreaterEqual => Ok(Value::Boolean(a >= b)),
            BinaryOperator::Greater => Ok(Value::Boolean(a > b)),
            _ => unreachable!("Equal/NotEqual gérés dans binary"),
        }
    }

    pub(super) fn unary(
        operator: &UnaryOperator,
        right: Value,
        line: usize,
        column: usize,
    ) -> PlustResult<Value> {
        match (operator, right) {
            (UnaryOperator::Negate, Value::Int(n)) => {
                n.checked_neg().map(Value::Int).ok_or_else(|| {
                    RuntimeError::new(format!("Integer overflow: -{}", n), line, column)
                })
            }
            (UnaryOperator::Negate, Value::Float(n)) => Ok(Value::Float(-n)),
            (UnaryOperator::Not, Value::Boolean(b)) => Ok(Value::Boolean(!b)),
            (_, valeur) => Err(RuntimeError::new(
                format!("Invalid unary operator, got {}", valeur.type_name()),
                line,
                column,
            )),
        }
    }
}

// Un `Float` non fini (débordement vers ±infini) rendrait `Eq` incohérent (`x == x` faux) : le
// résultat est refusé à la position de l'opération, comme un dépassement d'entier.
fn finite_float(value: f64, line: usize, column: usize) -> PlustResult<Value> {
    if value.is_finite() {
        Ok(Value::Float(value))
    } else {
        Err(RuntimeError::new(
            "Float overflow: the result is not a finite number",
            line,
            column,
        ))
    }
}
