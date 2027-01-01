//! Lennard-Jones molecular dynamics with Velocity Verlet, optional periodic
//! minimum-image boundaries, Berendsen thermostat and velocity rescaling.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }

#[derive(Debug, Clone)]
pub struct Particle { pub pos: [f64; 3], pub vel: [f64; 3], pub mass: f64 }

pub fn lj_potential(r: f64, epsilon: f64, sigma: f64) -> f64 {
    let sr = sigma / r;
    let sr6 = sr.powi(6);
    4.0 * epsilon * (sr6 * sr6 - sr6)
}

pub fn lj_force(r: f64, epsilon: f64, sigma: f64) -> f64 {
    let sr = sigma / r;
    let sr6 = sr.powi(6);
    24.0 * epsilon / r * (2.0 * sr6 * sr6 - sr6)
}

fn min_image(delta: f64, box_len: Option<f64>) -> f64 {
    match box_len {
        Some(l) if l > 0.0 => delta - l * (delta / l).round(),
        _ => delta,
    }
}

pub fn forces_with_box(particles: &[Particle], epsilon: f64, sigma: f64, box_len: Option<f64>) -> Vec<[f64; 3]> {
    let n = particles.len();
    let mut forces = vec![[0.0; 3]; n];
    for i in 0..n {
        for j in i + 1..n {
            let mut dx = particles[j].pos[0] - particles[i].pos[0];
            let mut dy = particles[j].pos[1] - particles[i].pos[1];
            let mut dz = particles[j].pos[2] - particles[i].pos[2];
            dx = min_image(dx, box_len);
            dy = min_image(dy, box_len);
            dz = min_image(dz, box_len);
            let r2 = dx * dx + dy * dy + dz * dz;
            let r = r2.sqrt();
            if r < 1e-12 { continue; }
            let f = lj_force(r, epsilon, sigma);
            let inv = 1.0 / r;
            let fx = f * dx * inv;
            let fy = f * dy * inv;
            let fz = f * dz * inv;
            forces[i][0] -= fx; forces[i][1] -= fy; forces[i][2] -= fz;
            forces[j][0] += fx; forces[j][1] += fy; forces[j][2] += fz;
        }
    }
    forces
}

pub fn forces(particles: &[Particle], epsilon: f64, sigma: f64) -> Vec<[f64; 3]> {
    forces_with_box(particles, epsilon, sigma, None)
}

pub fn velocity_verlet_step(particles: &mut [Particle], dt: f64, epsilon: f64, sigma: f64, box_len: Option<f64>) {
    let n = particles.len();
    let f0 = forces_with_box(particles, epsilon, sigma, box_len);
    for i in 0..n {
        let inv_m = 1.0 / particles[i].mass;
        for d in 0..3 {
            particles[i].vel[d] += 0.5 * f0[i][d] * inv_m * dt;
            particles[i].pos[d] += particles[i].vel[d] * dt;
            if let Some(l) = box_len {
                if l > 0.0 { particles[i].pos[d] -= l * (particles[i].pos[d] / l).floor(); }
            }
        }
    }
    let f1 = forces_with_box(particles, epsilon, sigma, box_len);
    for i in 0..n {
        let inv_m = 1.0 / particles[i].mass;
        for d in 0..3 { particles[i].vel[d] += 0.5 * f1[i][d] * inv_m * dt; }
    }
}

pub fn kinetic_energy(particles: &[Particle]) -> f64 {
    particles.iter().map(|p| 0.5 * p.mass * (p.vel[0].powi(2) + p.vel[1].powi(2) + p.vel[2].powi(2))).sum()
}

pub fn total_potential(particles: &[Particle], epsilon: f64, sigma: f64, box_len: Option<f64>) -> f64 {
    let n = particles.len();
    let mut e = 0.0;
    for i in 0..n {
        for j in i + 1..n {
            let dx = min_image(particles[j].pos[0] - particles[i].pos[0], box_len);
            let dy = min_image(particles[j].pos[1] - particles[i].pos[1], box_len);
            let dz = min_image(particles[j].pos[2] - particles[i].pos[2], box_len);
            e += lj_potential((dx * dx + dy * dy + dz * dz).sqrt(), epsilon, sigma);
        }
    }
    e
}

pub fn temperature(particles: &[Particle]) -> f64 {
    let dof = (3 * particles.len()).max(1) as f64;
    2.0 * kinetic_energy(particles) / dof
}

/// Berendsen weak-coupling thermostat (velocity rescaling toward target T).
pub fn berendsen_thermostat(particles: &mut [Particle], target_temp: f64, tau: f64, dt: f64) {
    let t_inst = temperature(particles);
    if t_inst <= 1e-15 { return; }
    let lambda = (1.0 + dt / tau * (target_temp / t_inst - 1.0)).max(0.01).sqrt();
    for p in particles.iter_mut() {
        for d in 0..3 { p.vel[d] *= lambda; }
    }
}

pub fn rescale_to_temperature(particles: &mut [Particle], target_temp: f64) {
    let t_inst = temperature(particles);
    if t_inst <= 1e-15 { return; }
    let scale = (target_temp / t_inst).sqrt();
    for p in particles.iter_mut() {
        for d in 0..3 { p.vel[d] *= scale; }
    }
}
