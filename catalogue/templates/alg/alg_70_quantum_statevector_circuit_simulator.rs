//! Starter for the statevector quantum circuit simulator.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct C { pub re: f64, pub im: f64 }
impl C {
    pub fn new(re: f64, im: f64) -> Self { todo!() }
    pub fn add(self, o: C) -> C { todo!() }
    pub fn sub(self, o: C) -> C { todo!() }
    pub fn mul(self, o: C) -> C { todo!() }
    pub fn scale(self, s: f64) -> C { todo!() }
    pub fn conj(self) -> C { todo!() }
    pub fn abs2(self) -> f64 { todo!() }
    pub fn from_polar(r: f64, theta: f64) -> C { todo!() }
    pub fn exp_i(theta: f64) -> C { todo!() }
}

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct QuantumCircuit { pub n: usize, pub state: Vec<C> }
impl QuantumCircuit {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn norm(&self) -> f64 { todo!() }
    pub fn h(&mut self, q: usize) { todo!() }
    pub fn x(&mut self, q: usize) { todo!() }
    pub fn y(&mut self, q: usize) { todo!() }
    pub fn z(&mut self, q: usize) { todo!() }
    pub fn s(&mut self, q: usize) { todo!() }
    pub fn t(&mut self, q: usize) { todo!() }
    pub fn rx(&mut self, q: usize, theta: f64) { todo!() }
    pub fn ry(&mut self, q: usize, theta: f64) { todo!() }
    pub fn rz(&mut self, q: usize, theta: f64) { todo!() }
    pub fn phase(&mut self, q: usize, theta: f64) { todo!() }
    pub fn cnot(&mut self, control: usize, target: usize) { todo!() }
    pub fn cz(&mut self, control: usize, target: usize) { todo!() }
    pub fn swap(&mut self, a: usize, b: usize) { todo!() }
    pub fn probabilities(&self) -> Vec<f64> { todo!() }
    pub fn measure(&mut self, q: usize, rng: &mut Lcg) -> u8 { todo!() }
    pub fn expectation_z(&self, q: usize) -> f64 { todo!() }
}
