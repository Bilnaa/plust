use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::*;

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn test_player_new_and_skip_decrement() {
    let mut player = Player::new("Rouge", "R");

    assert_eq!(player.name(), "Rouge");
    assert_eq!(player.symbol(), "R");
    assert_eq!(player.skip_remaining(), 0);
    assert!(!player.consume_skip());

    player.skip(2);
    assert_eq!(player.skip_remaining(), 2);

    assert!(player.consume_skip());
    assert_eq!(player.skip_remaining(), 1);

    assert!(player.consume_skip());
    assert_eq!(player.skip_remaining(), 0);

    assert!(!player.consume_skip());
    assert_eq!(player.skip_remaining(), 0);
}

#[test]
fn test_player_skip_accumulation_and_saturation() {
    let mut player = Player::new("Rouge", "R");

    player.skip(0);
    assert_eq!(player.skip_remaining(), 0);

    player.skip(1);
    player.skip(2);
    assert_eq!(player.skip_remaining(), 3);

    player.skip(0);
    assert_eq!(player.skip_remaining(), 3);

    // Pas de débordement sur `usize::MAX`.
    player.skip(usize::MAX);
    assert_eq!(player.skip_remaining(), usize::MAX);
    player.skip(1);
    assert_eq!(player.skip_remaining(), usize::MAX);
}

#[test]
fn test_player_equality_and_hash_ignore_skip() {
    let p1 = Player::new("Croix", "X");
    let mut p2 = Player::new("Croix", "X");
    p2.skip(3);

    assert_eq!(p1, p2);
    assert_eq!(hash_of(&p1), hash_of(&p2));
    assert_ne!(p1, Player::new("Rond", "X"));
    assert_ne!(p1, Player::new("Croix", "O"));
}

#[test]
fn test_game_state_rejects_empty_and_duplicates() {
    assert!(GameState::new(vec![]).is_err());

    let dup = GameState::new(vec![
        Player::new("Rouge", "R"),
        Player::new("Bleu", "B"),
        Player::new("Rouge", "R"),
    ]);
    assert!(dup.is_err());

    // Même nom mais symbole différent : pièces distinctes, autorisé.
    let distinct = GameState::new(vec![Player::new("Rouge", "R"), Player::new("Rouge", "X")]);
    assert!(distinct.is_ok());

    // Noms différents mais même symbole : refusé pour éviter l'ambiguïté au rendu.
    let dup_symbol = GameState::new(vec![Player::new("Rouge", "X"), Player::new("Bleu", "X")]);
    assert!(dup_symbol.is_err());
}

#[test]
fn test_game_state_single_player_rotation_and_skip() {
    let mut state = GameState::new(vec![Player::new("Solo", "S")]).unwrap();

    assert_eq!(state.current_index(), 0);
    assert_eq!(state.current().unwrap().name(), "Solo");

    // Rotation sur soi-même.
    state.advance_turn();
    assert_eq!(state.current_index(), 0);
    assert_eq!(state.current().unwrap().name(), "Solo");

    // Skip en solo : avance rapide ramène le compteur à 0 et redonne le tour au joueur.
    state.current_mut().unwrap().skip(3);
    state.advance_turn();
    assert_eq!(state.current_index(), 0);
    assert_eq!(state.current().unwrap().skip_remaining(), 0);
}

#[test]
fn test_game_state_turn_rotation() {
    let mut state = GameState::new(vec![
        Player::new("Rouge", "R"),
        Player::new("Bleu", "B"),
        Player::new("Vert", "V"),
    ])
    .unwrap();

    assert_eq!(state.players().len(), 3);
    assert_eq!(state.current_index(), 0);
    assert_eq!(state.current().unwrap().name(), "Rouge");

    state.advance_turn();
    assert_eq!(state.current_index(), 1);
    assert_eq!(state.current().unwrap().name(), "Bleu");

    state.advance_turn();
    assert_eq!(state.current_index(), 2);
    assert_eq!(state.current().unwrap().name(), "Vert");

    state.advance_turn();
    assert_eq!(state.current_index(), 0);
    assert_eq!(state.current().unwrap().name(), "Rouge");
}

#[test]
fn test_game_state_skip_player() {
    let mut state = GameState::new(vec![
        Player::new("Rouge", "R"),
        Player::new("Bleu", "B"),
        Player::new("Vert", "V"),
    ])
    .unwrap();

    state.players()[1].borrow_mut().skip(1);

    // Bleu est sauté et son compteur redescend à 0 -> c'est à Vert.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Vert");
    assert_eq!(state.players()[1].borrow().skip_remaining(), 0);

    // Tour suivant -> Rouge, puis Bleu rejoue normalement.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Rouge");

    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Bleu");
}

#[test]
fn test_game_state_self_skip_two_players() {
    let mut state =
        GameState::new(vec![Player::new("Rouge", "R"), Player::new("Bleu", "B")]).unwrap();

    // Comme dans le Jeu de l'oie (`Game.current.skip(1)` pendant `play`).
    state.current_mut().unwrap().skip(1);

    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Bleu");

    // Rouge saute son tour -> Bleu rejoue deux fois de suite.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Bleu");
    assert_eq!(state.players()[0].borrow().skip_remaining(), 0);

    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Rouge");
}

#[test]
fn test_game_state_chained_skips() {
    let mut state = GameState::new(vec![
        Player::new("Rouge", "R"),
        Player::new("Bleu", "B"),
        Player::new("Vert", "V"),
    ])
    .unwrap();

    state.players()[1].borrow_mut().skip(1);
    state.players()[2].borrow_mut().skip(2);

    // Bleu (1 -> 0) et Vert (2 -> 1) sont sautés en chaîne -> retour à Rouge.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Rouge");
    assert_eq!(state.players()[1].borrow().skip_remaining(), 0);
    assert_eq!(state.players()[2].borrow().skip_remaining(), 1);

    // Tour suivant : Bleu peut jouer.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Bleu");

    // Tour suivant : Vert est encore sauté (1 -> 0) -> Rouge.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "Rouge");
    assert_eq!(state.players()[2].borrow().skip_remaining(), 0);
}

#[test]
fn test_game_state_all_players_skipped_equal() {
    let mut state =
        GameState::new(vec![Player::new("Rouge", "R"), Player::new("Bleu", "B")]).unwrap();

    state.players()[0].borrow_mut().skip(2);
    state.players()[1].borrow_mut().skip(2);

    // Avance rapide : min_skip = 2 soustrait à tous, puis Bleu (0) prend le tour.
    state.advance_turn();
    assert_eq!(state.current_index(), 1);
    assert_eq!(state.players()[0].borrow().skip_remaining(), 0);
    assert_eq!(state.players()[1].borrow().skip_remaining(), 0);
}

#[test]
fn test_game_state_all_players_skipped_asymmetric_2_1() {
    let mut state = GameState::new(vec![Player::new("A", "A"), Player::new("B", "B")]).unwrap();

    state.players()[0].borrow_mut().skip(2);
    state.players()[1].borrow_mut().skip(1);

    // current = A : min_skip = 1 soustrait (A=1, B=0) -> B joue.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "B");
    assert_eq!(state.players()[0].borrow().skip_remaining(), 1);
    assert_eq!(state.players()[1].borrow().skip_remaining(), 0);

    // Tour suivant : A est encore sauté (1 -> 0) -> B rejoue.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "B");
    assert_eq!(state.players()[0].borrow().skip_remaining(), 0);

    // Ensuite A peut enfin jouer.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "A");
}

#[test]
fn test_game_state_all_players_skipped_asymmetric_5_1() {
    let mut state = GameState::new(vec![Player::new("A", "A"), Player::new("B", "B")]).unwrap();

    // Place current sur B.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "B");

    state.players()[0].borrow_mut().skip(5);
    state.players()[1].borrow_mut().skip(1);

    // min_skip = 1 soustrait (A=4, B=0) -> A est ensuite sauté (4 -> 3) -> B joue.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "B");
    assert_eq!(state.players()[0].borrow().skip_remaining(), 3);
    assert_eq!(state.players()[1].borrow().skip_remaining(), 0);

    // B rejoue encore 3 fois pendant que A consomme ses 3 skips restants.
    for remaining in [2, 1, 0] {
        state.advance_turn();
        assert_eq!(state.current().unwrap().name(), "B");
        assert_eq!(state.players()[0].borrow().skip_remaining(), remaining);
    }

    // A peut enfin jouer.
    state.advance_turn();
    assert_eq!(state.current().unwrap().name(), "A");
}

#[test]
fn test_game_state_signals_and_is_over() {
    let players = || vec![Player::new("Croix", "X"), Player::new("Rond", "O")];

    // Signal Error -> pas fin de partie.
    let mut state = GameState::new(players()).unwrap();
    assert!(!state.is_over());
    assert_eq!(state.take_signal(), None);

    state
        .set_signal(GameSignal::Error("Case déjà prise".to_string()))
        .unwrap();
    assert!(!state.is_over());
    assert_eq!(
        state.take_signal(),
        Some(GameSignal::Error("Case déjà prise".to_string()))
    );
    assert_eq!(state.take_signal(), None);
    assert!(!state.is_over());

    // Signal Win -> fin de partie (y compris après take_signal).
    state.set_signal(GameSignal::Win(1)).unwrap();
    assert!(state.is_over());
    assert_eq!(state.take_signal(), Some(GameSignal::Win(1)));
    assert!(state.is_over());

    // Signal Draw -> fin de partie.
    let mut draw_state = GameState::new(players()).unwrap();
    draw_state.set_signal(GameSignal::Draw).unwrap();
    assert!(draw_state.is_over());
    assert_eq!(draw_state.take_signal(), Some(GameSignal::Draw));
    assert!(draw_state.is_over());
}

#[test]
fn test_game_state_set_signal_validation() {
    let players = || vec![Player::new("Croix", "X"), Player::new("Rond", "O")];

    // Win hors bornes refusé, sans passer la partie en `over`.
    let mut state = GameState::new(players()).unwrap();
    assert!(state.set_signal(GameSignal::Win(2)).is_err());
    assert!(state.set_signal(GameSignal::Win(usize::MAX)).is_err());
    assert!(!state.is_over());
    assert_eq!(state.take_signal(), None);

    // Impossible d'écraser un signal encore en attente.
    state
        .set_signal(GameSignal::Error("Premier".to_string()))
        .unwrap();
    assert!(
        state
            .set_signal(GameSignal::Error("Second".to_string()))
            .is_err()
    );
    assert!(state.set_signal(GameSignal::Win(0)).is_err());
    assert!(state.set_signal(GameSignal::Draw).is_err());
    assert!(!state.is_over());
    assert_eq!(
        state.take_signal(),
        Some(GameSignal::Error("Premier".to_string()))
    );

    // Signal après Win refusé (avant et après take_signal).
    state.set_signal(GameSignal::Win(0)).unwrap();
    assert!(
        state
            .set_signal(GameSignal::Error("Trop tard".to_string()))
            .is_err()
    );
    assert_eq!(state.take_signal(), Some(GameSignal::Win(0)));
    assert!(state.set_signal(GameSignal::Draw).is_err());
    assert!(state.set_signal(GameSignal::Win(1)).is_err());

    // Signal après Draw refusé (avant et après take_signal).
    let mut draw_state = GameState::new(players()).unwrap();
    draw_state.set_signal(GameSignal::Draw).unwrap();
    assert!(draw_state.set_signal(GameSignal::Win(0)).is_err());
    assert_eq!(draw_state.take_signal(), Some(GameSignal::Draw));
    assert!(
        draw_state
            .set_signal(GameSignal::Error("Trop tard".to_string()))
            .is_err()
    );
}

#[test]
fn test_cell_hash_and_equality() {
    let c1 = Cell::new(1, 2);
    let c2 = Cell::new(1, 2);
    let c3 = Cell::new(2, 1);

    assert_eq!(c1, c2);
    assert_eq!(hash_of(&c1), hash_of(&c2));
    assert_ne!(c1, c3);
}

#[test]
fn test_game_state_advance_turn_noop_when_over() {
    let mut state =
        GameState::new(vec![Player::new("Croix", "X"), Player::new("Rond", "O")]).unwrap();

    state.set_signal(GameSignal::Win(0)).unwrap();
    assert_eq!(state.current_index(), 0);

    state.advance_turn();
    assert_eq!(state.current_index(), 0);
    assert_eq!(state.current().unwrap().name(), "Croix");
}

#[test]
fn test_player_free_properties_and_equality() {
    let mut p1 = Player::new("Rouge", "R");
    let p2 = Player::new("Rouge", "R");

    assert_eq!(p1.get_prop("pos"), None);
    p1.set_prop("pos".to_string(), Value::Int(12));
    assert_eq!(p1.get_prop("pos"), Some(Value::Int(12)));

    // Les propriétés libres ne changent pas l'identité du joueur en tant que pièce.
    assert_eq!(p1, p2);
    assert_eq!(hash_of(&p1), hash_of(&p2));
}

#[test]
fn test_game_state_empty_and_register_players_once() {
    let mut state = GameState::empty();
    assert!(!state.has_players());
    assert!(state.current().is_none());
    assert!(state.current_mut().is_none());
    assert!(state.current_handle().is_err());

    let p1 = Rc::new(RefCell::new(Player::new("Rouge", "R")));
    let p2 = Rc::new(RefCell::new(Player::new("Bleu", "B")));

    state
        .register_players(vec![Rc::clone(&p1), Rc::clone(&p2)])
        .unwrap();
    assert!(state.has_players());
    assert_eq!(state.current().unwrap().name(), "Rouge");
    assert!(Rc::ptr_eq(&state.current_handle().unwrap(), &p1));

    // Un second enregistrement doit être refusé.
    let err = state.register_players(vec![Rc::clone(&p1)]).unwrap_err();
    assert!(err.message.contains("already"));
}
