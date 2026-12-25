//! ALG-22: Monte Carlo Tree Search (MCTS & UCB1).
//!
//! Pure-`std` arena-allocated MCTS engine over a generic `GameState` trait,
//! plus a complete `TicTacToe` implementation.

/// Outcome of a finished game from player 0's perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Win(usize),
    Draw,
}

/// Minimal game interface required by `Mcts`.
pub trait GameState: Clone {
    type Move: Copy + PartialEq;

    /// Active player index (`0` or `1`).
    fn current_player(&self) -> usize;
    /// All legal moves from this state (empty iff terminal).
    fn legal_moves(&self) -> Vec<Self::Move>;
    /// Apply a legal move and return the successor state.
    fn apply(&self, mv: Self::Move) -> Self;
    /// Return `Some(outcome)` if the game is over.
    fn outcome(&self) -> Option<Outcome>;
}

/// A single node stored inside the flat MCTS arena.
#[derive(Debug, Clone)]
pub struct Node<M> {
    pub parent: Option<usize>,
    pub incoming_move: Option<M>,
    pub player_who_moved: usize,
    pub visits: u64,
    pub value_sum: f64,
    pub children: Vec<usize>,
    pub untried_moves: Vec<M>,
}

/// Deterministic XorShift64 PRNG so simulations are reproducible.
#[derive(Debug, Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Compute the UCB1 score for a child node. Unvisited nodes return `f64::INFINITY`.
pub fn ucb1(value_sum: f64, visits: u64, parent_visits: u64, c: f64) -> f64 {
    let _ = (value_sum, visits, parent_visits, c);
    todo!()
}

/// Run `iterations` of Selection, Expansion, Random Playout, and Backpropagation
/// and return the most-visited legal move from `root_state`.
pub fn mcts_search<G: GameState>(
    root_state: &G,
    iterations: usize,
    exploration: f64,
    seed: u64,
) -> Option<G::Move> {
    let _ = (root_state, iterations, exploration, seed);
    todo!()
}

/// Tic-Tac-Toe state (`0 = X`, `1 = O`, empty cells are `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicTacToe {
    pub board: [Option<usize>; 9],
    pub turn: usize,
}

impl Default for TicTacToe {
    fn default() -> Self {
        Self::new()
    }
}

impl TicTacToe {
    pub fn new() -> Self {
        Self {
            board: [None; 9],
            turn: 0,
        }
    }
}

impl GameState for TicTacToe {
    type Move = usize;

    fn current_player(&self) -> usize {
        todo!()
    }

    fn legal_moves(&self) -> Vec<Self::Move> {
        todo!()
    }

    fn apply(&self, mv: Self::Move) -> Self {
        let _ = mv;
        todo!()
    }

    fn outcome(&self) -> Option<Outcome> {
        todo!()
    }
}
