//! Starter for Aberth-Ehrlich polynomial root finding.

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex { pub re: f64, pub im: f64 }
impl Complex {
    pub fn new(re: f64, im: f64) -> Self { todo!() }
    pub fn add(self, o: Complex) -> Complex { todo!() }
    pub fn sub(self, o: Complex) -> Complex { todo!() }
    pub fn mul(self, o: Complex) -> Complex { todo!() }
    pub fn div(self, o: Complex) -> Complex { todo!() }
    pub fn scale(self, s: f64) -> Complex { todo!() }
    pub fn inv(self) -> Complex { todo!() }
    pub fn abs(self) -> f64 { todo!() }
    pub fn exp_i(theta: f64) -> Complex { todo!() }
}

pub fn eval_poly(coeffs: &[Complex], z: Complex) -> Complex { todo!() }
pub fn derivative_poly(coeffs: &[Complex]) -> Vec<Complex> { todo!() }
pub fn aberth_ehrlich(coeffs: &[Complex], max_iter: usize, tol: f64) -> Vec<Complex> { todo!() }
pub fn find_roots(real_coeffs: &[f64]) -> Vec<Complex> { todo!() }
