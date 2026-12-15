use super::*;

// Contrat du CLI : une valeur inconnue est refusée, avec un message qui la cite.
#[test]
fn test_parse_kind_rejects_an_unknown_parser() {
    let error = parse_kind("truc").unwrap_err();

    assert!(error.contains("'truc'"));
}

// Les deux parsers signalent une erreur au même endroit, qu'elle vienne du
// lexer ("@") ou du parser ("game {") : main affiche donc la même position
// quel que soit --parser.
#[test]
fn test_both_parsers_report_errors_at_the_same_position() {
    for source in [
        "game {",
        "game G { setup { var x = @; } }",
        "game G { setup { var x = \"abc; } }",
        "game G {\n  setup { var = 1; }\n}",
        "game G { setup { } input { } }",
        "game G { setup { } input { return 1; } play(m) { } end(m) { } }\nfun f( { }",
    ] {
        let custom = parse_program(ParserKind::Custom, source).unwrap_err();
        let generated = parse_program(ParserKind::Generated, source).unwrap_err();

        assert_eq!(
            (custom[0].line, custom[0].column),
            (generated[0].line, generated[0].column),
            "{source}"
        );
    }
}

// #60 : un programme complet donne le même arbre (positions comprises) en LF,
// CRLF et CR seul, et cet arbre est celui du parser ANTLR.
#[test]
fn test_custom_parser_gives_the_same_tree_for_every_line_ending() {
    let source = include_str!("../../tests/fixtures/morpion.plust").replace("\r\n", "\n");
    let oracle = parse_program(ParserKind::Generated, &source).unwrap();

    for ending in ["\n", "\r\n", "\r"] {
        let program = parse_program(ParserKind::Custom, &source.replace('\n', ending)).unwrap();

        assert_eq!(program, oracle, "{ending:?}");
    }
}

#[test]
fn test_both_parsers_agree_with_crlf_line_endings() {
    let source = include_str!("../../tests/fixtures/morpion.plust")
        .replace("\r\n", "\n")
        .replace('\n', "\r\n");

    assert_eq!(
        parse_program(ParserKind::Custom, &source).unwrap(),
        parse_program(ParserKind::Generated, &source).unwrap()
    );
}

// Équivalence des deux parsers en passant par le routage de --parser : chaque
// jeu et chaque module de test donne le même arbre, positions comprises.
#[test]
fn test_both_parsers_give_the_same_tree_through_parse_program() {
    for source in [
        include_str!("../../tests/fixtures/morpion.plust"),
        include_str!("../../tests/fixtures/puissance4.plust"),
        include_str!("../../tests/fixtures/jeu_oie.plust"),
        include_str!("../../examples/morpion.plust"),
        include_str!("../../tests/fixtures/imports/main.plust"),
    ] {
        assert_eq!(
            parse_program(ParserKind::Custom, source).unwrap(),
            parse_program(ParserKind::Generated, source).unwrap()
        );
    }
}

#[test]
fn test_both_parsers_give_the_same_tree_through_parse_module() {
    for source in [
        include_str!("../../tests/fixtures/modules/utils.plust"),
        include_str!("../../tests/fixtures/modules/geometry.plust"),
        include_str!("../../tests/fixtures/other/utils.plust"),
    ] {
        assert_eq!(
            parse_module(ParserKind::Custom, source).unwrap(),
            parse_module(ParserKind::Generated, source).unwrap()
        );
    }
}
