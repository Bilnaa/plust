use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Write};
use std::rc::Rc;

use crate::ast::Module;
use crate::{
    ast::{
        BinaryOperator, Expression, ExpressionKind, FunctionDeclaration, LiteralValue,
        LogicalOperator, MatchCase, MatchPattern, Program, Statement, StatementKind, UnaryOperator,
    },
    error::{PlustResult, RuntimeError, StackFrame},
    game::GameState,
    runtime::{
        builtins::{self, BuiltinOutcome, Rng},
        environment::{Environment, SavedScopes},
        value::Value,
    },
};

// Plafond de récursion pour prévenir un débordement de la pile Rust.
const MAX_CALL_DEPTH: usize = 256;

// Interruption interne d'évaluation : soit une erreur fatale boxée (8 octets pour garder les
// frames Rust légères en debug jusqu'à `MAX_CALL_DEPTH`), soit un signal moteur (`Game.error`,
// `Game.win`, `Game.draw`) qui court-circuite la phase sans empiler de frame d'erreur.
enum EvalInterrupt {
    Error(Box<RuntimeError>),
    Signal,
}

type EvalResult<T> = Result<T, EvalInterrupt>;

// Résultat de l'exécution d'une instruction : soit le flux continue, soit un `return`
// interrompt la fonction en cours (ou la phase `input` côté moteur #15), soit un signal
// moteur interrompt immédiatement la phase courante.
#[derive(Debug, PartialEq, Clone)]
pub enum Flow {
    Normal,
    Return(Option<Value>),
    Signal,
}

// Résultat d'un motif de `match` : pas de correspondance, correspondance sans liaison,
// ou correspondance avec la variable liée (`case nom`).
enum MatchOutcome {
    NoMatch,
    Matched,
    Bound(String, Value),
}

pub struct Interpreter {
    env: Environment,
    // Registre global des fonctions du fichier (pas de closures en Plust).
    // Rc évite d'emprunter `self` pendant l'exécution récursive sans recloner l'AST.
    functions: HashMap<String, Rc<FunctionDeclaration>>,

    modules: HashSet<String>,
    // Fichier source de chaque module chargé, et du fichier principal (pour les erreurs).
    module_files: HashMap<String, String>,
    visible_modules: HashMap<Option<String>, HashSet<String>>,
    main_file: Option<String>,
    // Nom de la fonction ou phase en cours d'exécution (`None` au top-level → "<main>").
    current_function: Option<String>,
    call_depth: usize,
    // État de partie partagé avec le moteur (`Game.*` lit/modifie cet état).
    game: Option<Rc<RefCell<GameState>>>,
    // Position source du dernier signal moteur levé (ex. pour situer un `Game.error` interdit dans `setup`).
    last_signal_pos: Option<(usize, usize)>,
    rng: Rng,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            env: Environment::new(),
            functions: HashMap::new(),
            modules: HashSet::new(),
            module_files: HashMap::new(),
            visible_modules: HashMap::new(),
            main_file: None,
            current_function: None,
            call_depth: 0,
            game: None,
            last_signal_pos: None,
            rng: Rng::from_system_time(),
        }
    }

    // Construit un interpréteur en enregistrant toutes les fonctions déclarées dans le programme.
    // Deux fonctions homonymes sont refusées : l'appel resterait ambigu sinon.
    pub fn from_program(program: &Program) -> PlustResult<Self> {
        let mut interpreter = Self::new();
        for decl in &program.functions {
            if interpreter.functions.contains_key(&decl.name) {
                return Err(RuntimeError::new(
                    format!("Function '{}' declared multiple times", decl.name),
                    decl.line,
                    decl.column,
                ));
            }
            // Clone dérivé sur l'AST : `program.game` reste intact pour le moteur #15.
            interpreter.define_function(decl.clone());
        }
        interpreter
            .visible_modules
            .insert(None, Self::imported_names(&program.imports));
        Ok(interpreter)
    }

    fn imported_names(imports: &[crate::ast::Import]) -> HashSet<String> {
        imports
            .iter()
            .filter_map(|import| crate::modules::module_name(&import.path))
            .collect()
    }

    // Attache un `GameState` partagé pour activer `Game.current`, `Game.players`, `Game.win`, etc.
    pub fn attach_game(&mut self, game: Rc<RefCell<GameState>>) {
        self.game = Some(game);
    }

    // Consomme la position source du dernier signal moteur levé pendant l'exécution d'une phase.
    pub fn take_last_signal_pos(&mut self) -> Option<(usize, usize)> {
        self.last_signal_pos.take()
    }

    // Noms proposés à la complétion du REPL : variables globales, fonctions déclarées et
    // built-ins. Les variables locales ne sont pas visibles hors de leur appel.
    pub fn completion_names(&self) -> Vec<String> {
        let mut names = self.env.global_names();
        names.extend(self.functions.keys().cloned());
        names.extend(builtins::GLOBALS.iter().map(|name| name.to_string()));
        names.sort();
        names.dedup();
        names
    }

    pub fn set_main_file(&mut self, file: &str) {
        self.main_file = Some(file.to_string());
    }

    pub fn register_module(&mut self, name: &str, module: &Module, file: &str) -> PlustResult<()> {
        self.modules.insert(name.to_string());
        self.module_files.insert(name.to_string(), file.to_string());
        self.visible_modules.insert(
            Some(name.to_string()),
            Self::imported_names(&module.imports),
        );
        for decl in &module.functions {
            let qualified = format!("{name}.{}", decl.name);
            if self.functions.contains_key(&qualified) {
                return Err(RuntimeError::new(
                    format!("Function '{qualified}' declared multiple times"),
                    decl.line,
                    decl.column,
                )
                .with_file(file));
            }
            let mut decl = decl.clone();
            decl.name = qualified;
            self.define_function(decl);
        }

        Ok(())
    }

    // Enregistre une fonction utilisateur dans le registre global (la clé est son nom).
    pub fn define_function(&mut self, decl: FunctionDeclaration) {
        let name = decl.name.clone();
        self.functions.insert(name, Rc::new(decl));
    }

    pub fn evaluate(&mut self, expr: &Expression) -> PlustResult<Value> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        self.evaluate_with_io(expr, &mut stdin.lock(), &mut stdout.lock())
    }

    // Évalue une expression isolée (hors `GameEngine`). Si l'expression déclenche un signal
    // moteur (`Game.error`, `Game.win`, `Game.draw`), la méthode renvoie `Ok(Value::Null)` et
    // laisse le signal en attente dans `GameState` (à consommer par l'appelant via `take_signal`).
    pub fn evaluate_with_io(
        &mut self,
        expr: &Expression,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> PlustResult<Value> {
        // L'API publique renvoie RuntimeError non boxée : le Box est un détail interne
        // pour garder des frames Rust légères en debug (voir EvalInterrupt).
        match self.eval(expr, input, output) {
            Ok(value) => Ok(value),
            Err(EvalInterrupt::Signal) => Ok(Value::Null),
            Err(EvalInterrupt::Error(err)) => Err(*err),
        }
    }

    pub fn execute(&mut self, stmt: &Statement) -> PlustResult<Flow> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        self.execute_with_io(stmt, &mut stdin.lock(), &mut stdout.lock())
    }

    pub fn execute_with_io(
        &mut self,
        stmt: &Statement,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> PlustResult<Flow> {
        Self::finish_flow(self.exec(stmt, input, output))
    }

    // Exécute une suite d'instructions directement dans le scope global (sans `push_scope`) :
    // les `var` déclarées ici deviennent globales, tandis que les blocs internes continuent
    // d'ouvrir leur propre scope local.
    pub fn execute_in_global(&mut self, statements: &[Statement]) -> PlustResult<Flow> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        self.execute_in_global_with_io(None, statements, &mut stdin.lock(), &mut stdout.lock())
    }

    pub fn execute_in_global_with_io(
        &mut self,
        frame_name: Option<&str>,
        statements: &[Statement],
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> PlustResult<Flow> {
        self.last_signal_pos = None;
        let previous = frame_name.map(|name| self.current_function.replace(name.to_string()));
        let result = self.exec_statements(statements, input, output);
        if let Some(prev) = previous {
            self.current_function = prev;
        }
        Self::finish_flow(result)
    }

    // Exécute une phase du moteur dans un scope local frais (avec un paramètre optionnel),
    // toujours refermé même en cas de `return`, de signal moteur ou d'erreur.
    pub fn execute_phase_with_io(
        &mut self,
        phase_name: &str,
        parameter: Option<(&str, Value)>,
        statements: &[Statement],
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> PlustResult<Flow> {
        self.last_signal_pos = None;
        self.env.push_scope();
        if let Some((name, value)) = parameter {
            self.env.define(name.to_string(), value);
        }
        let previous = self.current_function.replace(phase_name.to_string());
        let result = self.exec_statements(statements, input, output);
        self.current_function = previous;
        self.env.pop_scope();
        Self::finish_flow(result)
    }

    fn finish_flow(result: EvalResult<Flow>) -> PlustResult<Flow> {
        match result {
            Ok(flow) => Ok(flow),
            Err(EvalInterrupt::Signal) => Ok(Flow::Signal),
            Err(EvalInterrupt::Error(err)) => Err(*err),
        }
    }

    fn runtime_err(err: RuntimeError) -> EvalInterrupt {
        EvalInterrupt::Error(Box::new(err))
    }

    // Dispatch léger : les branches non critiques sont isolées en
    // `#[cfg_attr(debug_assertions, inline(never))]` pour limiter la taille de frame
    // en debug jusqu'à `MAX_CALL_DEPTH` (inlining autorisé en release).
    fn eval(
        &mut self,
        expr: &Expression,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        match &expr.kind {
            ExpressionKind::Literal { value } => Ok(Self::convert(value)),
            ExpressionKind::Variable { name } => self.env_get(name, expr.line, expr.column),
            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.eval(left, input, output)?;
                let right = self.eval(right, input, output)?;
                Self::apply_binary(operator, left, right, expr.line, expr.column)
            }
            ExpressionKind::Unary { operator, right } => {
                self.eval_unary(operator, right, (expr.line, expr.column), input, output)
            }
            ExpressionKind::Logical {
                left,
                operator,
                right,
            } => self.eval_logical(
                left,
                operator,
                right,
                (expr.line, expr.column),
                input,
                output,
            ),
            ExpressionKind::VariableAssignment { name, value } => {
                self.eval_assignment(name, value, (expr.line, expr.column), input, output)
            }
            ExpressionKind::Array { values } => self.eval_array(values, input, output),
            ExpressionKind::PropertyGet { object, name } => {
                self.eval_property_get(object, name, (expr.line, expr.column), input, output)
            }
            ExpressionKind::PropertySet {
                object,
                name,
                value,
            } => {
                self.eval_property_set(object, name, value, (expr.line, expr.column), input, output)
            }
            ExpressionKind::FunctionCall { callee, arguments } => {
                self.call_function(callee, arguments, (expr.line, expr.column), input, output)
            }
            ExpressionKind::Match { subject, cases } => {
                self.eval_match(subject, cases, (expr.line, expr.column), input, output)
            }
        }
    }

    fn env_get(&self, name: &str, line: usize, column: usize) -> EvalResult<Value> {
        self.env.get(name, line, column).map_err(Self::runtime_err)
    }

    fn apply_binary(
        operator: &BinaryOperator,
        left: Value,
        right: Value,
        line: usize,
        column: usize,
    ) -> EvalResult<Value> {
        Self::binary(operator, left, right, line, column).map_err(Self::runtime_err)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_unary(
        &mut self,
        operator: &UnaryOperator,
        right: &Expression,
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        let right = self.eval(right, input, output)?;
        Self::unary(operator, right, pos.0, pos.1).map_err(Self::runtime_err)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_assignment(
        &mut self,
        name: &str,
        value: &Expression,
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        let valeur = self.eval(value, input, output)?;
        self.env
            .assign(name, valeur.clone(), pos.0, pos.1)
            .map_err(Self::runtime_err)?;
        Ok(valeur)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_property_get(
        &mut self,
        object: &Expression,
        name: &str,
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        if Self::is_game_class(object) {
            return builtins::get_game_property(name, self.game.as_ref(), pos.0, pos.1)
                .map_err(Self::runtime_err);
        }
        let target = self.eval(object, input, output)?;
        builtins::get_property(target, name, pos.0, pos.1).map_err(Self::runtime_err)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_property_set(
        &mut self,
        object: &Expression,
        name: &str,
        value: &Expression,
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        if Self::is_game_class(object) {
            return Err(Self::runtime_err(RuntimeError::new(
                format!("Property '{name}' on Game is read-only"),
                pos.0,
                pos.1,
            )));
        }
        let target = self.eval(object, input, output)?;
        let valeur = self.eval(value, input, output)?;
        builtins::set_property(target, name, valeur, pos.0, pos.1).map_err(Self::runtime_err)
    }

    fn is_game_class(expr: &Expression) -> bool {
        matches!(&expr.kind, ExpressionKind::Variable { name } if name == "Game")
    }

    fn check_cond(valeur: &Value, line: usize, column: usize) -> EvalResult<bool> {
        valeur
            .check_condition(line, column)
            .map_err(Self::runtime_err)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_logical(
        &mut self,
        left: &Expression,
        operator: &LogicalOperator,
        right: &Expression,
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        let left = self.eval(left, input, output)?;
        match (operator, left) {
            (LogicalOperator::And, Value::Boolean(false)) => Ok(Value::Boolean(false)),
            (LogicalOperator::Or, Value::Boolean(true)) => Ok(Value::Boolean(true)),
            (_, Value::Boolean(_)) => match self.eval(right, input, output)? {
                Value::Boolean(b) => Ok(Value::Boolean(b)),
                autre => Err(Self::runtime_err(RuntimeError::new(
                    format!("and/or expects a Boolean, got {}", autre.type_name()),
                    right.line,
                    right.column,
                ))),
            },
            (_, autre) => Err(Self::runtime_err(RuntimeError::new(
                format!("and/or expects a Boolean, got {}", autre.type_name()),
                pos.0,
                pos.1,
            ))),
        }
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_match(
        &mut self,
        subject: &Expression,
        cases: &[MatchCase],
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        let value = self.eval(subject, input, output)?;

        // Première branche dont le motif et la garde acceptent la valeur.
        for case in cases {
            let binding = match Self::match_pattern(&case.pattern, &value) {
                MatchOutcome::NoMatch => continue,
                MatchOutcome::Matched => None,
                MatchOutcome::Bound(name, bound) => Some((name, bound)),
            };

            // La liaison et le résultat vivent dans un scope propre : `case c` ne fuit pas
            // dans le scope englobant et ne peut pas écraser une variable homonyme.
            self.env.push_scope();
            if let Some((name, bound)) = binding {
                self.env.define(name, bound);
            }

            if let Some(guard) = &case.guard {
                match self.eval_condition(guard, input, output) {
                    Ok(true) => {}
                    Ok(false) => {
                        self.env.pop_scope();
                        continue;
                    }
                    Err(erreur) => {
                        self.env.pop_scope();
                        return Err(erreur);
                    }
                }
            }

            let result = self.eval(&case.result, input, output);
            self.env.pop_scope();
            return result;
        }

        Err(Self::runtime_err(RuntimeError::new(
            format!(
                "No match case matched {}",
                Self::display_match_subject(&value)
            ),
            pos.0,
            pos.1,
        )))
    }

    // Les chaînes sont quotées dans le message : `"null"` (String) ne doit pas se confondre
    // avec `null` (Null), et `"1"` avec `1`.
    fn display_match_subject(value: &Value) -> String {
        match value {
            Value::String(text) => format!("\"{text}\""),
            other => other.display(),
        }
    }

    // `MatchOutcome::NoMatch` : le motif ne correspond pas. Un motif `_` correspond toujours.
    fn match_pattern(pattern: &MatchPattern, value: &Value) -> MatchOutcome {
        match pattern {
            MatchPattern::Literal { value: literal } => {
                if Self::convert(literal) == *value {
                    MatchOutcome::Matched
                } else {
                    MatchOutcome::NoMatch
                }
            }
            MatchPattern::Default => MatchOutcome::Matched,
            MatchPattern::Binding { name } => MatchOutcome::Bound(name.clone(), value.clone()),
            // Une alternative suffit ; seule la branche qui correspond lie une variable.
            MatchPattern::Or { values } => values
                .iter()
                .find_map(
                    |alternative| match Self::match_pattern(alternative, value) {
                        MatchOutcome::NoMatch => None,
                        outcome => Some(outcome),
                    },
                )
                .unwrap_or(MatchOutcome::NoMatch),
        }
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn eval_array(
        &mut self,
        values: &[Expression],
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        // Chaque élément est évalué de gauche à droite.
        let mut elements = Vec::with_capacity(values.len());
        for item in values {
            elements.push(self.eval(item, input, output)?);
        }
        Ok(Value::Array(elements))
    }

    fn eval_arguments(
        &mut self,
        arguments: &[Expression],
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Vec<Value>> {
        let mut evaluated = Vec::with_capacity(arguments.len());
        for arg in arguments {
            evaluated.push(self.eval(arg, input, output)?);
        }
        Ok(evaluated)
    }

    fn check_arity(
        label: &str,
        expected: usize,
        got: usize,
        pos: (usize, usize),
    ) -> EvalResult<()> {
        if got != expected {
            return Err(Self::runtime_err(RuntimeError::new(
                format!("{label} expects {expected} argument(s), got {got}"),
                pos.0,
                pos.1,
            )));
        }
        Ok(())
    }

    // Évalue les arguments de gauche à droite dans le scope de l'appelant, puis ouvre
    // le scope isolé de la fonction et y définit ses paramètres.
    #[cfg_attr(debug_assertions, inline(never))]
    fn prepare_call(
        &mut self,
        name: &str,
        func: &FunctionDeclaration,
        arguments: &[Expression],
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<(SavedScopes, Option<String>)> {
        let evaluated_args = self.eval_arguments(arguments, input, output)?;

        let saved_scopes = self.env.enter_function();
        let previous_function = self.current_function.replace(name.to_string());
        self.call_depth += 1;

        for (param, value) in func.parameters.iter().zip(evaluated_args) {
            self.env.define(param.clone(), value);
        }
        Ok((saved_scopes, previous_function))
    }

    // Restaure toujours le contexte de l'appelant et attache sa stack frame en cas d'erreur.
    #[cfg_attr(debug_assertions, inline(never))]
    fn finish_call(
        &mut self,
        saved_scopes: SavedScopes,
        previous_function: Option<String>,
        resultat: EvalResult<Flow>,
        pos: (usize, usize),
    ) -> EvalResult<Value> {
        self.call_depth -= 1;
        let finished = std::mem::replace(&mut self.current_function, previous_function);
        self.env.exit_function(saved_scopes);

        match resultat {
            Ok(Flow::Return(Some(valeur))) => Ok(valeur),
            Ok(Flow::Return(None)) | Ok(Flow::Normal) => Ok(Value::Null),
            // En interne, tout signal moteur remonte via `Err(EvalInterrupt::Signal)` ;
            // `Flow::Signal` n'est produit qu'à la frontière publique par `finish_flow`.
            Ok(Flow::Signal) => {
                unreachable!("internal execution propagates signals via EvalInterrupt::Signal")
            }
            Err(EvalInterrupt::Signal) => Err(EvalInterrupt::Signal),
            Err(EvalInterrupt::Error(mut err)) => {
                if err.file.is_none() {
                    err.file = self.file_of(finished.as_deref());
                }
                let caller = self.current_function.as_deref().unwrap_or("<main>");
                let mut frame = StackFrame::new(caller, pos.0, pos.1);
                if let Some(file) = self.file_of(self.current_function.as_deref()) {
                    frame = frame.with_file(file);
                }
                err.push_frame(frame);
                Err(EvalInterrupt::Error(err))
            }
        }
    }

    // Résout une fonction utilisateur, vérifie l'arité et le plafond de récursion (isolé
    // pour garder la frame récursive de `call_function` légère en debug).
    #[cfg_attr(debug_assertions, inline(never))]
    fn resolve_user_function(
        &self,
        name: &str,
        arg_count: usize,
        pos: (usize, usize),
    ) -> EvalResult<Rc<FunctionDeclaration>> {
        let func = self
            .functions
            .get(name)
            .map(Rc::clone)
            .expect("caller checked self.functions.contains_key");

        Self::check_arity(
            &format!("Function '{name}'"),
            func.parameters.len(),
            arg_count,
            pos,
        )?;

        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(Self::runtime_err(RuntimeError::new(
                format!("Maximum call depth exceeded ({})", MAX_CALL_DEPTH),
                pos.0,
                pos.1,
            )));
        }

        Ok(func)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn call_global_builtin(
        &mut self,
        name: &str,
        arguments: &[Expression],
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        let expected = builtins::global_arity(name).ok_or_else(|| {
            Self::runtime_err(RuntimeError::new(
                format!("Unknown function '{name}'"),
                pos.0,
                pos.1,
            ))
        })?;
        Self::check_arity(
            &format!("Function '{name}'"),
            expected,
            arguments.len(),
            pos,
        )?;
        let args = self.eval_arguments(arguments, input, output)?;
        builtins::call_global(name, args, &mut self.rng, output, pos.0, pos.1)
            .map_err(Self::runtime_err)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn call_property_method(
        &mut self,
        object: &Expression,
        name: &str,
        arguments: &[Expression],
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        if Self::is_game_class(object) {
            let expected = builtins::game_method_arity(name).ok_or_else(|| {
                Self::runtime_err(RuntimeError::new(
                    format!("Unknown method '{name}' on Game"),
                    pos.0,
                    pos.1,
                ))
            })?;
            Self::check_arity(&format!("Game.{name}"), expected, arguments.len(), pos)?;
            let args = self.eval_arguments(arguments, input, output)?;
            match builtins::call_game_method(name, args, self.game.as_ref(), pos.0, pos.1)
                .map_err(Self::runtime_err)?
            {
                BuiltinOutcome::Value(v) => Ok(v),
                BuiltinOutcome::Signal => {
                    self.last_signal_pos = Some(pos);
                    Err(EvalInterrupt::Signal)
                }
            }
        } else {
            let receiver = self.eval(object, input, output)?;
            let expected = builtins::method_arity(&receiver, name).ok_or_else(|| {
                Self::runtime_err(RuntimeError::new(
                    format!("Unknown method '{name}' on {}", receiver.type_name()),
                    pos.0,
                    pos.1,
                ))
            })?;
            Self::check_arity(
                &format!("{}.{name}", receiver.type_name()),
                expected,
                arguments.len(),
                pos,
            )?;
            let args = self.eval_arguments(arguments, input, output)?;
            builtins::call_method(receiver, name, args, input, output, pos.0, pos.1)
                .map_err(Self::runtime_err)
        }
    }

    #[cold]
    #[cfg_attr(debug_assertions, inline(never))]
    fn invalid_callee(pos: (usize, usize)) -> EvalResult<Value> {
        Err(Self::runtime_err(RuntimeError::new(
            "Only named function and method calls are supported",
            pos.0,
            pos.1,
        )))
    }

    fn file_of(&self, function: Option<&str>) -> Option<String> {
        match function.and_then(|f| f.split_once('.')) {
            Some((module, _)) => self.module_files.get(module).cloned(),
            None => self.main_file.clone(),
        }
    }

    fn current_module(&self) -> Option<String> {
        self.current_function
            .as_deref()
            .and_then(|function| function.split_once('.'))
            .map(|(module, _)| module.to_string())
    }

    fn call_user_function(
        &mut self,
        name: &str,
        arguments: &[Expression],
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        let func = self.resolve_user_function(name, arguments.len(), pos)?;
        let (saved_scopes, previous_function) =
            self.prepare_call(name, &func, arguments, input, output)?;
        // Aucun retour anticipé entre `prepare_call` et `finish_call`.
        let resultat = self.exec_statements(&func.body, input, output);
        self.finish_call(saved_scopes, previous_function, resultat, pos)
    }

    // Dispatch un appel : fonction utilisateur, built-in globale, méthode `Game.*` ou méthode objet.
    // Garde une frame minimale sur le chemin récursif des fonctions utilisateur.
    #[cfg_attr(debug_assertions, inline(never))]
    fn call_function(
        &mut self,
        callee: &Expression,
        arguments: &[Expression],
        pos: (usize, usize),
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Value> {
        match &callee.kind {
            ExpressionKind::Variable { name } => {
                let target = match self.current_module() {
                    Some(module) => {
                        let qualified = format!("{module}.{name}");
                        self.functions.contains_key(&qualified).then_some(qualified)
                    }
                    None => self.functions.contains_key(name).then(|| name.clone()),
                };
                match target {
                    Some(target) => self.call_user_function(&target, arguments, pos, input, output),
                    None => self.call_global_builtin(name, arguments, pos, input, output),
                }
            }
            ExpressionKind::PropertyGet { object, name } => {
                if let ExpressionKind::Variable { name: module } = &object.kind
                    && self.modules.contains(module)
                    && !self.env.contains(module)
                {
                    let allowed = self
                        .visible_modules
                        .get(&self.current_module())
                        .is_some_and(|names| names.contains(module));
                    if !allowed {
                        return Err(Self::runtime_err(RuntimeError::new(
                            format!("Module '{module}' is not imported in this file"),
                            pos.0,
                            pos.1,
                        )));
                    }
                    let qualified = format!("{module}.{name}");
                    if !self.functions.contains_key(&qualified) {
                        return Err(Self::runtime_err(RuntimeError::new(
                            format!("Module '{module}' has no function '{name}'"),
                            pos.0,
                            pos.1,
                        )));
                    }
                    return self.call_user_function(&qualified, arguments, pos, input, output);
                }
                self.call_property_method(object, name, arguments, pos, input, output)
            }
            _ => Self::invalid_callee(pos),
        }
    }

    fn exec(
        &mut self,
        stmt: &Statement,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Flow> {
        match &stmt.kind {
            StatementKind::Expression { expression } => {
                self.eval(expression, input, output)?;
                Ok(Flow::Normal)
            }
            StatementKind::Var { name, initializer } => {
                self.exec_var(name, initializer.as_ref(), input, output)
            }
            StatementKind::Block { statements } => {
                self.env.push_scope();
                let resultat = self.exec_statements(statements, input, output);
                self.env.pop_scope();
                resultat
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                if self.eval_condition(condition, input, output)? {
                    self.exec(then_branch, input, output)
                } else {
                    match else_branch {
                        Some(branche) => self.exec(branche, input, output),
                        None => Ok(Flow::Normal),
                    }
                }
            }
            StatementKind::While { condition, body } => {
                self.exec_while(condition, body, input, output)
            }
            StatementKind::For {
                variable,
                iterable,
                body,
            } => self.exec_for(variable, iterable, body, input, output),
            StatementKind::Return { value } => match value {
                Some(expr) => Ok(Flow::Return(Some(self.eval(expr, input, output)?))),
                None => Ok(Flow::Return(None)),
            },
        }
    }

    fn eval_condition(
        &mut self,
        condition: &Expression,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<bool> {
        let valeur = self.eval(condition, input, output)?;
        Self::check_cond(&valeur, condition.line, condition.column)
    }

    fn exec_var(
        &mut self,
        name: &str,
        initializer: Option<&Expression>,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Flow> {
        let valeur = match initializer {
            Some(e) => self.eval(e, input, output)?,
            None => Value::Null,
        };
        self.env.define(name.to_string(), valeur);
        Ok(Flow::Normal)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn exec_while(
        &mut self,
        condition: &Expression,
        body: &Statement,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Flow> {
        while self.eval_condition(condition, input, output)? {
            match self.exec(body, input, output) {
                Ok(Flow::Normal) => {}
                other => return other,
            }
        }
        Ok(Flow::Normal)
    }

    #[cfg_attr(debug_assertions, inline(never))]
    fn exec_for(
        &mut self,
        variable: &str,
        iterable: &Expression,
        body: &Statement,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Flow> {
        let elements = match self.eval(iterable, input, output)? {
            Value::Array(items) => items,
            autre => {
                return Err(Self::runtime_err(RuntimeError::new(
                    format!("for expects an Array, got {}", autre.type_name()),
                    iterable.line,
                    iterable.column,
                )));
            }
        };

        for element in elements {
            self.env.push_scope();
            self.env.define(variable.to_string(), element);
            let resultat = self.exec(body, input, output);
            // Scope toujours refermé, même sur `return`, signal ou erreur.
            self.env.pop_scope();
            match resultat {
                Ok(Flow::Normal) => {}
                other => return other,
            }
        }
        Ok(Flow::Normal)
    }

    // Exécute une suite d'instructions en court-circuitant dès qu'un `return` ou un signal survient.
    fn exec_statements(
        &mut self,
        statements: &[Statement],
        input: &mut dyn BufRead,
        output: &mut dyn Write,
    ) -> EvalResult<Flow> {
        for stmt in statements {
            match self.exec(stmt, input, output) {
                Ok(Flow::Normal) => {}
                other => return other,
            }
        }
        Ok(Flow::Normal)
    }

    pub fn convert(literal: &LiteralValue) -> Value {
        match literal {
            LiteralValue::Int(n) => Value::Int(*n),
            LiteralValue::Float(x) => Value::Float(*x),
            LiteralValue::String(s) => Value::String(s.clone()),
            LiteralValue::Boolean(b) => Value::Boolean(*b),
            LiteralValue::Null => Value::Null,
        }
    }
}

mod operators;

#[cfg(test)]
mod tests;
