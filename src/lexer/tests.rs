use super::*;

fn tokenize(source: &str) -> Result<Vec<Token>, LexerError> {
    let lexer = Lexer::new(source);
    lexer.tokenize()
}

fn token(kind: TokenKind, lexeme: &str, line: usize, column: usize) -> Token {
    Token {
        kind,
        lexeme: lexeme.to_string(),
        line,
        column,
    }
}

#[test]
fn test_all_simple_characters() {
    let source = "(){}[],.;%|+-*/";
    let expected_result = vec![
        token(TokenKind::LeftParen, "(", 1, 1),
        token(TokenKind::RightParen, ")", 1, 2),
        token(TokenKind::LeftBrace, "{", 1, 3),
        token(TokenKind::RightBrace, "}", 1, 4),
        token(TokenKind::LeftBracket, "[", 1, 5),
        token(TokenKind::RightBracket, "]", 1, 6),
        token(TokenKind::Comma, ",", 1, 7),
        token(TokenKind::Dot, ".", 1, 8),
        token(TokenKind::Semicolon, ";", 1, 9),
        token(TokenKind::Percent, "%", 1, 10),
        token(TokenKind::Pipe, "|", 1, 11),
        token(TokenKind::Plus, "+", 1, 12),
        token(TokenKind::Minus, "-", 1, 13),
        token(TokenKind::Star, "*", 1, 14),
        token(TokenKind::Slash, "/", 1, 15),
        token(TokenKind::Eof, "", 1, 16),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_all_one_or_two_characters() {
    let source = "= == => < <= > >= !=";
    let expected_result = vec![
        token(TokenKind::Equal, "=", 1, 1),
        token(TokenKind::EqualEqual, "==", 1, 3),
        token(TokenKind::FatArrow, "=>", 1, 6),
        token(TokenKind::Less, "<", 1, 9),
        token(TokenKind::LessEqual, "<=", 1, 11),
        token(TokenKind::Greater, ">", 1, 14),
        token(TokenKind::GreaterEqual, ">=", 1, 16),
        token(TokenKind::BangEqual, "!=", 1, 19),
        token(TokenKind::Eof, "", 1, 21),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_other_character_error() {
    let source = "°";

    let error = tokenize(source).unwrap_err();

    assert_eq!(error.line, 1);
    assert_eq!(error.column, 1);
}

#[test]
fn test_other_character_after_bang_error() {
    let source = "!x";

    let error = tokenize(source).unwrap_err();

    assert_eq!(error.line, 1);
    assert_eq!(error.column, 1);
}

#[test]
fn test_position_after_newline_error() {
    let source = "(\n  @";

    let error = tokenize(source).unwrap_err();

    assert_eq!(error.line, 2);
    assert_eq!(error.column, 3);
}

#[test]
fn test_comment_is_ignored_until_end_of_line() {
    let source = "/ // commentaire\n/";
    let expected_result = vec![
        token(TokenKind::Slash, "/", 1, 1),
        token(TokenKind::Slash, "/", 2, 1),
        token(TokenKind::Eof, "", 2, 2),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_comment_at_end_of_file() {
    let source = "/ // pas de retour à la ligne";
    let expected_result = vec![
        token(TokenKind::Slash, "/", 1, 1),
        token(TokenKind::Eof, "", 1, 30),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_integers() {
    let source = "42 7";
    let expected_result = vec![
        token(TokenKind::Int, "42", 1, 1),
        token(TokenKind::Int, "7", 1, 4),
        token(TokenKind::Eof, "", 1, 5),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_float() {
    let source = "3.14";
    let expected_result = vec![
        token(TokenKind::Float, "3.14", 1, 1),
        token(TokenKind::Eof, "", 1, 5),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_dot_without_digit_is_not_part_of_number() {
    let source = "3.";
    let expected_result = vec![
        token(TokenKind::Int, "3", 1, 1),
        token(TokenKind::Dot, ".", 1, 2),
        token(TokenKind::Eof, "", 1, 3),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_identifier_after_number_dot() {
    let source = "3.x";
    let expected_result = vec![
        token(TokenKind::Int, "3", 1, 1),
        token(TokenKind::Dot, ".", 1, 2),
        token(TokenKind::Identifier, "x", 1, 3),
        token(TokenKind::Eof, "", 1, 4),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_string_without_quotes_in_lexeme() {
    let source = "\"déjà\"";
    let expected_result = vec![
        token(TokenKind::String, "déjà", 1, 1),
        token(TokenKind::Eof, "", 1, 7),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_empty_string() {
    let source = "\"\"";
    let expected_result = vec![
        token(TokenKind::String, "", 1, 1),
        token(TokenKind::Eof, "", 1, 3),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_comment_inside_string_is_kept() {
    let source = "\"a // b\"";
    let expected_result = vec![
        token(TokenKind::String, "a // b", 1, 1),
        token(TokenKind::Eof, "", 1, 9),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_multiline_string() {
    // The string token gets the line where it STARTS (line 1), like its column
    let source = "\"a\nb\" (";
    let expected_result = vec![
        token(TokenKind::String, "a\nb", 1, 1),
        token(TokenKind::LeftParen, "(", 2, 4),
        token(TokenKind::Eof, "", 2, 5),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_unterminated_string_error_points_to_opening_quote() {
    let source = "(\n  \"abc\nde";

    let error = tokenize(source).unwrap_err();

    assert_eq!(error.line, 2);
    assert_eq!(error.column, 3);
}

#[test]
fn test_identifiers() {
    let source = "_ _score dé game Game";
    let expected_result = vec![
        token(TokenKind::Underscore, "_", 1, 1),
        token(TokenKind::Identifier, "_score", 1, 3),
        token(TokenKind::Identifier, "dé", 1, 10),
        token(TokenKind::Game, "game", 1, 13),
        token(TokenKind::Identifier, "Game", 1, 18), // case-sensitive: Game.current is an identifier
        token(TokenKind::Eof, "", 1, 22),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_all_keywords() {
    let source = "true false null and or if else fun var while for in not return match case _ \
                  import game setup input rules play end";
    let expected_kinds = vec![
        TokenKind::True,
        TokenKind::False,
        TokenKind::Null,
        TokenKind::And,
        TokenKind::Or,
        TokenKind::If,
        TokenKind::Else,
        TokenKind::Fun,
        TokenKind::Var,
        TokenKind::While,
        TokenKind::For,
        TokenKind::In,
        TokenKind::Not,
        TokenKind::Return,
        TokenKind::Match,
        TokenKind::Case,
        TokenKind::Underscore,
        TokenKind::Import,
        TokenKind::Game,
        TokenKind::Setup,
        TokenKind::Input,
        TokenKind::Rules,
        TokenKind::Play,
        TokenKind::End,
        TokenKind::Eof,
    ];

    let kinds: Vec<TokenKind> = tokenize(source)
        .unwrap()
        .iter()
        .map(|t| t.kind.clone())
        .collect();

    assert_eq!(kinds, expected_kinds)
}

// ONE_PAGER examples (copied in tests/fixtures/): the whole program must tokenize without error

fn assert_tokenizes(source: &str) {
    let tokens = tokenize(source).unwrap();

    assert_eq!(tokens.last().unwrap().kind, TokenKind::Eof);
}

#[test]
fn test_fixture_morpion() {
    assert_tokenizes(include_str!("../../tests/fixtures/morpion.plust"));
}

#[test]
fn test_fixture_puissance4() {
    assert_tokenizes(include_str!("../../tests/fixtures/puissance4.plust"));
}

#[test]
fn test_fixture_jeu_oie() {
    assert_tokenizes(include_str!("../../tests/fixtures/jeu_oie.plust"));
}

// Line endings: LF, CRLF and lone CR (classic Mac) give the same tokens at the same positions (#60).

fn with_line_ending(source: &str, ending: &str) -> String {
    source.replace('\n', ending)
}

#[test]
fn test_comment_stops_at_a_lone_carriage_return() {
    let source = "/ // commentaire\r/";
    let expected_result = vec![
        token(TokenKind::Slash, "/", 1, 1),
        token(TokenKind::Slash, "/", 2, 1),
        token(TokenKind::Eof, "", 2, 2),
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens.unwrap(), expected_result)
}

#[test]
fn test_positions_are_the_same_for_lf_crlf_and_cr() {
    let source = "// c\nvar x = 1;\n  // d\n  x;\n";
    let lf = tokenize(source).unwrap();

    for ending in ["\r\n", "\r"] {
        let tokens = tokenize(&with_line_ending(source, ending)).unwrap();

        assert_eq!(tokens, lf, "{ending:?}");
    }
}

#[test]
fn test_multiline_string_counts_lines_for_crlf_and_cr() {
    for ending in ["\r\n", "\r"] {
        let source = with_line_ending("\"a\nb\" (", ending);

        let tokens = tokenize(&source).unwrap();

        assert_eq!(
            tokens[1],
            token(TokenKind::LeftParen, "(", 2, 4),
            "{ending:?}"
        );
    }
}

#[test]
fn test_error_position_is_the_same_for_lf_crlf_and_cr() {
    for ending in ["\n", "\r\n", "\r"] {
        let source = with_line_ending("// c\n  @", ending);

        let error = tokenize(&source).unwrap_err();

        assert_eq!((error.line, error.column), (2, 3), "{ending:?}");
    }
}
