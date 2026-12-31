//! Stage 1 — Classical AI search: BFS, A* on a grid, and minimax with alpha-beta.
//!
//! Before gradient descent, "AI" meant search. These three algorithms are still
//! the backbone of planners, game engines, and tool-using agents (tree search over
//! reasoning steps is the same loop with a learned heuristic).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Shortest path (fewest edges) in an unweighted directed graph, as node indices.
pub fn bfs_shortest_path(adj: &[Vec<usize>], start: usize, goal: usize) -> Option<Vec<usize>> {
    if start >= adj.len() || goal >= adj.len() {
        return None;
    }
    let mut parent = vec![usize::MAX; adj.len()];
    let mut seen = vec![false; adj.len()];
    let mut queue = VecDeque::new();
    seen[start] = true;
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        if u == goal {
            break;
        }
        for &v in &adj[u] {
            if v < adj.len() && !seen[v] {
                seen[v] = true;
                parent[v] = u;
                queue.push_back(v);
            }
        }
    }
    if !seen[goal] {
        return None;
    }
    let mut path = vec![goal];
    let mut cur = goal;
    while cur != start {
        cur = parent[cur];
        path.push(cur);
    }
    path.reverse();
    Some(path)
}

/// 4-connected grid A*: `0` = open, `1` = wall. Returns `(cost, path)` with
/// Manhattan heuristic (admissible for 4-way unit-cost movement).
pub fn astar_grid(
    grid: &[Vec<u8>],
    start: (usize, usize),
    goal: (usize, usize),
) -> Option<(usize, Vec<(usize, usize)>)> {
    let rows = grid.len();
    if rows == 0 {
        return None;
    }
    let cols = grid[0].len();
    let (sr, sc) = start;
    let (gr, gc) = goal;
    let open = |r: usize, c: usize| r < rows && c < cols && c < grid[r].len() && grid[r][c] == 0;
    if !open(sr, sc) || !open(gr, gc) {
        return None;
    }
    let heuristic = |r: usize, c: usize| {
        (r as isize - gr as isize).unsigned_abs() + (c as isize - gc as isize).unsigned_abs()
    };
    let idx = |r: usize, c: usize| r * cols + c;
    let mut dist = vec![usize::MAX; rows * cols];
    let mut parent = vec![usize::MAX; rows * cols];
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();
    let start_idx = idx(sr, sc);
    dist[start_idx] = 0;
    heap.push(Reverse((heuristic(sr, sc), start_idx)));

    while let Some(Reverse((_f, u))) = heap.pop() {
        let (r, c) = (u / cols, u % cols);
        if (r, c) == (gr, gc) {
            break;
        }
        for (dr, dc) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if !open(nr, nc) {
                continue;
            }
            let v = idx(nr, nc);
            let next_dist = dist[u] + 1;
            if next_dist < dist[v] {
                dist[v] = next_dist;
                parent[v] = u;
                heap.push(Reverse((next_dist + heuristic(nr, nc), v)));
            }
        }
    }

    let goal_idx = idx(gr, gc);
    if dist[goal_idx] == usize::MAX {
        return None;
    }
    let mut path = Vec::new();
    let mut cur = goal_idx;
    loop {
        path.push((cur / cols, cur % cols));
        if cur == start_idx {
            break;
        }
        cur = parent[cur];
    }
    path.reverse();
    Some((dist[goal_idx], path))
}

/// Tic-tac-toe helper: `1` = X, `-1` = O, `0` = empty.
pub fn tic_tac_toe_winner(board: &[i8; 9]) -> Option<i8> {
    const LINES: [[usize; 3]; 8] = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];
    for line in LINES {
        let a = board[line[0]];
        if a != 0 && a == board[line[1]] && a == board[line[2]] {
            return Some(a);
        }
    }
    None
}

fn terminal_score(board: &[i8; 9]) -> Option<i32> {
    if let Some(winner) = tic_tac_toe_winner(board) {
        let moves = board.iter().filter(|&&x| x != 0).count() as i32;
        return Some(if winner == 1 { 100 - moves } else { -(100 - moves) });
    }
    if board.iter().all(|&x| x != 0) {
        return Some(0);
    }
    None
}

fn minimax(board: &mut [i8; 9], to_move: i8, mut alpha: i32, mut beta: i32) -> i32 {
    if let Some(score) = terminal_score(board) {
        return score;
    }
    if to_move == 1 {
        let mut best = i32::MIN / 2;
        for i in 0..9 {
            if board[i] != 0 {
                continue;
            }
            board[i] = 1;
            let score = minimax(board, -1, alpha, beta);
            board[i] = 0;
            best = best.max(score);
            alpha = alpha.max(best);
            if beta <= alpha {
                break;
            }
        }
        best
    } else {
        let mut best = i32::MAX / 2;
        for i in 0..9 {
            if board[i] != 0 {
                continue;
            }
            board[i] = -1;
            let score = minimax(board, 1, alpha, beta);
            board[i] = 0;
            best = best.min(score);
            beta = beta.min(best);
            if beta <= alpha {
                break;
            }
        }
        best
    }
}

/// Best move for `player` (`1` or `-1`) under optimal play. `None` if the game is over.
pub fn best_move(board: &[i8; 9], player: i8) -> Option<usize> {
    if tic_tac_toe_winner(board).is_some() || board.iter().all(|&x| x != 0) {
        return None;
    }
    let maximizing = player == 1;
    let mut best_score = if maximizing { i32::MIN / 2 } else { i32::MAX / 2 };
    let mut best_idx = None;
    for i in 0..9 {
        if board[i] != 0 {
            continue;
        }
        let mut next = *board;
        next[i] = player;
        let score = minimax(&mut next, -player, i32::MIN / 2, i32::MAX / 2);
        let better = if maximizing {
            score > best_score
        } else {
            score < best_score
        };
        if better {
            best_score = score;
            best_idx = Some(i);
        }
    }
    best_idx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_returns_a_shortest_path_and_handles_unreachable() {
        // 0 -> 1 -> 3 -> 4 is the only 3-hop route; direct edges from 0 are 1 and 2.
        let adj = vec![vec![1, 2], vec![3], vec![1], vec![4], vec![]];
        assert_eq!(bfs_shortest_path(&adj, 0, 4), Some(vec![0, 1, 3, 4]));
        assert_eq!(bfs_shortest_path(&adj, 4, 0), None);
        assert_eq!(bfs_shortest_path(&adj, 2, 2), Some(vec![2]));
        assert_eq!(bfs_shortest_path(&adj, 0, 99), None);
    }

    #[test]
    fn astar_routes_around_walls_and_reports_no_path() {
        let grid = vec![
            vec![0, 0, 0],
            vec![0, 1, 0],
            vec![0, 0, 0],
        ];
        let (cost, path) = astar_grid(&grid, (0, 0), (2, 2)).unwrap();
        assert_eq!(cost, 4);
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(2, 2)));
        assert!(path.iter().all(|&(r, c)| grid[r][c] == 0));

        let blocked = vec![
            vec![0, 1, 0],
            vec![0, 1, 0],
            vec![0, 1, 0],
        ];
        assert!(astar_grid(&blocked, (0, 0), (0, 2)).is_none());
        assert!(astar_grid(&grid, (0, 0), (1, 1)).is_none());
    }

    #[test]
    fn tic_tac_toe_minimax_takes_wins_and_blocks_threats() {
        // X has two in the top row; immediate win at index 2.
        let x_win = [1, 1, 0, -1, 0, 0, -1, 0, 0];
        assert_eq!(best_move(&x_win, 1), Some(2));

        // X threatens the top row; O must block at index 2.
        let o_block = [1, 1, 0, 0, -1, 0, 0, 0, 0];
        assert_eq!(best_move(&o_block, -1), Some(2));

        // Full board or existing winner has no move.
        let draw = [1, -1, 1, 1, -1, -1, -1, 1, 1];
        assert_eq!(best_move(&draw, 1), None);
        assert_eq!(tic_tac_toe_winner(&draw), None);
        let won = [1, 1, 1, -1, -1, 0, 0, 0, 0];
        assert_eq!(tic_tac_toe_winner(&won), Some(1));
        assert_eq!(best_move(&won, -1), None);
    }
}
