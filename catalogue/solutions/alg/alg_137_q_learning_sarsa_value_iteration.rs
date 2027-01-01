//! Tabular value iteration, Q-learning and SARSA on a deterministic gridworld.

use std::collections::{BTreeSet, VecDeque};

pub const ACTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

#[derive(Debug, Clone)]
pub struct GridWorld {
    pub rows: usize,
    pub cols: usize,
    pub goal: usize,
    pub walls: BTreeSet<usize>,
    pub gamma: f64,
}

impl GridWorld {
    pub fn new(rows: usize, cols: usize, goal: usize) -> Self {
        assert!(rows > 0 && cols > 0 && goal < rows * cols);
        Self { rows, cols, goal, walls: BTreeSet::new(), gamma: 0.95 }
    }
    pub fn n_states(&self) -> usize { self.rows * self.cols }
    pub fn add_wall(&mut self, state: usize) { assert!(state < self.n_states() && state != self.goal); self.walls.insert(state); }
    pub fn is_wall(&self, state: usize) -> bool { self.walls.contains(&state) }
    pub fn step(&self, state: usize, action: usize) -> (usize, f64, bool) {
        let (dr, dc) = ACTIONS[action % 4];
        let r = (state / self.cols) as isize + dr;
        let c = (state % self.cols) as isize + dc;
        let mut next = state;
        if r >= 0 && r < self.rows as isize && c >= 0 && c < self.cols as isize {
            let cand = r as usize * self.cols + c as usize;
            if !self.walls.contains(&cand) { next = cand; }
        }
        if next == self.goal { (next, 0.0, true) } else { (next, -1.0, false) }
    }
    pub fn valid_actions(&self, state: usize) -> Vec<usize> {
        (0..4).filter(|&a| {
            let (dr, dc) = ACTIONS[a];
            let r = (state / self.cols) as isize + dr;
            let c = (state % self.cols) as isize + dc;
            r >= 0 && r < self.rows as isize && c >= 0 && c < self.cols as isize
                && !self.walls.contains(&(r as usize * self.cols + c as usize))
        }).collect()
    }
}

pub fn value_iteration(env: &GridWorld, theta: f64, max_iter: usize) -> Vec<f64> {
    let n = env.n_states();
    let mut v = vec![0.0; n];
    for _ in 0..max_iter {
        let mut delta = 0.0f64;
        let mut next_v = v.clone();
        for s in 0..n {
            if s == env.goal { next_v[s] = 0.0; continue; }
            let mut best = f64::NEG_INFINITY;
            for a in 0..4 {
                let (ns, r, done) = env.step(s, a);
                let val = r + if done { 0.0 } else { env.gamma * v[ns] };
                if val > best { best = val; }
            }
            delta = delta.max((best - v[s]).abs());
            next_v[s] = best;
        }
        v = next_v;
        if delta < theta { break; }
    }
    v
}

pub fn best_policy(env: &GridWorld, values: &[f64]) -> Vec<usize> {
    let mut policy = vec![0usize; env.n_states()];
    for s in 0..env.n_states() {
        if s == env.goal { continue; }
        let mut best_a = 0;
        let mut best_val = f64::NEG_INFINITY;
        for a in 0..4 {
            let (ns, r, done) = env.step(s, a);
            let val = r + if done { 0.0 } else { env.gamma * values[ns] };
            if val > best_val + 1e-12 { best_val = val; best_a = a; }
        }
        policy[s] = best_a;
    }
    policy
}

pub fn greedy_rollout(env: &GridWorld, policy: &[usize], start: usize, max_steps: usize) -> Option<usize> {
    let mut s = start;
    for step in 0..max_steps {
        if s == env.goal { return Some(step); }
        let (ns, _, done) = env.step(s, policy[s]);
        s = ns;
        if done { return Some(step + 1); }
    }
    if s == env.goal { Some(max_steps) } else { None }
}

pub fn shortest_path_len(env: &GridWorld, start: usize) -> Option<usize> {
    if start == env.goal { return Some(0); }
    let mut dist = vec![usize::MAX; env.n_states()];
    let mut q = VecDeque::new();
    dist[start] = 0;
    q.push_back(start);
    while let Some(s) = q.pop_front() {
        for a in 0..4 {
            let (ns, _, _) = env.step(s, a);
            if ns != s && dist[ns] == usize::MAX {
                dist[ns] = dist[s] + 1;
                if ns == env.goal { return Some(dist[ns]); }
                q.push_back(ns);
            }
        }
    }
    None
}

#[derive(Debug, Clone)]
struct Lcg { state: u64 }
impl Lcg {
    fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) | 1 } }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
    fn f64(&mut self) -> f64 { (self.next() as f64) / ((1u64 << 53) as f64) }
}

fn eps_greedy(q: &[Vec<f64>], state: usize, epsilon: f64, rng: &mut Lcg) -> usize {
    if rng.f64() < epsilon { (rng.next() as usize) % 4 } else {
        let mut best = 0;
        for a in 1..4 { if q[state][a] > q[state][best] { best = a; } }
        best
    }
}

pub fn q_learning(env: &GridWorld, start: usize, episodes: usize, alpha: f64, gamma: f64, epsilon: f64, seed: u64) -> Vec<Vec<f64>> {
    let n = env.n_states();
    let mut q = vec![vec![0.0; 4]; n];
    let mut rng = Lcg::new(seed);
    for _ in 0..episodes {
        let mut s = start;
        for _ in 0..200 {
            if s == env.goal { break; }
            let a = eps_greedy(&q, s, epsilon, &mut rng);
            let (ns, r, done) = env.step(s, a);
            let next_best = if done { 0.0 } else { (0..4).map(|aa| q[ns][aa]).fold(f64::NEG_INFINITY, f64::max) };
            q[s][a] += alpha * (r + gamma * next_best - q[s][a]);
            if done { break; }
            s = ns;
        }
    }
    q
}

pub fn sarsa(env: &GridWorld, start: usize, episodes: usize, alpha: f64, gamma: f64, epsilon: f64, seed: u64) -> Vec<Vec<f64>> {
    let n = env.n_states();
    let mut q = vec![vec![0.0; 4]; n];
    let mut rng = Lcg::new(seed);
    for _ in 0..episodes {
        let mut s = start;
        let mut a = eps_greedy(&q, s, epsilon, &mut rng);
        for _ in 0..200 {
            if s == env.goal { break; }
            let (ns, r, done) = env.step(s, a);
            let (na, target) = if done {
                (0usize, r)
            } else {
                let na = eps_greedy(&q, ns, epsilon, &mut rng);
                (na, r + gamma * q[ns][na])
            };
            q[s][a] += alpha * (target - q[s][a]);
            if done { break; }
            s = ns;
            a = na;
        }
    }
    q
}

pub fn greedy_policy_from_q(q: &[Vec<f64>]) -> Vec<usize> {
    q.iter().map(|row| {
        let mut best = 0;
        for a in 1..row.len() { if row[a] > row[best] { best = a; } }
        best
    }).collect()
}
