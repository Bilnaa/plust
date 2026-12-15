// Étape de parsing : transforme le texte d'un fichier .plust en arbre (AST),
// avec le parser choisi en ligne de commande (--parser=custom|generated).
// Les erreurs restent structurées (ParseError : message, ligne, colonne) :
// c'est l'appelant (main ou modules) qui choisit comment les afficher.

use crate::antlr::{self, PlustParseError};
use crate::ast::{Module, Program};
use crate::lexer::Lexer;
use crate::parser::{ParseError, ParsedFile, Parser};
use crate::token::{Token, TokenKind};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParserKind {
    Custom,
    Generated,
}

pub fn parse_kind(value: &str) -> Result<ParserKind, String> {
    match value {
        "custom" => Ok(ParserKind::Custom),
        "generated" => Ok(ParserKind::Generated),
        _ => Err(format!(
            "Unknown parser '{value}' (expected custom or generated)"
        )),
    }
}

pub fn parse_program(kind: ParserKind, source: &str) -> Result<Program, Vec<ParseError>> {
    match kind {
        ParserKind::Generated => match antlr::parse(source) {
            Ok(program) => Ok(program),
            Err(error) => Err(vec![from_antlr(error)]),
        },
        ParserKind::Custom => {
            let tokens = match tokenize(source) {
                Ok(tokens) => tokens,
                Err(error) => return Err(vec![error]),
            };
            Parser::new(tokens).parse()
        }
    }
}

pub fn parse_module(kind: ParserKind, source: &str) -> Result<Module, Vec<ParseError>> {
    match kind {
        ParserKind::Generated => match antlr::parse_module(source) {
            Ok(module) => Ok(module),
            Err(error) => Err(vec![from_antlr(error)]),
        },
        ParserKind::Custom => {
            let tokens = match tokenize(source) {
                Ok(tokens) => tokens,
                Err(error) => return Err(vec![error]),
            };
            Parser::new(tokens).parse_module()
        }
    }
}

// Chunk du REPL : toujours le parser maison, instructions et fonctions (`parse_file(false)`).
// Un bloc `game` ne se lance pas ligne par ligne : message clair plutôt que l'erreur
// générique du parser.
pub fn parse_chunk(source: &str) -> Result<ParsedFile, Vec<ParseError>> {
    let tokens = tokenize(source).map_err(|error| vec![error])?;
    if let Some(token) = tokens.iter().find(|token| token.kind == TokenKind::Game) {
        return Err(vec![ParseError {
            message: "Game declarations are not supported in the REPL; run the file instead."
                .to_string(),
            line: token.line,
            column: token.column,
        }]);
    }
    Parser::new(tokens).parse_file(false)
}

// Lexer maison : son erreur devient une ParseError, comme celles du parser.
fn tokenize(source: &str) -> Result<Vec<Token>, ParseError> {
    match Lexer::new(source).tokenize() {
        Ok(tokens) => Ok(tokens),
        Err(error) => Err(ParseError {
            message: error.message,
            line: error.line,
            column: error.column,
        }),
    }
}

// Erreur ANTLR -> ParseError : même forme quel que soit le parser.
fn from_antlr(error: PlustParseError) -> ParseError {
    ParseError {
        message: error.message,
        line: error.line,
        column: error.column,
    }
}

#[cfg(test)]
mod tests;
