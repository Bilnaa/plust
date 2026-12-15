#[rustfmt::skip]
#[path = "antlr"]
mod generated {
    #![allow(
        clippy::all,
        dead_code,
        nonstandard_style,
        unused_imports,
        unused_variables,
        unused_parens,
        unused_mut,
        unreachable_patterns
    )]
    pub(super) mod plustbaselistener;
    pub(super) mod plustlexer;
    pub(super) mod plustlistener;
    pub(super) mod plustparser;
}
mod lower;

use std::cell::RefCell;
use std::rc::Rc;

use antlr4rust::InputStream;
use antlr4rust::common_token_stream::CommonTokenStream;
use antlr4rust::error_listener::ErrorListener;
use antlr4rust::errors::ANTLRError;
use antlr4rust::parser::Parser;
use antlr4rust::recognizer::Recognizer;
use antlr4rust::token_factory::TokenFactory;

use crate::ast::{Module, Program};

#[derive(Debug, PartialEq)]
pub struct PlustParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for PlustParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for PlustParseError {}

// Collecte les erreurs lexer/parser ANTLR au lieu de les afficher sur stderr
struct CollectErrors {
    errors: Rc<RefCell<Vec<PlustParseError>>>,
}

impl<'a, T: Recognizer<'a>> ErrorListener<'a, T> for CollectErrors {
    fn syntax_error(
        &self,
        _recognizer: &T,
        _offending_symbol: Option<&<T::TF as TokenFactory<'a>>::Inner>,
        line: isize,
        column: isize,
        msg: &str,
        _error: Option<&ANTLRError>,
    ) {
        self.errors.borrow_mut().push(PlustParseError {
            message: msg.to_string(),
            line: line.max(1) as usize,
            // ANTLR compte les colonnes à partir de 0
            column: (column + 1).max(1) as usize,
        });
    }
}

pub fn parse(source: &str) -> Result<Program, PlustParseError> {
    let errors = Rc::new(RefCell::new(Vec::new()));

    let input = InputStream::new(source);
    let mut lexer = generated::plustlexer::PlustLexer::new(input);
    lexer.remove_error_listeners();
    lexer.add_error_listener(Box::new(CollectErrors {
        errors: Rc::clone(&errors),
    }));

    let tokens = CommonTokenStream::new(lexer);
    let mut parser = generated::plustparser::PlustParser::new(tokens);
    parser.remove_error_listeners();
    parser.add_error_listener(Box::new(CollectErrors {
        errors: Rc::clone(&errors),
    }));

    let tree = parser.program();

    if let Some(first) = errors.borrow_mut().drain(..).next() {
        return Err(first);
    }

    match tree {
        Ok(ctx) => lower::lower_program(&ctx),
        Err(err) => Err(PlustParseError {
            message: err.to_string(),
            line: 1,
            column: 1,
        }),
    }
}

pub fn parse_module(source: &str) -> Result<Module, PlustParseError> {
    let errors = Rc::new(RefCell::new(Vec::new()));

    let input = InputStream::new(source);
    let mut lexer = generated::plustlexer::PlustLexer::new(input);
    lexer.remove_error_listeners();
    lexer.add_error_listener(Box::new(CollectErrors {
        errors: Rc::clone(&errors),
    }));

    let tokens = CommonTokenStream::new(lexer);
    let mut parser = generated::plustparser::PlustParser::new(tokens);
    parser.remove_error_listeners();
    parser.add_error_listener(Box::new(CollectErrors {
        errors: Rc::clone(&errors),
    }));

    let tree = parser.module();

    if let Some(first) = errors.borrow_mut().drain(..).next() {
        return Err(first);
    }

    match tree {
        Ok(ctx) => lower::lower_module(&ctx),
        Err(err) => Err(PlustParseError {
            message: err.to_string(),
            line: 1,
            column: 1,
        }),
    }
}

#[cfg(test)]
mod tests;
