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
        if x == 0 {
            x = 0x9e37_79b9_7f4a_7c15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Compute the UCB1 score for a child node. Unvisited nodes return `f64::INFINITY`.
pub fn ucb1(value_sum: f64, visits: u64, parent_visits: u64, c: f64) -> f64 {
    if visits == 0 {
        return f64::INFINITY;
    }
    let exploit = value_sum / visits as f64;
    let pv = parent_visits.max(1) as f64;
    let explore = c * (pv.ln() / visits as f64).sqrt();
    exploit + explore
}

/// Run `iterations` of Selection, Expansion, Random Playout, and Backpropagation
/// and return the most-visited legal move from `root_state`.
pub fn mcts_search<G: GameState>(
    root_state: &G,
    iterations: usize,
    exploration: f64,
    seed: u64,
) -> Option<G::Move> {
    if root_state.outcome().is_some() {
        return None;
    }
    let initial_moves = root_state.legal_moves();
    if initial_moves.is_empty() {
        return None;
    }
    if initial_moves.len() == 1 {
        return Some(initial_moves[0]);
    }

    let root_player_prev = 1 - root_state.current_player();
    let mut arena: Vec<Node<G::Move>> = vec![Node {
        parent: None,
        incoming_move: None,
        player_who_moved: root_player_prev,
        visits: 0,
        value_sum: 0.0,
        children: Vec::new(),
        untried_moves: initial_moves,
    }];
    let mut rng = Rng(seed.max(1));

    for _ in 0..iterations {
        let mut node_idx = 0usize;
        let mut state = root_state.clone();

        // 1. Selection
        while arena[node_idx].untried_moves.is_empty() && !arena[node_idx].children.is_empty() {
            let parent_visits = arena[node_idx].visits;
            let mut best_child = arena[node_idx].children[0];
            let mut best_score = f64::NEG_INFINITY;
            for &child_idx in &arena[node_idx].children {
                let ch = &arena[child_idx];
                let score = ucb1(ch.value_sum, ch.visits, parent_visits, exploration);
                if score > best_score {
                    best_score = score;
                    best_child = child_idx;
                }
            }
            let mv = arena[best_child].incoming_move.expect("child has move");
            state = state.apply(mv);
            node_idx = best_child;
        }

        // 2. Expansion
        if state.outcome().is_none() && !arena[node_idx].untried_moves.is_empty() {
            let pick = (rng.next_u64() as usize) % arena[node_idx].untried_moves.len();
            let mv = arena[node_idx].untried_moves.swap_remove(pick);
            let mover = state.current_player();
            state = state.apply(mv);
            let next_moves = if state.outcome().is_some() {
                Vec::new()
            } else {
                state.legal_moves()
            };
            let child_idx = arena.len();
            arena.push(Node {
                parent: Some(node_idx),
                incoming_move: Some(mv),
                player_who_moved: mover,
                visits: 0,
                value_sum: 0.0,
                children: Vec::new(),
                untried_moves: next_moves,
            });
            arena[node_idx].children.push(child_idx);
            node_idx = child_idx;
        }

        // 3. Simulation (random playout)
        let mut sim_state = state;
        let outcome = loop {
            if let Some(o) = sim_state.outcome() {
                break o;
            }
            let moves = sim_state.legal_moves();
            if moves.is_empty() {
                break Outcome::Draw;
            }
            let idx = (rng.next_u64() as usize) % moves.len();
            sim_state = sim_state.apply(moves[idx]);
        };

        // 4. Backpropagation
        let mut cursor = Some(node_idx);
        while let Some(idx) = cursor {
            let n = &mut arena[idx];
            n.visits += 1;
            let reward = match outcome {
                Outcome::Draw => 0.5,
                Outcome::Win(winner) if winner == n.player_who_moved => 1.0,
                Outcome::Win(_) => 0.0,
            };
            n.value_sum += reward;
            cursor = n.parent;
        }
    }

    arena[0]
        .children
        .iter()
        .max_by_key(|&&c| arena[c].visits)
        .and_then(|&c| arena[c].incoming_move)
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

const WIN_LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

impl GameState for TicTacToe {
    type Move = usize;

    fn current_player(&self) -> usize {
        self.turn
    }

    fn legal_moves(&self) -> Vec<Self::Move> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        (0..9).filter(|&i| self.board[i].is_none()).collect()
    }

    fn apply(&self, mv: Self::Move) -> Self {
        let mut next = self.clone();
        assert!(next.board[mv].is_none(), "illegal move");
        next.board[mv] = Some(self.turn);
        next.turn = 1 - self.turn;
        next
    }

    fn outcome(&self) -> Option<Outcome> {
        for &[a, b, c] in &WIN_LINES {
            if let (Some(p), Some(q), Some(r)) = (self.board[a], self.board[b], self.board[c]) {
                if p == q && q == r {
                    return Some(Outcome::Win(p));
                }
            }
        }
        if self.board.iter().all(|c| c.is_some()) {
            Some(Outcome::Draw)
        } else {
            None
        }
    }
}
