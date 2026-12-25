#[test]
fn duplicate_letter_scoring() {
    // Secret "crane" has one 'e' (index 4); only the exact match at index 4 is Correct.
    // The 'r' at index 2 is Present.
    let res = evaluate_guess("crane", "eerie").unwrap();
    assert_eq!(
        res,
        [
            CellState::Absent,
            CellState::Absent,
            CellState::Present,
            CellState::Absent,
            CellState::Correct,
        ]
    );
}

#[test]
fn game_win_flow_and_display() {
    let mut game = WordleGame::new("RUSTY", 6).unwrap();
    let fb = game.submit("audio").unwrap();
    assert_eq!(fb[1], CellState::Correct);
    assert!(game.eliminated_letters().contains(&'a'));
    assert!(!game.eliminated_letters().contains(&'u'));
    assert_eq!(game.status(), GameStatus::InProgress);

    let win = game.submit("rusty").unwrap();
    assert!(win.iter().all(|&c| c == CellState::Correct));
    assert_eq!(game.status(), GameStatus::Won);
    assert_eq!(game.attempts_used(), 2);
    assert!(format!("{game}").contains("r(G)u(G)s(G)t(G)y(G)"));
    assert_eq!(game.submit("rusty"), Err(WordleError::GameOver));
}

#[test]
fn game_loss_and_length_validation() {
    let mut game = WordleGame::new("crate", 2).unwrap();
    assert_eq!(
        game.submit("hi"),
        Err(WordleError::InvalidLength { expected: 5, got: 2 })
    );
    game.submit("blimp").unwrap();
    game.submit("sound").unwrap();
    assert_eq!(game.status(), GameStatus::Lost);
}
