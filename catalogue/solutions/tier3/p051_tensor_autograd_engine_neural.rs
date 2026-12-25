//! Project 51: Tensor Autograd Engine & Neural Network Runtime

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows * cols, data.len(), "matrix shape does not match data length");
        Self { rows, cols, data }
    }
}

/// Computes matrix product `A * B` (row-major, ikj loop order for cache locality).
pub fn matmul(a: &Matrix, b: &Matrix) -> Matrix {
    assert_eq!(a.cols, b.rows, "inner matrix dimensions must match");
    let mut out = vec![0.0_f64; a.rows * b.cols];
    for i in 0..a.rows {
        for k in 0..a.cols {
            let aik = a.data[i * a.cols + k];
            let b_row = &b.data[k * b.cols..(k + 1) * b.cols];
            let o_row = &mut out[i * b.cols..(i + 1) * b.cols];
            for j in 0..b.cols {
                o_row[j] += aik * b_row[j];
            }
        }
    }
    Matrix {
        rows: a.rows,
        cols: b.cols,
        data: out,
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Leaf,
    Add(usize, usize),
    Mul(usize, usize),
    Relu(usize),
}

#[derive(Debug, Clone, Copy)]
struct Node {
    value: f64,
    op: Op,
}

/// Reverse-mode scalar autograd tape.
#[derive(Debug, Default)]
pub struct Tape {
    nodes: Vec<Node>,
}

impl Tape {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn var(&mut self, value: f64) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node { value, op: Op::Leaf });
        id
    }

    pub fn add(&mut self, a: usize, b: usize) -> usize {
        let value = self.nodes[a].value + self.nodes[b].value;
        let id = self.nodes.len();
        self.nodes.push(Node {
            value,
            op: Op::Add(a, b),
        });
        id
    }

    pub fn mul(&mut self, a: usize, b: usize) -> usize {
        let value = self.nodes[a].value * self.nodes[b].value;
        let id = self.nodes.len();
        self.nodes.push(Node {
            value,
            op: Op::Mul(a, b),
        });
        id
    }

    pub fn relu(&mut self, a: usize) -> usize {
        let value = self.nodes[a].value.max(0.0);
        let id = self.nodes.len();
        self.nodes.push(Node {
            value,
            op: Op::Relu(a),
        });
        id
    }

    pub fn value(&self, id: usize) -> f64 {
        self.nodes[id].value
    }

    /// Backpropagates from `loss` and returns gradient `d(loss)/d(node[i])` for every node.
    pub fn backward(&self, loss: usize) -> Vec<f64> {
        let mut grads = vec![0.0_f64; self.nodes.len()];
        grads[loss] = 1.0;
        for i in (0..=loss).rev() {
            let g = grads[i];
            match self.nodes[i].op {
                Op::Leaf => {}
                Op::Add(a, b) => {
                    grads[a] += g;
                    grads[b] += g;
                }
                Op::Mul(a, b) => {
                    grads[a] += g * self.nodes[b].value;
                    grads[b] += g * self.nodes[a].value;
                }
                Op::Relu(a) => {
                    if self.nodes[a].value > 0.0 {
                        grads[a] += g;
                    }
                }
            }
        }
        grads
    }
}
