//! Seeded simulated annealing and a binary genetic algorithm metaheuristic.

#[derive(Debug, Clone)]
pub struct Rng { state: u64 }
impl Rng {
    pub fn new(seed: u64) -> Self { Self { state: seed ^ 0x9e3779b97f4a7c15 } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn next_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn usize(&mut self, bound: usize) -> usize { (self.next_u64() as usize) % bound.max(1) }
}

pub fn simulated_annealing<F: Fn(&[usize]) -> f64>(
    n: usize, cost: F, iters: usize, seed: u64, t_start: f64, t_end: f64,
) -> (Vec<usize>, f64) {
    let mut rng = Rng::new(seed);
    let mut cur: Vec<usize> = (0..n).collect();
    let mut cur_cost = cost(&cur);
    let mut best = cur.clone();
    let mut best_cost = cur_cost;
    for iter in 0..iters {
        let frac = iter as f64 / iters.max(1) as f64;
        let temp = t_start * (t_end / t_start.max(1e-12)).powf(frac);
        if n < 2 { break; }
        let i = rng.usize(n);
        let mut j = rng.usize(n);
        if i == j { j = (j + 1) % n; }
        cur.swap(i, j);
        let cand_cost = cost(&cur);
        let delta = cand_cost - cur_cost;
        if delta <= 0.0 || rng.next_f64() < (-delta / temp.max(1e-12)).exp() {
            cur_cost = cand_cost;
            if cand_cost < best_cost { best_cost = cand_cost; best = cur.clone(); }
        } else {
            cur.swap(i, j);
        }
    }
    (best, best_cost)
}

pub fn genetic_algorithm<F: Fn(&[u8]) -> f64>(
    pop_size: usize, genome_len: usize, generations: usize, seed: u64, fitness: F,
) -> (Vec<u8>, f64) {
    let mut rng = Rng::new(seed);
    let mut pop: Vec<Vec<u8>> = (0..pop_size)
        .map(|_| (0..genome_len).map(|_| (rng.next_u64() & 1) as u8).collect())
        .collect();
    let mut scores: Vec<f64> = pop.iter().map(|g| fitness(g)).collect();
    for _ in 0..generations {
        let mut next = Vec::with_capacity(pop_size);
        // Elitism: carry the best two genomes unchanged.
        let mut order: Vec<usize> = (0..pop_size).collect();
        order.sort_by(|&a, &b| scores[b].partial_cmp(&scores[a]).unwrap());
        next.push(pop[order[0]].clone());
        if pop_size > 1 { next.push(pop[order[1]].clone()); }
        while next.len() < pop_size {
            let a = tournament(&pop, &scores, &mut rng);
            let b = tournament(&pop, &scores, &mut rng);
            let mut child = Vec::with_capacity(genome_len);
            let cut = if genome_len > 0 { rng.usize(genome_len + 1) } else { 0 };
            for i in 0..genome_len { child.push(if i < cut { pop[a][i] } else { pop[b][i] }); }
            if genome_len > 0 && rng.next_f64() < 0.05 { child[rng.usize(genome_len)] ^= 1; }
            next.push(child);
        }
        pop = next;
        scores = pop.iter().map(|g| fitness(g)).collect();
    }
    let mut best = 0;
    for i in 1..pop.len() { if scores[i] > scores[best] { best = i; } }
    (pop[best].clone(), scores[best])
}

fn tournament(pop: &[Vec<u8>], scores: &[f64], rng: &mut Rng) -> usize {
    let mut best = rng.usize(pop.len());
    for _ in 0..2 {
        let c = rng.usize(pop.len());
        if scores[c] > scores[best] { best = c; }
    }
    best
}
