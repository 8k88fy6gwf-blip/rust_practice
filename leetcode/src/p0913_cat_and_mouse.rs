//! LeetCode 913. Cat and Mouse (Hard)
//!
//! Retrograde analysis on states (mouse, cat, turn). Terminal states are solved
//! first, then a BFS propagates wins/losses backwards while tracking remaining
//! moves; unclassified states are draws. The cat may not enter the hole (0),
//! so those moves are excluded from its degree and transitions.
//! Time O(n^2 + n * E), space O(n^2).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn cat_mouse_game(graph: Vec<Vec<i32>>) -> i32 {
        let n = graph.len();
        if n < 3 {
            return 0;
        }

        // State: (mouse * n + cat) * 2 + turn, where turn 0 = mouse, 1 = cat.
        let total = 2 * n * n;
        let mut result = vec![0i32; total];
        let mut remaining = vec![0usize; total];
        let mut queue = VecDeque::new();

        for mouse in 0..n {
            for cat in 0..n {
                for turn in 0..2 {
                    let id = (mouse * n + cat) * 2 + turn;
                    if mouse == 0 {
                        // The mouse reached the hole.
                        result[id] = 1;
                        queue.push_back(id);
                    } else if mouse == cat {
                        // The cat caught the mouse.
                        result[id] = 2;
                        queue.push_back(id);
                    } else if turn == 0 {
                        remaining[id] = graph[mouse].len();
                    } else {
                        // The cat is not allowed to travel to the hole (node 0).
                        remaining[id] = graph[cat].iter().filter(|&&v| v != 0).count();
                    }
                }
            }
        }

        while let Some(id) = queue.pop_front() {
            let turn = id % 2;
            let pos = id / 2;
            let mouse = pos / n;
            let cat = pos % n;
            let winner = result[id];

            if turn == 0 {
                // Current state is mouse's turn, so predecessors were cat's turn
                // with the cat at a neighbor of its current position. The cat
                // cannot enter the hole, so no cat move ends at node 0.
                if cat == 0 {
                    continue;
                }
                for &prev_cat in &graph[cat] {
                    let prev_cat = prev_cat as usize;
                    if prev_cat == 0 {
                        continue;
                    }
                    let pred = (mouse * n + prev_cat) * 2 + 1;
                    if result[pred] != 0 {
                        continue;
                    }
                    if winner == 2 {
                        result[pred] = 2;
                        queue.push_back(pred);
                    } else {
                        remaining[pred] -= 1;
                        if remaining[pred] == 0 {
                            result[pred] = 1;
                            queue.push_back(pred);
                        }
                    }
                }
            } else {
                // Current state is cat's turn, so predecessors were mouse's turn
                // with the mouse at a neighbor of its current position.
                for &prev_mouse in &graph[mouse] {
                    let prev_mouse = prev_mouse as usize;
                    let pred = (prev_mouse * n + cat) * 2;
                    if result[pred] != 0 {
                        continue;
                    }
                    if winner == 1 {
                        result[pred] = 1;
                        queue.push_back(pred);
                    } else {
                        remaining[pred] -= 1;
                        if remaining[pred] == 0 {
                            result[pred] = 2;
                            queue.push_back(pred);
                        }
                    }
                }
            }
        }

        // Initial state: mouse at 1, cat at 2, mouse to move.
        result[(n + 2) * 2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(rows: &[&[i32]]) -> Vec<Vec<i32>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::cat_mouse_game(graph(&[
                &[2, 5],
                &[3],
                &[0, 4, 5],
                &[1, 4, 5],
                &[2, 3],
                &[0, 2, 3],
            ])),
            0
        );
        assert_eq!(
            Solution::cat_mouse_game(graph(&[&[1, 3], &[0], &[3], &[0, 2]])),
            1
        );
    }

    #[test]
    fn mouse_escapes_immediately() {
        assert_eq!(Solution::cat_mouse_game(graph(&[&[1], &[0, 2], &[1]])), 1);
    }

    #[test]
    fn cat_wins_when_mouse_has_no_escape() {
        // Mouse at 1 can only move to 2, where the cat is waiting.
        assert_eq!(
            Solution::cat_mouse_game(graph(&[&[2], &[2], &[0, 1]])),
            2
        );
    }
}
