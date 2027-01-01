//! Starter for Black-Scholes-Merton pricing and Greeks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionType { Call, Put }

#[derive(Debug, Clone, Copy)]
pub struct BsmInput { pub s: f64, pub k: f64, pub r: f64, pub q: f64, pub sigma: f64, pub t: f64 }

#[derive(Debug, Clone, Copy)]
pub struct Greeks { pub delta: f64, pub gamma: f64, pub vega: f64, pub theta: f64, pub rho: f64 }

pub fn norm_pdf(x: f64) -> f64 { todo!() }
pub fn norm_cdf(x: f64) -> f64 { todo!() }
pub fn bsm_price(p: &BsmInput, kind: OptionType) -> f64 { todo!() }
pub fn bsm_greeks(p: &BsmInput, kind: OptionType) -> Greeks { todo!() }
pub fn put_call_parity_gap(p: &BsmInput) -> f64 { todo!() }
