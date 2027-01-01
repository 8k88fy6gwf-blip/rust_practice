//! Starter for the D2Q9 Lattice Boltzmann fluid solver.

pub const EX: [i32; 9] = [0, 1, 0, -1, 0, 1, -1, -1, 1];
pub const EY: [i32; 9] = [0, 0, 1, 0, -1, 1, 1, -1, -1];
pub const W: [f64; 9] = [4.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0,
    1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0];

pub fn equilibrium(rho: f64, ux: f64, uy: f64) -> [f64; 9] { todo!() }

#[derive(Debug, Clone)]
pub struct Lbm { pub nx: usize, pub ny: usize, pub f: Vec<[f64; 9]> }
impl Lbm {
    pub fn new(nx: usize, ny: usize, rho: f64, ux: f64, uy: f64) -> Self { todo!() }
    pub fn get(&self, x: usize, y: usize) -> &[f64; 9] { todo!() }
    pub fn set_equilibrium(&mut self, x: usize, y: usize, rho: f64, ux: f64, uy: f64) { todo!() }
    pub fn macroscopic(&self, x: usize, y: usize) -> (f64, f64, f64) { todo!() }
    pub fn total_mass(&self) -> f64 { todo!() }
    pub fn total_momentum(&self) -> (f64, f64) { todo!() }
    pub fn step(&mut self, omega: f64) { todo!() }
    pub fn step_n(&mut self, omega: f64, steps: usize) { todo!() }
}
