use std::io::Cursor;

use super::*;
use crate::antlr;

// Lance une partie scriptée : les coups sont délivrés sur l'entrée via `Cursor` et la sortie
// est capturée dans un `Vec<u8>` (rendue en texte pour les assertions).
fn run_game(source: &str, inputs: &[&str]) -> (PlustResult<GameOutcome>, String) {
    let program = antlr::parse(source).expect("le programme Plust de test doit parser");
    let mut engine = GameEngine::from_program(program).expect("création du moteur");
    let script = inputs.join("\n") + if inputs.is_empty() { "" } else { "\n" };
    let mut input = Cursor::new(script.into_bytes());
    let mut output = Vec::new();
    let outcome = engine.run(&mut input, &mut output);
    (outcome, String::from_utf8(output).unwrap())
}

#[test]
fn test_e2e_puissance4_fixture_win() {
    let source = include_str!("../../../tests/fixtures/puissance4.plust");
    // Rouge joue col 0, Jaune joue col 1, en alternance jusqu'aux 4 pièces verticales de Rouge.
    let (outcome, output) = run_game(source, &["0", "1", "0", "1", "0", "1", "0"]);

    assert_eq!(outcome, Ok(GameOutcome::win("Rouge")));
    // Les prompts de saisie des deux joueurs sont écrits sur la sortie.
    assert!(output.contains("Rouge > "), "sortie: {output}");
    assert!(output.contains("Jaune > "), "sortie: {output}");
    assert!(output.ends_with("Rouge gagne !\n"), "sortie: {output}");
    // Vérifie qu'au moins une grille rendue contient les symboles R et J.
    assert!(output.contains("| R | J |"));
}

#[test]
fn test_e2e_puissance4_invalid_moves_reprompt_same_player() {
    let source = include_str!("../../../tests/fixtures/puissance4.plust");
    // Rouge tente -1 puis 9 (hors plateau) -> redemande à Rouge -> puis victoire de Rouge.
    let (outcome, output) = run_game(source, &["-1", "9", "0", "1", "0", "1", "0", "1", "0"]);

    assert_eq!(outcome, Ok(GameOutcome::win("Rouge")));
    assert_eq!(output.matches("Colonne inexistante").count(), 2);
    // Les 3 premiers prompts doivent tous être adressés à Rouge (pas de changement de joueur).
    let rouge_prompts: Vec<usize> = output
        .match_indices("Rouge > ")
        .map(|(index, _)| index)
        .collect();
    let first_jaune = output.find("Jaune > ").unwrap();
    assert!(rouge_prompts[0] < first_jaune);
    assert!(rouge_prompts[1] < first_jaune);
    assert!(rouge_prompts[2] < first_jaune);
}

#[test]
fn test_e2e_puissance4_full_column_rejected_by_rules() {
    let source = include_str!("../../../tests/fixtures/puissance4.plust");
    // Remplit entièrement la colonne 0 (6 pièces alternées R/J -> aucun alignement de 4),
    // puis Rouge tente encore la colonne 0 (refusé : "Colonne pleine"), puis aligne horizontalement
    // sur la ligne du bas en colonnes 2, 3, 4, 5.
    let moves = [
        "0", "0", "0", "0", "0", "0", // col 0 pleine (R, J, R, J, R, J)
        "0", // refusé : Colonne pleine (tour reste à Rouge)
        "2", "1", "3", "1", "4", "1", "5", // Rouge gagne horizontalement (2..=5)
    ];
    let (outcome, output) = run_game(source, &moves);

    assert_eq!(outcome, Ok(GameOutcome::win("Rouge")));
    assert!(output.contains("Colonne pleine"));
}

// Le Morpion e2e est le vrai exemple jouable, pour qu'il reste exécutable.
const MORPION: &str = include_str!("../../../examples/morpion.plust");

#[test]
fn test_e2e_morpion_win_with_invalid_move_recovery() {
    // Croix joue hors plateau (5 5), puis (0 0) ; Rond tente (0 0) déjà prise, puis (0 1) ;
    // Croix gagne sur la diagonale (0,0)-(1,1)-(2,2).
    let moves = ["5 5", "0 0", "0 0", "0 1", "1 1", "0 2", "2 2"];
    let (outcome, output) = run_game(MORPION, &moves);

    assert_eq!(outcome, Ok(GameOutcome::win("Croix")));
    assert!(output.contains("Case hors du plateau"));
    assert!(output.contains("Case déjà prise"));
    assert!(output.ends_with("Croix gagne !\n"));
}

#[test]
fn test_e2e_morpion_draw() {
    // Grille finale sans alignement :
    // X O X
    // X O O
    // O X X
    let moves = [
        "0 0", // X
        "0 1", // O
        "0 2", // X
        "1 1", // O
        "1 0", // X
        "1 2", // O
        "2 1", // X
        "2 0", // O
        "2 2", // X -> plateau plein, match nul
    ];
    let (outcome, output) = run_game(MORPION, &moves);

    assert_eq!(outcome, Ok(GameOutcome::draw()));
    assert!(output.ends_with("Match nul !\n"));
}

#[test]
fn test_e2e_morpion_early_draw_on_dead_position() {
    // Position morte AVANT plateau plein :
    // X O X
    // O O X
    // . X O
    // Toutes les lignes contiennent les deux symboles : plus aucun alignement possible.
    let moves = [
        "0 0", // X
        "0 1", // O
        "0 2", // X
        "1 0", // O
        "1 2", // X
        "1 1", // O
        "2 1", // X
        "2 2", // O -> is_dead(3), match nul alors que (2, 0) est encore vide
    ];
    let (outcome, output) = run_game(MORPION, &moves);

    assert_eq!(outcome, Ok(GameOutcome::draw()));
    assert!(output.ends_with("Match nul !\n"));
}

#[test]
fn test_e2e_shared_player_props_skip_wait_and_end_without_param() {
    // Vérifie le partage d'état `Rc<RefCell<Player>>` (comme dans le Jeu de l'oie) :
    // `for (p in players) { p.pos = 0; }`, `wait`, `skip(1)`, `print`, `end` sans paramètre.
    let source = r#"
game Course {
  setup {
    var players = [Player("Rouge", "R"), Player("Bleu", "B")];
    Game.players(players);
    for (p in players) {
      p.pos = 0;
    }
  }

  input {
    Game.current.wait("Tour de " + Game.current.name);
    return Game.current.input_number();
  }

  play(pas) {
    Game.current.pos = Game.current.pos + pas;
    if (Game.current.pos == 2) {
      Game.current.skip(1);
    }
    print(Game.current.name);
    print(Game.current.pos);
  }

  end {
    if (Game.current.pos >= 5) {
      Game.win(Game.current);
    }
  }
}
"#;
    // Tour 1 (Rouge) : wait("") + 2 -> pos=2, skip(1)
    // Tour 2 (Bleu)  : wait("") + 3 -> pos=3
    // Tour 3 (Rouge est skippé -> Bleu rejoue !) : wait("") + 2 -> pos=5 -> Bleu gagne !
    let (outcome, output) = run_game(source, &["", "2", "", "3", "", "2"]);

    assert_eq!(outcome, Ok(GameOutcome::win("Bleu")));
    assert_eq!(
        output.lines().collect::<Vec<_>>(),
        vec![
            "Tour de Rouge",
            "Rouge > Rouge",
            "2",
            "Tour de Bleu",
            "Bleu > Bleu",
            "3",
            "Tour de Bleu",
            "Bleu > Bleu",
            "5",
            "Bleu gagne !",
        ]
    );
}

#[test]
fn test_e2e_game_players_called_twice_is_runtime_error() {
    let source = r#"
game DoublePlayers {
  setup {
    Game.players([Player("A", "A")]);
    Game.players([Player("B", "B")]);
  }
  input { return 0; }
  play(m) { }
  end { Game.draw(); }
}
"#;
    let (outcome, _) = run_game(source, &[]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("already"));
    assert_eq!(err.line, 5);
}

#[test]
fn test_e2e_missing_game_players_in_setup_is_runtime_error() {
    let source = r#"
game SansJoueurs {
  setup { var x = 1; }
  input { return 0; }
  play(m) { }
  end { Game.draw(); }
}
"#;
    let (outcome, _) = run_game(source, &[]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("Game.players"));
}

#[test]
fn test_e2e_input_without_return_is_runtime_error() {
    let source = r#"
game SansReturn {
  setup { Game.players([Player("A", "A")]); }
  input { var x = 1; }
  play(m) { }
  end { Game.draw(); }
}
"#;
    let (outcome, _) = run_game(source, &[]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("Input phase must return a move"));
}

#[test]
fn test_e2e_win_interrupts_end_before_draw_and_errors() {
    // Si Game.win n'interrompait pas immédiatement la phase, `Game.draw()` lèverait une erreur.
    let source = r#"
game WinInterrupt {
  setup { Game.players([Player("A", "A")]); }
  input { return 1; }
  play(m) { }
  end {
    Game.win(Game.current);
    Game.draw();
  }
}
"#;
    let (outcome, output) = run_game(source, &[]);
    assert_eq!(outcome, Ok(GameOutcome::win("A")));
    assert_eq!(output, "A gagne !\n");
}

#[test]
fn test_e2e_runtime_error_preserves_stack_frames() {
    let source = r#"
game Boom {
  setup { Game.players([Player("A", "A")]); }
  input { return 0; }
  play(m) { crash(m); }
  end { Game.draw(); }
}

fun crash(x) {
  var y = 1 / x;
}
"#;
    let (outcome, _) = run_game(source, &[]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("Division by zero"));
    assert_eq!(err.stack.len(), 1);
    assert_eq!(err.stack[0].name, "play");
}

#[test]
fn test_e2e_game_error_in_setup_is_runtime_error() {
    let source = r#"
game BadSetup {
  setup {
    Game.players([Player("A", "A")]);
    Game.error("x");
  }
  input { return 0; }
  play(m) { }
  end { Game.draw(); }
}
"#;
    let (outcome, _) = run_game(source, &[]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("Game.error is not allowed in setup"));
    assert_eq!(err.line, 5);
}

#[test]
fn test_e2e_run_twice_returns_same_outcome_without_rerunning_setup() {
    let source = r#"
game Once {
  setup {
    Game.players([Player("Alice", "A")]);
    print("setup");
  }
  input { return 1; }
  play(m) { }
  end { Game.win(Game.current); }
}
"#;
    let program = antlr::parse(source).expect("le programme Plust de test doit parser");
    let mut engine = GameEngine::from_program(program).expect("création du moteur");
    let mut input = Cursor::new(b"".as_slice());
    let mut output = Vec::new();

    let first = engine.run(&mut input, &mut output);
    assert_eq!(first, Ok(GameOutcome::win("Alice")));
    let outputs_after_first = output.clone();

    // Un second appel ne ré-exécute pas `setup` et renvoie le même résultat sans erreur.
    let second = engine.run(&mut input, &mut output);
    assert_eq!(second, Ok(GameOutcome::win("Alice")));
    assert_eq!(output, outputs_after_first);
}

#[test]
fn test_e2e_signals_from_user_functions_short_circuit_and_keep_state_clean() {
    // 1. `Game.error` appelé dans une fonction imbriquée court-circuite fonctions et phase,
    // puis restaure `call_depth`, `current_function` et scopes pour le tour suivant.
    let source_error = r#"
game SignalInFun {
  setup {
    Game.players([Player("A", "A")]);
  }
  input {
    return Game.current.input_number();
  }
  rules(m) {
    if (m == 0) {
      outer();
      print("after_outer");
    }
  }
  play(m) {
    if (m == 1) {
      boom();
    }
  }
  end { Game.draw(); }
}

fun outer() {
  var local_outer = 1;
  inner();
  print("after_inner");
}

fun inner() {
  Game.error("invalide");
  print("after_signal");
}

fun boom() {
  var x = 1 / 0;
}
"#;
    let (outcome, output) = run_game(source_error, &["0", "1"]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("Division by zero"));
    // Les frames après un signal en fonction imbriquée doivent être exactement `[play]`.
    assert_eq!(err.stack.len(), 1);
    assert_eq!(err.stack[0].name, "play");
    // Le message du signal est affiché une seule fois, avant la relecture de l'entrée.
    assert_eq!(output.matches("invalide").count(), 1);
    assert!(output.starts_with("A > invalide\n"));

    // 2. `Game.win` appelé depuis une `fun` court-circuite la fonction et le reste de `end`.
    let source_win = r#"
game WinInFun {
  setup { Game.players([Player("A", "A")]); }
  input { return 1; }
  play(m) { }
  end {
    declare_win();
    print("unreachable_phase");
  }
}

fun declare_win() {
  Game.win(Game.current);
  print("unreachable_fun");
}
"#;
    let (win_outcome, win_output) = run_game(source_win, &[]);
    assert_eq!(win_outcome, Ok(GameOutcome::win("A")));
    assert_eq!(win_output, "A gagne !\n");

    // 3. `Game.draw` appelé depuis une `fun` court-circuite la fonction et le reste de `end`.
    let source_draw = r#"
game DrawInFun {
  setup { Game.players([Player("A", "A")]); }
  input { return 1; }
  play(m) { }
  end {
    declare_draw();
    print("unreachable_phase");
  }
}

fun declare_draw() {
  Game.draw();
  print("unreachable_fun");
}
"#;
    let (draw_outcome, draw_output) = run_game(source_draw, &[]);
    assert_eq!(draw_outcome, Ok(GameOutcome::draw()));
    assert_eq!(draw_output, "Match nul !\n");
}

#[test]
fn test_e2e_game_error_in_rules_retries_and_after_rules_is_runtime_error() {
    // `Game.error` dans `rules` relance `input` pour le même joueur (pas de changement de tour) :
    // le coup n'est pas encore appliqué, donc rejouer est sûr.
    let source_rules = r#"
game ErrorInRules {
  setup { Game.players([Player("A", "A"), Player("B", "B")]); }
  input { return Game.current.input_number(); }
  rules(m) {
    if (m == 0) {
      Game.error("retry rules");
    }
  }
  play(m) { }
  end(m) {
    if (m == 9) {
      Game.win(Game.current);
    }
  }
}
"#;
    let (outcome_rules, output_rules) = run_game(source_rules, &["0", "1", "9"]);
    assert_eq!(outcome_rules, Ok(GameOutcome::win("B")));
    assert_eq!(output_rules.matches("A > ").count(), 2);
    assert_eq!(output_rules.matches("B > ").count(), 1);
    assert!(output_rules.contains("retry rules"));

    // Depuis `play`, le coup est déjà appliqué : rejouer le joueur sans annuler `play` est interdit.
    let source_play = r#"
game ErrorInPlay {
  setup { Game.players([Player("A", "A")]); }
  input { return Game.current.input_number(); }
  play(m) {
    if (m == 0) {
      Game.error("retry play");
    }
  }
  end { }
}
"#;
    let (outcome_play, _) = run_game(source_play, &["0"]);
    let err_play = outcome_play.unwrap_err();
    assert!(
        err_play
            .message
            .contains("Game.error is not allowed in play"),
        "{}",
        err_play.message
    );

    // Idem depuis `end`.
    let source_end = r#"
game ErrorInEnd {
  setup { Game.players([Player("A", "A")]); }
  input { return Game.current.input_number(); }
  play(m) { }
  end(m) {
    if (m == 0) {
      Game.error("retry end");
    }
  }
}
"#;
    let (outcome_end, _) = run_game(source_end, &["0"]);
    let err_end = outcome_end.unwrap_err();
    assert!(
        err_end.message.contains("Game.error is not allowed in end"),
        "{}",
        err_end.message
    );
}

#[test]
fn test_e2e_phase_scope_isolation_between_turns() {
    let source = r#"
game PhaseScope {
  setup {
    Game.players([Player("A", "A")]);
    var turn = 0;
  }
  input { return 0; }
  play(m) {
    turn = turn + 1;
    if (turn == 2) {
      print(only_this_turn);
    }
    var only_this_turn = 42;
  }
  end { }
}
"#;
    let (outcome, _) = run_game(source, &[]);
    let err = outcome.unwrap_err();
    assert!(err.message.contains("only_this_turn"));
}
