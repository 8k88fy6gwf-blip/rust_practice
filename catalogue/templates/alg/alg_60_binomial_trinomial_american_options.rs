//! Starter for binomial/trinomial American options and implied volatility.

pub fn european_bs(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, is_call: bool) -> f64 { todo!() }
pub fn crr_american(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool) -> f64 { todo!() }
pub fn crr_european(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool) -> f64 { todo!() }
pub fn trinomial_american(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool) -> f64 { todo!() }
pub fn implied_volatility(market_price: f64, s: f64, k: f64, r: f64, q: f64, t: f64, is_call: bool) -> Option<f64> { todo!() }
