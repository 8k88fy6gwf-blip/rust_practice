//! Lattice Boltzmann D2Q9 solver with BGK collision and periodic streaming.

pub const EX: [i32; 9] = [0, 1, 0, -1, 0, 1, -1, -1, 1];
pub const EY: [i32; 9] = [0, 0, 1, 0, -1, 1, 1, -1, -1];
pub const W: [f64; 9] = [4.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0,
    1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0];

pub fn equilibrium(rho: f64, ux: f64, uy: f64) -> [f64; 9] {
    let mut feq = [0.0; 9];
    let u2 = ux * ux + uy * uy;
    for i in 0..9 {
        let eu = EX[i] as f64 * ux + EY[i] as f64 * uy;
        feq[i] = W[i] * rho * (1.0 + 3.0 * eu + 4.5 * eu * eu - 1.5 * u2);
    }
    feq
}

#[derive(Debug, Clone)]
pub struct Lbm {
    pub nx: usize,
    pub ny: usize,
    pub f: Vec<[f64; 9]>,
}

impl Lbm {
    pub fn new(nx: usize, ny: usize, rho: f64, ux: f64, uy: f64) -> Self {
        assert!(nx > 0 && ny > 0);
        Self { nx, ny, f: vec![equilibrium(rho, ux, uy); nx * ny] }
    }
    fn idx(&self, x: usize, y: usize) -> usize { (y % self.ny) * self.nx + (x % self.nx) }
    pub fn get(&self, x: usize, y: usize) -> &[f64; 9] { &self.f[self.idx(x, y)] }
    pub fn set_equilibrium(&mut self, x: usize, y: usize, rho: f64, ux: f64, uy: f64) {
        let i = self.idx(x, y);
        self.f[i] = equilibrium(rho, ux, uy);
    }
    pub fn macroscopic(&self, x: usize, y: usize) -> (f64, f64, f64) {
        let f = self.get(x, y);
        let rho: f64 = f.iter().sum();
        let jx: f64 = (0..9).map(|i| f[i] * EX[i] as f64).sum();
        let jy: f64 = (0..9).map(|i| f[i] * EY[i] as f64).sum();
        (rho, jx / rho, jy / rho)
    }
    pub fn total_mass(&self) -> f64 {
        self.f.iter().map(|c| c.iter().sum::<f64>()).sum()
    }
    pub fn total_momentum(&self) -> (f64, f64) {
        let mut px = 0.0;
        let mut py = 0.0;
        for c in &self.f {
            for i in 0..9 {
                px += c[i] * EX[i] as f64;
                py += c[i] * EY[i] as f64;
            }
        }
        (px, py)
    }
    pub fn step(&mut self, omega: f64) {
        assert!(omega > 0.0 && omega < 2.0);
        let mut post = vec![[0.0; 9]; self.nx * self.ny];
        for y in 0..self.ny {
            for x in 0..self.nx {
                let f = *self.get(x, y);
                let rho: f64 = f.iter().sum();
                let (mut ux, mut uy) = (0.0, 0.0);
                for i in 0..9 {
                    ux += f[i] * EX[i] as f64;
                    uy += f[i] * EY[i] as f64;
                }
                ux /= rho; uy /= rho;
                let feq = equilibrium(rho, ux, uy);
                let cell = &mut post[self.idx(x, y)];
                for i in 0..9 { cell[i] = f[i] + omega * (feq[i] - f[i]); }
            }
        }
        let mut streamed = vec![[0.0; 9]; self.nx * self.ny];
        for y in 0..self.ny {
            for x in 0..self.nx {
                let src = &post[self.idx(x, y)];
                for i in 0..9 {
                    let sx = (x as i32 - EX[i] + self.nx as i32) % self.nx as i32;
                    let sy = (y as i32 - EY[i] + self.ny as i32) % self.ny as i32;
                    streamed[self.idx(sx as usize, sy as usize)][i] = src[i];
                }
            }
        }
        self.f = streamed;
    }
    pub fn step_n(&mut self, omega: f64, steps: usize) {
        for _ in 0..steps { self.step(omega); }
    }
}
