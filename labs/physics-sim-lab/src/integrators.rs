//! Symplectic integration and Lennard-Jones pair potential/force.

pub fn velocity_verlet_harmonic(q: f64, p: f64, omega: f64, dt: f64) -> (f64, f64) {
    let p_half = p - 0.5 * omega * omega * q * dt;
    let q_new = q + p_half * dt;
    let p_new = p_half - 0.5 * omega * omega * q_new * dt;
    (q_new, p_new)
}

pub fn harmonic_energy(q: f64, p: f64, omega: f64) -> f64 {
    0.5 * p * p + 0.5 * omega * omega * q * q
}

pub fn lj_potential(r: f64) -> f64 {
    let sr6 = (1.0 / r).powi(6);
    4.0 * (sr6 * sr6 - sr6)
}

pub fn lj_force(r: f64) -> f64 {
    let sr6 = (1.0 / r).powi(6);
    24.0 / r * (2.0 * sr6 * sr6 - sr6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verlet_preserves_harmonic_energy() {
        let (mut q, mut p) = (1.0, 0.0);
        let e0 = harmonic_energy(q, p, 1.0);
        for _ in 0..2000 { let (nq, np) = velocity_verlet_harmonic(q, p, 1.0, 0.01); q = nq; p = np; }
        assert!((harmonic_energy(q, p, 1.0) - e0).abs() < 2e-3);
    }

    #[test]
    fn lennard_jones_equilibrium() {
        let r_eq = 2f64.powf(1.0 / 6.0);
        assert!(lj_force(r_eq).abs() < 1e-12);
        assert!((lj_potential(r_eq) + 1.0).abs() < 1e-12);
        assert!(lj_force(0.9) > 0.0 && lj_force(1.5) < 0.0);
    }
}
