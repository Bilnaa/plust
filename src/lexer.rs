use crate::token::{Token, TokenKind, keyword};

#[derive(Debug)]
pub struct LexerError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

pub struct Lexer {
    source: Vec<char>, // text cut in characters
    start: usize,      // index of 1st character of current token
    current: usize,    // index of next character
    line: usize,       // start at 1
    column: usize,     // start at 1
    start_column: usize,
    start_line: usize, // line of 1st character of current token (multiline strings)
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(source: &str) -> Lexer {
        Lexer {
            source: source.chars().collect(),
            start: 0,
            current: 0,
            line: 1,
            column: 1,
            start_column: 1,
            start_line: 1,
            tokens: vec![],
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn advance(&mut self) -> char {
        self.current += 1;
        self.column += 1;
        self.source[self.current - 1]
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            return '\0';
        }
        self.source[self.current]
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            return '\0';
        }
        self.source[self.current + 1]
    }

    fn matches(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }
        if self.source[self.current] != expected {
            return false;
        }
        self.current += 1;
        self.column += 1;
        true
    }

    fn new_line(&mut self) {
        self.line += 1;
        self.column = 1;
    }

    fn add_token(&mut self, kind: TokenKind) {
        let text = &self.source[self.start..self.current];
        self.add_token_with_lexeme(kind, text.iter().collect())
    }

    fn add_token_with_lexeme(&mut self, kind: TokenKind, lexeme: String) {
        self.tokens.push(Token {
            kind,
            lexeme,
            line: self.start_line,
            column: self.start_column,
        })
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, LexerError> {
        while !self.is_at_end() {
            self.start = self.current;
            self.start_column = self.column;
            self.start_line = self.line;
            self.scan_token()?; // operator ? return Err if error
        }
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            lexeme: "".to_string(),
            line: self.line,
            column: self.column,
        });
        Ok(self.tokens)
    }

    fn scan_token(&mut self) -> Result<(), LexerError> {
        let c = self.advance();
        match c {
            // Single-character tokens
            '(' => self.add_token(TokenKind::LeftParen),
            ')' => self.add_token(TokenKind::RightParen),
            '{' => self.add_token(TokenKind::LeftBrace),
            '}' => self.add_token(TokenKind::RightBrace),
            '[' => self.add_token(TokenKind::LeftBracket),
            ']' => self.add_token(TokenKind::RightBracket),
            ',' => self.add_token(TokenKind::Comma),
            '.' => self.add_token(TokenKind::Dot),
            ';' => self.add_token(TokenKind::Semicolon),
            '%' => self.add_token(TokenKind::Percent),
            '|' => self.add_token(TokenKind::Pipe),
            '+' => self.add_token(TokenKind::Plus),
            '-' => self.add_token(TokenKind::Minus),
            '*' => self.add_token(TokenKind::Star),
            '/' => {
                if self.matches('/') {
                    // Stop on '\r' too: with lone '\r' line endings (classic Mac),
                    // the comment would otherwise swallow the rest of the file.
                    while self.peek() != '\n' && self.peek() != '\r' && !self.is_at_end() {
                        self.advance();
                    }
                } else {
                    self.add_token(TokenKind::Slash)
                }
            }

            // Ignore whitespaces
            ' ' | '\t' => {}
            '\n' => self.new_line(),
            // "\r\n" counts once (on its '\n'); a lone '\r' is a line ending.
            '\r' if self.peek() != '\n' => self.new_line(),
            '\r' => {}

            // One or two character tokens
            '=' => {
                let kind = if self.matches('=') {
                    TokenKind::EqualEqual
                } else if self.matches('>') {
                    TokenKind::FatArrow
                } else {
                    TokenKind::Equal
                };
                self.add_token(kind)
            }

            '<' => {
                let kind = if self.matches('=') {
                    TokenKind::LessEqual
                } else {
                    TokenKind::Less
                };
                self.add_token(kind)
            }

            '>' => {
                let kind = if self.matches('=') {
                    TokenKind::GreaterEqual
                } else {
                    TokenKind::Greater
                };
                self.add_token(kind)
            }

            '!' => {
                if self.matches('=') {
                    self.add_token(TokenKind::BangEqual)
                } else {
                    return Err(LexerError {
                        message: "Unexpected character '!'. Use 'not' for negation or '!=' for inequality.".to_string(),
                        line: self.line,
                        column: self.start_column,
                    });
                }
            }

            // Literals
            '"' => self.string()?,
            c if c.is_ascii_digit() => self.number(),
            c if c.is_alphabetic() || c == '_' => self.identifier(),

            _ => {
                return Err(LexerError {
                    message: format!("Unexpected character {c}."),
                    line: self.line,
                    column: self.start_column,
                });
            }
        }

        Ok(())
    }

    fn number(&mut self) {
        while self.peek().is_ascii_digit() {
            self.advance();
        }
        let kind = if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance();
            while self.peek().is_ascii_digit() {
                self.advance();
            }
            TokenKind::Float
        } else {
            TokenKind::Int
        };

        self.add_token(kind)
    }

    fn string(&mut self) -> Result<(), LexerError> {
        while self.peek() != '"' && !self.is_at_end() {
            let c = self.advance();
            if c == '\n' || (c == '\r' && self.peek() != '\n') {
                self.new_line();
            }
        }
        if self.is_at_end() {
            return Err(LexerError {
                message: "Unterminated string.".to_string(),
                line: self.start_line,
                column: self.start_column,
            });
        }

        self.advance(); // closing quote
        let value = &self.source[self.start + 1..self.current - 1];
        self.add_token_with_lexeme(TokenKind::String, value.iter().collect());
        Ok(())
    }

    fn identifier(&mut self) {
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            self.advance();
        }

        let text = &self.source[self.start..self.current];
        let name: String = text.iter().collect();
        let token_type = keyword(&name).unwrap_or(TokenKind::Identifier);

        self.add_token(token_type);
    }
}

#[cfg(test)]
mod tests;
