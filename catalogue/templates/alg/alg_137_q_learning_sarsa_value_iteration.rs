//! Starter for value iteration, Q-learning and SARSA.
use std::collections::BTreeSet;

pub const ACTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
#[derive(Debug, Clone)]
pub struct GridWorld { pub rows: usize, pub cols: usize, pub goal: usize, pub walls: BTreeSet<usize>, pub gamma: f64 }
impl GridWorld {
    pub fn new(rows: usize, cols: usize, goal: usize) -> Self { todo!() }
    pub fn n_states(&self) -> usize { todo!() }
    pub fn add_wall(&mut self, state: usize) { todo!() }
    pub fn is_wall(&self, state: usize) -> bool { todo!() }
    pub fn step(&self, state: usize, action: usize) -> (usize, f64, bool) { todo!() }
    pub fn valid_actions(&self, state: usize) -> Vec<usize> { todo!() }
}
pub fn value_iteration(env: &GridWorld, theta: f64, max_iter: usize) -> Vec<f64> { todo!() }
pub fn best_policy(env: &GridWorld, values: &[f64]) -> Vec<usize> { todo!() }
pub fn greedy_rollout(env: &GridWorld, policy: &[usize], start: usize, max_steps: usize) -> Option<usize> { todo!() }
pub fn shortest_path_len(env: &GridWorld, start: usize) -> Option<usize> { todo!() }
pub fn q_learning(env: &GridWorld, start: usize, episodes: usize, alpha: f64, gamma: f64, epsilon: f64, seed: u64) -> Vec<Vec<f64>> { todo!() }
pub fn sarsa(env: &GridWorld, start: usize, episodes: usize, alpha: f64, gamma: f64, epsilon: f64, seed: u64) -> Vec<Vec<f64>> { todo!() }
pub fn greedy_policy_from_q(q: &[Vec<f64>]) -> Vec<usize> { todo!() }
