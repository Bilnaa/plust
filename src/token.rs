#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Single-character tokens
    LeftParen,    // (
    RightParen,   // )
    LeftBrace,    // {
    RightBrace,   // }
    LeftBracket,  // [
    RightBracket, // ]
    Comma,        // ,
    Dot,          // .
    Semicolon,    // ;
    Percent,      // %
    Pipe,         // |
    Plus,         // +
    Minus,        // -
    Star,         // *
    Slash,        // /

    // One or two character tokens
    Equal,        // =
    EqualEqual,   // ==
    BangEqual,    // !=
    Less,         // <
    LessEqual,    // <=
    Greater,      // >
    GreaterEqual, // >=
    FatArrow,     // =>

    // Literals
    Identifier,
    Int,   // 42
    Float, // 3.14
    String,

    // Keywords
    True,       // true
    False,      // false
    Null,       // null
    And,        // and
    Or,         // or
    If,         // if
    Else,       // else
    Fun,        // fun
    Var,        // var
    While,      // while
    For,        // for
    In,         // in
    Not,        // not
    Return,     // return
    Match,      // match
    Case,       // case
    Import,     // import
    Underscore, // _

    // Domain specific keywords
    Game,  // game
    Setup, // setup
    Input, // input
    Rules, // rules
    Play,  // play
    End,   // end

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub line: usize,
    pub column: usize,
}

// Table des mots-clés : source unique pour le lexer et pour l'auto-complétion du REPL.
// L'ordre suit celui du lexer, il n'a pas d'autre importance.
pub const KEYWORDS: [(&str, TokenKind); 24] = [
    ("true", TokenKind::True),
    ("false", TokenKind::False),
    ("null", TokenKind::Null),
    ("and", TokenKind::And),
    ("or", TokenKind::Or),
    ("if", TokenKind::If),
    ("else", TokenKind::Else),
    ("fun", TokenKind::Fun),
    ("var", TokenKind::Var),
    ("while", TokenKind::While),
    ("for", TokenKind::For),
    ("in", TokenKind::In),
    ("not", TokenKind::Not),
    ("return", TokenKind::Return),
    ("match", TokenKind::Match),
    ("case", TokenKind::Case),
    ("import", TokenKind::Import),
    ("_", TokenKind::Underscore),
    ("game", TokenKind::Game),
    ("setup", TokenKind::Setup),
    ("input", TokenKind::Input),
    ("rules", TokenKind::Rules),
    ("play", TokenKind::Play),
    ("end", TokenKind::End),
];

pub fn keyword(text: &str) -> Option<TokenKind> {
    KEYWORDS
        .iter()
        .find(|(keyword, _)| *keyword == text)
        .map(|(_, kind)| kind.clone())
}

#[cfg(test)]
mod tests;
