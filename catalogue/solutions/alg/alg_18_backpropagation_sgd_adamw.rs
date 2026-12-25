//! ALG-18: Reverse-Mode Scalar Autograd & AdamW Optimizer — Reference Solution.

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

#[derive(Debug, Default, Clone)]
pub struct Tape {
    nodes: Vec<Node>,
}

impl Tape {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    fn push(&mut self, value: f64, op: Op) -> Var {
        let id = Var(self.nodes.len());
        self.nodes.push(Node { value, op });
        id
    }

    pub fn leaf(&mut self, value: f64) -> Var {
        self.push(value, Op::Leaf)
    }

    pub fn add(&mut self, a: Var, b: Var) -> Var {
        let val = self.nodes[a.0].value + self.nodes[b.0].value;
        self.push(val, Op::Add(a, b))
    }

    pub fn sub(&mut self, a: Var, b: Var) -> Var {
        let val = self.nodes[a.0].value - self.nodes[b.0].value;
        self.push(val, Op::Sub(a, b))
    }

    pub fn mul(&mut self, a: Var, b: Var) -> Var {
        let val = self.nodes[a.0].value * self.nodes[b.0].value;
        self.push(val, Op::Mul(a, b))
    }

    pub fn tanh(&mut self, a: Var) -> Var {
        let val = self.nodes[a.0].value.tanh();
        self.push(val, Op::Tanh(a))
    }

    pub fn relu(&mut self, a: Var) -> Var {
        let val = self.nodes[a.0].value.max(0.0);
        self.push(val, Op::Relu(a))
    }

    pub fn value(&self, v: Var) -> f64 {
        self.nodes[v.0].value
    }

    pub fn backward(&self, root: Var) -> Vec<f64> {
        let mut grads = vec![0.0; self.nodes.len()];
        grads[root.0] = 1.0;

        // Nodes are strictly appended in topological order, so reverse iteration suffices.
        for i in (0..=root.0).rev() {
            let g = grads[i];
            if g == 0.0 {
                continue;
            }
            let node = self.nodes[i];
            match node.op {
                Op::Leaf => {}
                Op::Add(a, b) => {
                    grads[a.0] += g;
                    grads[b.0] += g;
                }
                Op::Sub(a, b) => {
                    grads[a.0] += g;
                    grads[b.0] -= g;
                }
                Op::Mul(a, b) => {
                    grads[a.0] += g * self.nodes[b.0].value;
                    grads[b.0] += g * self.nodes[a.0].value;
                }
                Op::Tanh(a) => {
                    let t = node.value;
                    grads[a.0] += g * (1.0 - t * t);
                }
                Op::Relu(a) => {
                    if self.nodes[a.0].value > 0.0 {
                        grads[a.0] += g;
                    }
                }
            }
        }
        grads
    }
}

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
        Self {
            lr,
            beta1,
            beta2,
            eps,
            weight_decay,
            m: vec![0.0; num_params],
            v: vec![0.0; num_params],
            step_count: 0,
        }
    }

    pub fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        assert_eq!(params.len(), grads.len());
        assert_eq!(params.len(), self.m.len());

        self.step_count += 1;
        let t = self.step_count as i32;
        let bc1 = 1.0 - self.beta1.powi(t);
        let bc2 = 1.0 - self.beta2.powi(t);

        for i in 0..params.len() {
            let g = grads[i];
            // Decoupled weight decay.
            params[i] -= self.lr * self.weight_decay * params[i];

            self.m[i] = self.beta1 * self.m[i] + (1.0 - self.beta1) * g;
            self.v[i] = self.beta2 * self.v[i] + (1.0 - self.beta2) * g * g;

            let m_hat = self.m[i] / bc1;
            let v_hat = self.v[i] / bc2;
            params[i] -= self.lr * m_hat / (v_hat.sqrt() + self.eps);
        }
    }
}
