//! 2D Ising model with Metropolis single-spin updates and Wolff cluster
//! Monte Carlo, plus energy, magnetization and thermodynamic observables.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(2862933555777941757).wrapping_add(3037000493) } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
    pub fn next_f64(&mut self) -> f64 { self.next_u64() as f64 / (1u64 << 53) as f64 }
}

#[derive(Debug, Clone)]
pub struct Ising {
    pub n: usize,
    pub spins: Vec<i8>,
    pub beta: f64,
    pub j: f64,
}

impl Ising {
    pub fn new(n: usize, beta: f64, j: f64) -> Self {
        assert!(n >= 2);
        Self { n, spins: vec![1; n * n], beta, j }
    }
    fn idx(&self, x: usize, y: usize) -> usize { (y % self.n) * self.n + (x % self.n) }
    pub fn get(&self, x: usize, y: usize) -> i8 { self.spins[self.idx(x, y)] }
    pub fn set(&mut self, x: usize, y: usize, s: i8) {
        assert!(s == 1 || s == -1);
        let i = self.idx(x, y); self.spins[i] = s;
    }
    fn neighbor_sum(&self, x: usize, y: usize) -> i32 {
        let left = self.get((x + self.n - 1) % self.n, y) as i32;
        let right = self.get((x + 1) % self.n, y) as i32;
        let up = self.get(x, (y + self.n - 1) % self.n) as i32;
        let down = self.get(x, (y + 1) % self.n) as i32;
        left + right + up + down
    }
    pub fn energy(&self) -> f64 {
        let mut e = 0.0;
        for y in 0..self.n {
            for x in 0..self.n {
                let s = self.get(x, y) as f64;
                let right = self.get((x + 1) % self.n, y) as f64;
                let down = self.get(x, (y + 1) % self.n) as f64;
                e -= self.j * s * (right + down);
            }
        }
        e
    }
    pub fn magnetization(&self) -> f64 {
        self.spins.iter().map(|&s| s as f64).sum::<f64>() / self.spins.len() as f64
    }
    pub fn energy_per_site(&self) -> f64 { self.energy() / self.spins.len() as f64 }

    pub fn metropolis_sweep(&mut self, rng: &mut Lcg) -> usize {
        let n = self.n;
        let mut accepted = 0;
        for _ in 0..n.saturating_mul(n) {
            let x = (rng.next_u64() as usize) % n;
            let y = (rng.next_u64() as usize) % n;
            let s = self.get(x, y) as i32;
            let delta_e = 2.0 * self.j * (s * self.neighbor_sum(x, y)) as f64;
            if delta_e <= 0.0 || rng.next_f64() < (-self.beta * delta_e).exp() {
                let i = self.idx(x, y);
                self.spins[i] = -self.spins[i];
                accepted += 1;
            }
        }
        accepted
    }

    pub fn wolff_step(&mut self, rng: &mut Lcg) -> usize {
        let n = self.n;
        let seed_x = (rng.next_u64() as usize) % n;
        let seed_y = (rng.next_u64() as usize) % n;
        let target = self.get(seed_x, seed_y);
        let p_add = 1.0 - (-2.0 * self.beta * self.j).exp();
        let mut stack = vec![(seed_x, seed_y)];
        let mut cluster: Vec<(usize, usize)> = Vec::new();
        let mut in_cluster = vec![false; n * n];
        let seed_idx = self.idx(seed_x, seed_y);
        in_cluster[seed_idx] = true;
        while let Some((x, y)) = stack.pop() {
            cluster.push((x, y));
            let neighbors = [
                ((x + n - 1) % n, y), ((x + 1) % n, y),
                (x, (y + n - 1) % n), (x, (y + 1) % n),
            ];
            for (nx, ny) in neighbors {
                let idx = self.idx(nx, ny);
                if !in_cluster[idx] && self.spins[idx] == target && rng.next_f64() < p_add {
                    in_cluster[idx] = true;
                    stack.push((nx, ny));
                }
            }
        }
        for &(x, y) in &cluster {
            let idx = self.idx(x, y);
            self.spins[idx] = -self.spins[idx];
        }
        cluster.len()
    }

    pub fn run_metropolis(&mut self, sweeps: usize, seed: u64) -> (f64, f64) {
        let mut rng = Lcg::new(seed);
        let mut e_sum = 0.0;
        let mut m_sum = 0.0;
        for _ in 0..sweeps {
            self.metropolis_sweep(&mut rng);
            e_sum += self.energy();
            m_sum += self.magnetization().abs();
        }
        (e_sum / sweeps.max(1) as f64, m_sum / sweeps.max(1) as f64)
    }

    pub fn run_wolff(&mut self, steps: usize, seed: u64) -> (f64, f64) {
        let mut rng = Lcg::new(seed);
        let mut e_sum = 0.0;
        let mut m_sum = 0.0;
        for _ in 0..steps {
            self.wolff_step(&mut rng);
            e_sum += self.energy();
            m_sum += self.magnetization().abs();
        }
        (e_sum / steps.max(1) as f64, m_sum / steps.max(1) as f64)
    }
}
