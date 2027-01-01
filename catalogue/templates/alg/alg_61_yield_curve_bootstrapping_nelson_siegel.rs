//! Starter for yield curve bootstrapping and Nelson-Siegel-Svensson fitting.

pub fn discount_factor(curve: &[(f64, f64)], t: f64) -> f64 { todo!() }
pub fn zero_rate(curve: &[(f64, f64)], t: f64) -> f64 { todo!() }
pub fn forward_rate(curve: &[(f64, f64)], t1: f64, t2: f64) -> f64 { todo!() }
pub fn bootstrap_curve(deposits: &[(f64, f64)], swaps: &[(f64, f64)]) -> Vec<(f64, f64)> { todo!() }
pub fn par_swap_value(par_rate: f64, maturity_years: usize, curve: &[(f64, f64)]) -> f64 { todo!() }

#[derive(Debug, Clone, Copy)]
pub struct Nss { pub b0: f64, pub b1: f64, pub b2: f64, pub b3: f64, pub l1: f64, pub l2: f64 }
impl Nss {
    pub fn yield_at(&self, t: f64) -> f64 { todo!() }
}
pub fn fit_nss(times: &[f64], yields: &[f64]) -> Nss { todo!() }
