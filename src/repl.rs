// REPL interactif : lit une ligne, l'évalue et garde les variables et fonctions entre les
// lignes. `main` arrive ici quand aucun fichier n'est passé en argument.
//
// Le cœur (`is_incomplete`, `eval_chunk`) ne dépend pas de rustyline : il se teste avec des
// `Cursor` en entrée/sortie. rustyline ne sert qu'en mode terminal (historique, complétion,
// coloration) ; en entrée redirigée, on lit stdin nous-mêmes avec la même détection
// d'incomplétude.

use std::borrow::Cow;
use std::io::{BufRead, IsTerminal, Write};
use std::process::ExitCode;

use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::{CmdKind, Highlighter};
use rustyline::hint::Hinter;
use rustyline::validate::{ValidationContext, ValidationResult, Validator};
use rustyline::{Config, Context, Editor, Helper};

use crate::ast::StatementKind;
use crate::lexer::Lexer;
use crate::runtime::interpreter::{Flow, Interpreter};
use crate::runtime::value::Value;
use crate::token::{KEYWORDS, TokenKind};

mod highlight;

const PROMPT: &str = "> ";

const COMMANDS: [&str; 2] = [":help", ":quit"];

const HELP: &str = "\
Commands:
  :help  show this help
  :quit  leave the REPL (Ctrl-D works too)

Each statement ends with ';' (e.g. 1 + 2;).
Variables and functions stay available between lines.
";

// Commande du REPL (hors langage), reconnue avant l'évaluation.
enum Command<'a> {
    None,
    Help,
    Quit,
    Unknown(&'a str),
}

fn command(line: &str) -> Command<'_> {
    match line {
        ":help" => Command::Help,
        ":quit" => Command::Quit,
        other if other.starts_with(':') => Command::Unknown(other),
        _ => Command::None,
    }
}

pub fn run() -> ExitCode {
    if std::io::stdin().is_terminal() {
        run_interactive()
    } else {
        run_piped()
    }
}

fn run_interactive() -> ExitCode {
    // `auto_add_history` : chaque ligne soumise entre dans l'historique, flèches haut/bas.
    let config = Config::builder().auto_add_history(true).build();
    let mut editor: Editor<ReplHelper, _> = match Editor::with_config(config) {
        Ok(editor) => editor,
        Err(error) => {
            eprintln!("Cannot start the REPL: {error}");
            return ExitCode::from(1);
        }
    };
    editor.set_helper(Some(ReplHelper { names: Vec::new() }));

    println!("Plust REPL. Type :help for help, Ctrl-D to quit.");

    let mut interpreter = Interpreter::new();
    loop {
        // Les noms changent à chaque chunk : la complétion doit voir les nouveaux.
        if let Some(helper) = editor.helper_mut() {
            helper.names = interpreter.completion_names();
        }

        let line = match editor.readline(PROMPT) {
            Ok(line) => line,
            Err(ReadlineError::Eof) => break,
            // Ctrl-C annule la ligne en cours sans quitter, comme dans les autres REPL.
            Err(ReadlineError::Interrupted) => continue,
            Err(error) => {
                eprintln!("Input error: {error}");
                break;
            }
        };

        match command(line.trim()) {
            Command::Quit => break,
            Command::Help => {
                println!("{HELP}");
                continue;
            }
            Command::Unknown(name) => {
                eprintln!("Unknown command {name}. Type :help for the list.");
                continue;
            }
            Command::None => {}
        }
        if line.trim().is_empty() {
            continue;
        }

        // Les verrous sont relâchés avant l'affichage du résultat.
        let outcome = {
            let mut input = std::io::stdin().lock();
            let mut output = std::io::stdout().lock();
            eval_chunk(&mut interpreter, &line, &mut input, &mut output)
        };
        report(
            outcome,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        );
    }

    ExitCode::SUCCESS
}

// Entrée redirigée (pipe, fichier) : on lit stdin nous-mêmes pour ne pas perdre un chunk
// incomplet à EOF, et on renvoie un code d'erreur si un chunk a échoué.
fn run_piped() -> ExitCode {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    if run_lines(&mut input, &mut out, &mut err) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

// Cœur du mode redirigé, testable avec des `Cursor` : accumule les lignes jusqu'à un chunk
// complet, l'évalue, et renvoie false si un chunk a échoué ou si l'entrée s'arrête au milieu
// d'une instruction. Les numéros de ligne des erreurs sont relatifs au chunk (voir DECISIONS).
fn run_lines(input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write) -> bool {
    let mut interpreter = Interpreter::new();
    let mut buffer = String::new();
    let mut line = String::new();
    let mut failed = false;

    loop {
        line.clear();
        match input.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                let _ = writeln!(err, "Input error: {error}");
                return false;
            }
        }

        buffer.push_str(&line);
        if is_incomplete(&buffer) {
            continue;
        }

        match command(buffer.trim()) {
            Command::Quit => {
                buffer.clear();
                break;
            }
            Command::Help => {
                let _ = writeln!(out, "{HELP}");
                buffer.clear();
                continue;
            }
            Command::Unknown(name) => {
                let _ = writeln!(err, "Unknown command {name}. Type :help for the list.");
                failed = true;
                buffer.clear();
                continue;
            }
            Command::None => {}
        }
        if buffer.trim().is_empty() {
            buffer.clear();
            continue;
        }

        let outcome = eval_chunk(&mut interpreter, &buffer, input, out);
        if !report(outcome, out, err) {
            failed = true;
        }
        buffer.clear();
    }

    // EOF au milieu d'un bloc : le buffer n'a jamais pu être évalué.
    if !buffer.trim().is_empty() {
        let _ = writeln!(err, "Unexpected end of input: incomplete statement.");
        return false;
    }
    !failed
}

// Affiche le résultat d'un chunk et renvoie false s'il a échoué, pour que le mode redirigé
// puisse sortir avec un code d'erreur.
fn report(
    outcome: Result<ChunkOutcome, Vec<String>>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> bool {
    match outcome {
        // `print(...)` ou `board.set(...)` renvoient null : pas de ligne `null` après
        // leur sortie, comme en Python.
        Ok(ChunkOutcome::Value(Value::Null)) => true,
        Ok(ChunkOutcome::Value(value)) => {
            let _ = writeln!(out, "{}", value.pretty());
            true
        }
        Ok(ChunkOutcome::Done) => true,
        Err(errors) => {
            // Une ligne de REPL ne doit pas afficher la cascade d'erreurs de la récupération
            // du parser : la première suffit pour corriger.
            if let Some(error) = errors.first() {
                let _ = writeln!(err, "{error}");
            }
            false
        }
    }
}

// Ce que le REPL affiche après un chunk : la valeur d'une expression seule, ou rien
// (déclaration de variable, instruction, déclaration de fonction).
#[derive(Debug)]
enum ChunkOutcome {
    Value(Value),
    Done,
}

// Lexe, parse puis exécute un chunk. Un chunk qui échoue n'est pas annulé : les instructions
// déjà exécutées et les fonctions déjà enregistrées du chunk restent en place (comme en
// Python), seule la suite est abandonnée.
fn eval_chunk(
    interpreter: &mut Interpreter,
    source: &str,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
) -> Result<ChunkOutcome, Vec<String>> {
    let parsed = crate::parsing::parse_chunk(source).map_err(|errors| {
        errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
    })?;

    // Les imports se résolvent par rapport à un fichier : sans fichier, on les refuse
    // plutôt que de les ignorer en silence.
    if let Some(import) = parsed.imports.first() {
        return Err(vec![format!(
            "{}:{}: Imports are not supported in the REPL.",
            import.line, import.column
        )]);
    }
    let (statements, functions) = (parsed.statements, parsed.functions);

    // Les fonctions sont enregistrées avant d'exécuter le reste du chunk (une déclaration
    // seule n'exécute rien). Redéfinir une fonction au REPL est volontairement permis.
    for function in functions {
        interpreter.define_function(function);
    }

    // Une expression seule s'affiche ; tout le reste s'exécute sans écho.
    if statements.len() == 1
        && let StatementKind::Expression { expression } = &statements[0].kind
    {
        let value = interpreter
            .evaluate_with_io(expression, input, output)
            .map_err(|error| vec![error.to_string()])?;
        return Ok(ChunkOutcome::Value(value));
    }

    let flow = interpreter
        .execute_in_global_with_io(None, &statements, input, output)
        .map_err(|error| vec![error.to_string()])?;
    // Le parser accepte `return` hors fonction et le moteur peut lever un signal de partie :
    // au REPL, les deux arrêteraient le chunk en silence. On les signale comme des erreurs.
    match flow {
        Flow::Normal => Ok(ChunkOutcome::Done),
        Flow::Return(_) => Err(vec!["Cannot return outside a function.".to_string()]),
        Flow::Signal => Err(vec![
            "Game signals (win, draw, error) are only available in a game.".to_string(),
        ]),
    }
}

// Une entrée est incomplète quand la suite manque clairement : délimiteur ouvert, mot-clé
// qui attend une suite, ou opérateur en fin de ligne. Une erreur de lexing (ex. guillemet
// non fermé) n'est pas une continuation : le chunk s'évalue et l'erreur s'affiche, comme
// dans un REPL classique.
fn is_incomplete(source: &str) -> bool {
    let tokens = match Lexer::new(source).tokenize() {
        Ok(tokens) => tokens,
        Err(_) => return false,
    };

    let mut depth: i64 = 0;
    for token in &tokens {
        match token.kind {
            TokenKind::LeftParen | TokenKind::LeftBracket | TokenKind::LeftBrace => depth += 1,
            TokenKind::RightParen | TokenKind::RightBracket | TokenKind::RightBrace => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            // Fermeture en trop : c'est une erreur de syntaxe, pas une attente.
            return false;
        }
    }
    if depth > 0 {
        return true;
    }

    // Dernier token réel : le lexer termine toujours par `Eof`.
    match tokens
        .iter()
        .rev()
        .find(|token| token.kind != TokenKind::Eof)
    {
        Some(token) => expects_more_after(&token.kind),
        None => false,
    }
}

// Tokens qui ne peuvent pas terminer une instruction : on attend la suite à la ligne
// suivante plutôt que d'afficher une erreur au premier Entrée.
fn expects_more_after(kind: &TokenKind) -> bool {
    matches!(
        kind,
        // Mots-clés qui attendent forcément une suite (`else` après `}`, `var` avant le
        // nom, `fun` avant les paramètres…).
        TokenKind::Else
            | TokenKind::Var
            | TokenKind::If
            | TokenKind::While
            | TokenKind::Fun
            | TokenKind::For
            | TokenKind::In
            | TokenKind::Case
            | TokenKind::Match
            // Opérateurs et séparateurs.
            | TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Percent
            | TokenKind::Equal
            | TokenKind::EqualEqual
            | TokenKind::BangEqual
            | TokenKind::Less
            | TokenKind::LessEqual
            | TokenKind::Greater
            | TokenKind::GreaterEqual
            | TokenKind::And
            | TokenKind::Or
            | TokenKind::Not
            | TokenKind::Comma
            | TokenKind::Dot
            | TokenKind::FatArrow
            | TokenKind::Pipe
    )
}

// Helper rustyline : une seule structure pour la complétion, la validation et la
// coloration. `names` est rafraîchi avant chaque ligne lue.
struct ReplHelper {
    names: Vec<String>,
}

impl Completer for ReplHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        // Début du mot sous le curseur : lettres, chiffres, `_` et `:` (commandes).
        let start = line[..pos]
            .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == ':')
            .len();
        let prefix = &line[start..pos];

        // Rien à proposer sur une ligne vide (Tab insérerait le premier candidat) ni après
        // un `.`, où les mots-clés n'ont pas de sens.
        if prefix.is_empty() || line[..start].ends_with('.') {
            return Ok((start, Vec::new()));
        }

        let mut names: Vec<&str> = if prefix.starts_with(':') {
            COMMANDS.to_vec()
        } else {
            self.names
                .iter()
                .map(String::as_str)
                .chain(KEYWORDS.iter().map(|(name, _)| *name))
                .collect()
        };
        names.retain(|name| name.starts_with(prefix));
        names.sort_unstable();
        names.dedup();

        let candidates = names
            .into_iter()
            .map(|name| Pair {
                display: name.to_string(),
                replacement: name.to_string(),
            })
            .collect();
        Ok((start, candidates))
    }
}

impl Hinter for ReplHelper {
    type Hint = String;
}

impl Highlighter for ReplHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        Cow::Owned(highlight::colorize(line))
    }

    // Un simple déplacement de curseur ne change pas les couleurs.
    fn highlight_char(&self, _line: &str, _pos: usize, kind: CmdKind) -> bool {
        kind != CmdKind::MoveCursor
    }
}

impl Validator for ReplHelper {
    fn validate(&self, ctx: &mut ValidationContext) -> rustyline::Result<ValidationResult> {
        // Entrée incomplète : rustyline attend la suite au lieu de soumettre la ligne.
        if is_incomplete(ctx.input()) {
            Ok(ValidationResult::Incomplete)
        } else {
            Ok(ValidationResult::Valid(None))
        }
    }
}

impl Helper for ReplHelper {}

#[cfg(test)]
mod tests;
