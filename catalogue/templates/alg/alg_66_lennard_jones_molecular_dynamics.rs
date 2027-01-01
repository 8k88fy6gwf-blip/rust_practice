//! Starter for Lennard-Jones molecular dynamics and thermostats.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }

#[derive(Debug, Clone)]
pub struct Particle { pub pos: [f64; 3], pub vel: [f64; 3], pub mass: f64 }

pub fn lj_potential(r: f64, epsilon: f64, sigma: f64) -> f64 { todo!() }
pub fn lj_force(r: f64, epsilon: f64, sigma: f64) -> f64 { todo!() }
pub fn forces_with_box(particles: &[Particle], epsilon: f64, sigma: f64, box_len: Option<f64>) -> Vec<[f64; 3]> { todo!() }
pub fn forces(particles: &[Particle], epsilon: f64, sigma: f64) -> Vec<[f64; 3]> { todo!() }
pub fn velocity_verlet_step(particles: &mut [Particle], dt: f64, epsilon: f64, sigma: f64, box_len: Option<f64>) { todo!() }
pub fn kinetic_energy(particles: &[Particle]) -> f64 { todo!() }
pub fn total_potential(particles: &[Particle], epsilon: f64, sigma: f64, box_len: Option<f64>) -> f64 { todo!() }
pub fn temperature(particles: &[Particle]) -> f64 { todo!() }
pub fn berendsen_thermostat(particles: &mut [Particle], target_temp: f64, tau: f64, dt: f64) { todo!() }
pub fn rescale_to_temperature(particles: &mut [Particle], target_temp: f64) { todo!() }
