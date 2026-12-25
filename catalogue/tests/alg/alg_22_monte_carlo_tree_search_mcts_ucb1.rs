#[test]
fn ucb1_prefers_unvisited_and_balances_explore_exploit() {
    assert!(ucb1(0.0, 0, 10, 1.41).is_infinite());
    let hi_win = ucb1(9.0, 10, 100, 1.0);
    let low_visits = ucb1(1.0, 2, 100, 1.0);
    assert!(low_visits > hi_win);
}

#[test]
fn mcts_takes_immediate_winning_move() {
    // X to move: has 0 and 1, needs 2 to win immediately.
    let state = TicTacToe {
        board: [
            Some(0), Some(0), None,
            Some(1), Some(1), None,
            None, None, None,
        ],
        turn: 0,
    };
    let mv = mcts_search(&state, 400, 1.41, 42).expect("move");
    assert_eq!(mv, 2);
}

#[test]
fn mcts_blocks_opponent_immediate_win() {
    // O (1) to move: X threatens 2 (has 0 and 1).
    let state = TicTacToe {
        board: [
            Some(0), Some(0), None,
            Some(1), None, None,
            None, None, None,
        ],
        turn: 1,
    };
    let mv = mcts_search(&state, 800, 1.41, 7).expect("move");
    assert_eq!(mv, 2);
}

#[test]
fn mcts_returns_none_on_terminal_state() {
    let won = TicTacToe {
        board: [
            Some(0), Some(0), Some(0),
            Some(1), Some(1), None,
            None, None, None,
        ],
        turn: 1,
    };
    assert_eq!(won.outcome(), Some(Outcome::Win(0)));
    assert_eq!(mcts_search(&won, 100, 1.41, 1), None);
}
