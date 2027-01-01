//! Starter for radix-2 FFT and split-step Fourier Schrödinger propagation.

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex { pub re: f64, pub im: f64 }
impl Complex {
    pub fn new(re: f64, im: f64) -> Self { todo!() }
    pub fn add(self, o: Complex) -> Complex { todo!() }
    pub fn sub(self, o: Complex) -> Complex { todo!() }
    pub fn mul(self, o: Complex) -> Complex { todo!() }
    pub fn scale(self, s: f64) -> Complex { todo!() }
    pub fn abs2(self) -> f64 { todo!() }
    pub fn from_polar(r: f64, theta: f64) -> Complex { todo!() }
    pub fn exp_i(theta: f64) -> Complex { todo!() }
}

pub fn fft(a: &mut [Complex], inverse: bool) { todo!() }
pub fn step(psi: &mut [Complex], potential: &[f64], dt: f64, dx: f64) { todo!() }
pub fn propagate(psi: &mut [Complex], potential: &[f64], dt: f64, steps: usize, dx: f64) { todo!() }
pub fn prob_norm(psi: &[Complex]) -> f64 { todo!() }
pub fn expected_position(psi: &[Complex], dx: f64) -> f64 { todo!() }
pub fn expected_position_variance(psi: &[Complex], dx: f64) -> f64 { todo!() }
