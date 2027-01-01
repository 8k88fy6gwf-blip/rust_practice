//! Starter for NTT and polynomial arithmetic modulo 998244353.

pub const MOD: i64 = 998244353;
pub const PRIMITIVE_ROOT: i64 = 3;
pub fn ntt(a: &mut [u64], invert: bool) { todo!() }
pub fn poly_trim(a: &mut Vec<i64>) { todo!() }
pub fn poly_mul(a: &[i64], b: &[i64]) -> Vec<i64> { todo!() }
pub fn poly_eval(a: &[i64], x: i64) -> i64 { todo!() }
pub fn poly_divmod(a: &[i64], b: &[i64]) -> (Vec<i64>, Vec<i64>) { todo!() }
pub fn poly_inv_series(a: &[i64], n: usize) -> Vec<i64> { todo!() }
pub fn poly_mod_convert(a: &[i64]) -> Vec<i64> { todo!() }
