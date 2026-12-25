//! ALG-18: Reverse-Mode Scalar Autograd & AdamW Optimizer.
//!
//! Pure-`std` arena-indexed reverse-mode automatic differentiation tape plus
//! the decoupled weight-decay AdamW optimizer step.

/// Handle to a scalar node stored inside a `Tape`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Var(pub usize);

#[derive(Debug, Clone, Copy)]
enum Op {
    Leaf,
    Add(Var, Var),
    Sub(Var, Var),
    Mul(Var, Var),
    Tanh(Var),
    Relu(Var),
}

#[derive(Debug, Clone, Copy)]
struct Node {
    value: f64,
    op: Op,
}

/// Arena-backed reverse-mode automatic differentiation tape.
#[derive(Debug, Default, Clone)]
pub struct Tape {
    nodes: Vec<Node>,
}

impl Tape {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn leaf(&mut self, value: f64) -> Var {
        let _ = value;
        todo!()
    }

    pub fn add(&mut self, a: Var, b: Var) -> Var {
        let _ = (a, b);
        todo!()
    }

    pub fn sub(&mut self, a: Var, b: Var) -> Var {
        let _ = (a, b);
        todo!()
    }

    pub fn mul(&mut self, a: Var, b: Var) -> Var {
        let _ = (a, b);
        todo!()
    }

    pub fn tanh(&mut self, a: Var) -> Var {
        let _ = a;
        todo!()
    }

    pub fn relu(&mut self, a: Var) -> Var {
        let _ = a;
        todo!()
    }

    pub fn value(&self, v: Var) -> f64 {
        let _ = v;
        todo!()
    }

    /// Run reverse-mode backpropagation from `root`, returning a gradient
    /// vector indexed by `Var.0`.
    pub fn backward(&self, root: Var) -> Vec<f64> {
        let _ = root;
        todo!()
    }
}

/// AdamW optimizer with decoupled weight decay.
#[derive(Debug, Clone)]
pub struct AdamW {
    pub lr: f64,
    pub beta1: f64,
    pub beta2: f64,
    pub eps: f64,
    pub weight_decay: f64,
    m: Vec<f64>,
    v: Vec<f64>,
    step_count: u64,
}

impl AdamW {
    pub fn new(
        num_params: usize,
        lr: f64,
        beta1: f64,
        beta2: f64,
        eps: f64,
        weight_decay: f64,
    ) -> Self {
        let _ = (num_params, lr, beta1, beta2, eps, weight_decay);
        todo!()
    }

    /// Apply one AdamW update step in place to `params` using `grads`.
    pub fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        let _ = (params, grads);
        todo!()
    }
}
