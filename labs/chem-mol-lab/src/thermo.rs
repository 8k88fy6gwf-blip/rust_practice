//! Ideal gas law, Gibbs energy, equilibrium constant, and Arrhenius kinetics.

pub const R: f64 = 8.314462618;

pub fn ideal_gas_pressure(n_mol: f64, temp_k: f64, volume_m3: f64) -> f64 {
    assert!(volume_m3 > 0.0 && temp_k > 0.0);
    n_mol * R * temp_k / volume_m3
}

pub fn gibbs_free_energy(enthalpy_kj: f64, temp_k: f64, entropy_j_per_k: f64) -> f64 {
    enthalpy_kj - temp_k * entropy_j_per_k / 1000.0
}

pub fn equilibrium_constant(delta_g0_kj: f64, temp_k: f64) -> f64 {
    (-delta_g0_kj * 1000.0 / (R * temp_k)).exp()
}

pub fn arrhenius(a: f64, ea_j_mol: f64, temp_k: f64) -> f64 {
    a * (-ea_j_mol / (R * temp_k)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideal_gas_stp_like_value() {
        let p = ideal_gas_pressure(1.0, 273.15, 0.022414);
        assert!((p - 101_325.0).abs() < 500.0, "pressure {p}");
    }

    #[test]
    fn gibbs_spontaneity_and_arrhenius() {
        let g = gibbs_free_energy(-100.0, 298.15, 50.0);
        assert!(g < 0.0);
        assert!((equilibrium_constant(0.0, 300.0) - 1.0).abs() < 1e-12);
        let k_cold = arrhenius(1e10, 50_000.0, 300.0);
        let k_hot = arrhenius(1e10, 50_000.0, 350.0);
        assert!(k_hot > k_cold);
    }
}
