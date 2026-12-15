use super::*;

#[test]
fn test_new_board_is_empty() {
    let board: Board<char> = Board::new(6, 7).unwrap();

    assert_eq!(board.height(), 6);
    assert_eq!(board.width(), 7);
    assert!(!board.is_full());
    assert_eq!(board.get(0, 0).unwrap(), None);
    assert_eq!(board.get(5, 6).unwrap(), None);
}

#[test]
fn test_new_board_rejects_zero_and_overflow_dimensions() {
    assert!(Board::<char>::new(0, 5).is_err());
    assert!(Board::<char>::new(5, 0).is_err());
    assert!(Board::<char>::new(0, 0).is_err());

    // Dépassement de multiplication et très grandes dimensions gérés sans panic.
    assert!(Board::<char>::new(usize::MAX, 2).is_err());
    assert!(Board::<char>::new(usize::MAX / 2, 2).is_err());
    assert!(Board::<char>::new(usize::MAX, 1).is_err());
}

#[test]
fn test_inside_bounds() {
    let board: Board<char> = Board::new(3, 4).unwrap();

    assert!(board.inside(0, 0));
    assert!(board.inside(2, 3));
    assert!(!board.inside(3, 0));
    assert!(!board.inside(0, 4));
    assert!(!board.inside(3, 4));
}

#[test]
fn test_get_and_set_valid_and_out_of_bounds() {
    let mut board = Board::new(3, 3).unwrap();

    board.set(1, 2, Some('X')).unwrap();
    assert_eq!(board.get(1, 2).unwrap(), Some(&'X'));
    assert_eq!(board.get(0, 0).unwrap(), None);

    // Remplacement sur une case déjà occupée.
    board.set(1, 2, Some('O')).unwrap();
    assert_eq!(board.get(1, 2).unwrap(), Some(&'O'));

    let get_err = board.get(3, 0).unwrap_err();
    assert!(get_err.message.contains("(3, 0)"));

    let set_err = board.set(0, 3, Some('O')).unwrap_err();
    assert!(set_err.message.contains("(0, 3)"));
}

#[test]
fn test_set_none_clears_cell_and_updates_queries() {
    let mut board = Board::new(2, 3).unwrap();

    // Remplit entièrement le plateau avec un alignement de 3 sur la ligne 0.
    for row in 0..2 {
        for col in 0..3 {
            board.set(row, col, Some('X')).unwrap();
        }
    }
    assert!(board.is_full());
    assert!(board.is_column_full(1));
    assert_eq!(board.top(1).unwrap(), Some(Cell::new(0, 1)));
    assert!(board.aligned(&Cell::new(0, 0), 3));

    // Vide (0, 1) : plus plein, colonne 1 plus pleine, top descend à (1, 1), alignement cassé.
    board.set(0, 1, None).unwrap();
    assert_eq!(board.get(0, 1).unwrap(), None);
    assert!(!board.is_full());
    assert!(!board.is_column_full(1));
    assert_eq!(board.top(1).unwrap(), Some(Cell::new(1, 1)));
    assert!(!board.aligned(&Cell::new(0, 0), 3));
    assert!(!board.aligned(&Cell::new(0, 1), 2));

    // Vide la dernière case de la colonne 1 : top renvoie None.
    board.set(1, 1, None).unwrap();
    assert_eq!(board.top(1).unwrap(), None);
}

#[test]
fn test_top_empty_filled_and_out_of_bounds() {
    let mut board = Board::new(6, 7).unwrap();

    assert_eq!(board.top(3).unwrap(), None);

    board.set(5, 3, Some('R')).unwrap();
    assert_eq!(board.top(3).unwrap(), Some(Cell::new(5, 3)));

    board.set(4, 3, Some('J')).unwrap();
    assert_eq!(board.top(3).unwrap(), Some(Cell::new(4, 3)));

    let err = board.top(7).unwrap_err();
    assert!(err.message.contains("7"));
}

#[test]
fn test_top_with_gap_returns_highest_occupied_cell() {
    let mut board = Board::new(6, 4).unwrap();

    board.set(5, 2, Some('R')).unwrap();
    board.set(1, 2, Some('J')).unwrap();

    assert_eq!(board.top(2).unwrap(), Some(Cell::new(1, 2)));
}

#[test]
fn test_is_column_full() {
    let mut board = Board::new(3, 2).unwrap();

    assert!(!board.is_column_full(0));
    assert!(!board.is_column_full(2));

    // Une case en haut seule ne suffit pas à rendre la colonne pleine.
    board.set(0, 0, Some('X')).unwrap();
    assert!(!board.is_column_full(0));

    board.set(1, 0, Some('O')).unwrap();
    board.set(2, 0, Some('X')).unwrap();
    assert!(board.is_column_full(0));
    assert!(!board.is_column_full(1));
}

#[test]
fn test_is_full() {
    let mut board = Board::new(2, 2).unwrap();

    board.set(0, 0, Some('X')).unwrap();
    board.set(0, 1, Some('O')).unwrap();
    board.set(1, 0, Some('X')).unwrap();
    assert!(!board.is_full());

    board.set(1, 1, Some('O')).unwrap();
    assert!(board.is_full());
}

#[test]
fn test_aligned_horizontal() {
    let mut board = Board::new(3, 5).unwrap();
    board.set(1, 1, Some('X')).unwrap();
    board.set(1, 2, Some('X')).unwrap();
    board.set(1, 3, Some('X')).unwrap();

    assert!(board.aligned(&Cell::new(1, 1), 3));
    assert!(board.aligned(&Cell::new(1, 2), 3));
    assert!(!board.aligned(&Cell::new(1, 2), 4));
}

#[test]
fn test_aligned_vertical() {
    let mut board = Board::new(5, 3).unwrap();
    board.set(1, 2, Some('O')).unwrap();
    board.set(2, 2, Some('O')).unwrap();
    board.set(3, 2, Some('O')).unwrap();
    board.set(4, 2, Some('O')).unwrap();

    assert!(board.aligned(&Cell::new(1, 2), 4));
    assert!(board.aligned(&Cell::new(3, 2), 4));
    assert!(!board.aligned(&Cell::new(3, 2), 5));
}

#[test]
fn test_aligned_diagonals() {
    let mut board = Board::new(5, 5).unwrap();
    // Diagonale NO-SE.
    board.set(0, 0, Some('X')).unwrap();
    board.set(1, 1, Some('X')).unwrap();
    board.set(2, 2, Some('X')).unwrap();
    board.set(3, 3, Some('X')).unwrap();

    assert!(board.aligned(&Cell::new(0, 0), 4));
    assert!(board.aligned(&Cell::new(2, 2), 4));
    assert!(!board.aligned(&Cell::new(2, 2), 5));

    // Diagonale SO-NE.
    let mut board2 = Board::new(5, 5).unwrap();
    board2.set(4, 0, Some('O')).unwrap();
    board2.set(3, 1, Some('O')).unwrap();
    board2.set(2, 2, Some('O')).unwrap();
    board2.set(1, 3, Some('O')).unwrap();

    assert!(board2.aligned(&Cell::new(4, 0), 4));
    assert!(board2.aligned(&Cell::new(2, 2), 4));
    assert!(!board2.aligned(&Cell::new(2, 2), 5));
}

#[test]
fn test_aligned_through_middle_of_five() {
    let mut board = Board::new(5, 5).unwrap();
    for col in 0..5 {
        board.set(2, col, Some('R')).unwrap();
    }

    // La case donnée est au milieu des 5 pièces : on compte bien des deux côtés.
    assert!(board.aligned(&Cell::new(2, 2), 5));
    assert!(board.aligned(&Cell::new(2, 2), 4));
    assert!(!board.aligned(&Cell::new(2, 2), 6));
}

#[test]
fn test_aligned_interrupted_by_empty_cell() {
    let mut board = Board::new(3, 5).unwrap();
    // Ligne : X X _ X X (une case vide au milieu ne doit pas être sautée).
    board.set(1, 0, Some('X')).unwrap();
    board.set(1, 1, Some('X')).unwrap();
    board.set(1, 3, Some('X')).unwrap();
    board.set(1, 4, Some('X')).unwrap();

    assert!(board.aligned(&Cell::new(1, 1), 2));
    assert!(!board.aligned(&Cell::new(1, 1), 3));
    assert!(!board.aligned(&Cell::new(1, 1), 4));
    assert!(!board.aligned(&Cell::new(1, 3), 3));
}

#[test]
fn test_aligned_edge_cases() {
    let mut board = Board::new(3, 3).unwrap();
    board.set(0, 0, Some('X')).unwrap();
    board.set(0, 1, Some('O')).unwrap();
    board.set(0, 2, Some('X')).unwrap();

    // n <= 1 -> toujours false.
    assert!(!board.aligned(&Cell::new(0, 0), 0));
    assert!(!board.aligned(&Cell::new(0, 0), 1));
    // Pièces différentes interrompent l'alignement.
    assert!(!board.aligned(&Cell::new(0, 0), 2));
    assert!(!board.aligned(&Cell::new(0, 1), 2));
    // Case vide ou hors plateau -> false.
    assert!(!board.aligned(&Cell::new(1, 1), 2));
    assert!(!board.aligned(&Cell::new(5, 5), 2));
}

#[test]
fn test_aligned_with_players_ignores_skip() {
    use super::super::Player;

    let mut board = Board::new(3, 3).unwrap();
    let p1 = Player::new("Croix", "X");
    let mut p1_skipped = Player::new("Croix", "X");
    p1_skipped.skip(2);

    board.set(0, 0, Some(p1.clone())).unwrap();
    board.set(0, 1, Some(p1_skipped)).unwrap();
    board.set(0, 2, Some(p1)).unwrap();

    assert!(board.aligned(&Cell::new(0, 1), 3));
}

#[test]
fn test_render_empty_and_filled_board() {
    let mut board: Board<&str> = Board::new(2, 3).unwrap();
    assert_eq!(
        board.render(|s| (*s).to_string()),
        [
            "    0   1   2",
            "  +---+---+---+",
            "0 | . | . | . |",
            "  +---+---+---+",
            "1 | . | . | . |",
            "  +---+---+---+",
        ]
        .join("\n")
    );

    board.set(0, 0, Some("X")).unwrap();
    board.set(0, 1, Some("O")).unwrap();
    board.set(1, 2, Some("X")).unwrap();
    assert_eq!(
        board.render(|s| (*s).to_string()),
        [
            "    0   1   2",
            "  +---+---+---+",
            "0 | X | O | . |",
            "  +---+---+---+",
            "1 | . | . | X |",
            "  +---+---+---+",
        ]
        .join("\n")
    );
}

#[test]
fn test_render_adapts_column_width_for_wide_cells() {
    let mut board: Board<i64> = Board::new(1, 2).unwrap();
    board.set(0, 0, Some(42)).unwrap();

    assert_eq!(
        board.render(|n| n.to_string()),
        [
            "    0    1",
            "  +----+----+",
            "0 | 42 | .  |",
            "  +----+----+"
        ]
        .join("\n")
    );
}

#[test]
fn test_new_board_rejects_dimensions_above_max_cells() {
    // Plafond explicite : un plateau démesuré échoue au lieu d'être réservé puis rempli.
    assert!(Board::<char>::new(MAX_CELLS + 1, 1).is_err());
    assert!(Board::<char>::new(1_000, 1_001).is_err());
    assert!(Board::<char>::new(MAX_CELLS, 1).is_ok());
}
