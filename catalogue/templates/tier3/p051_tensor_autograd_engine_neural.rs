//! Project 51: Tensor Autograd Engine & Neural Network Runtime
//!
//! 2D matrix multiplication and a tape-based reverse-mode automatic
//! differentiation engine supporting `add`, `mul`, and `relu`.

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        let _ = (rows, cols, data);
        todo!("construct Matrix asserting data.len() == rows * cols")
    }
}

/// Computes matrix product `A * B` (row-major).
pub fn matmul(a: &Matrix, b: &Matrix) -> Matrix {
    let _ = (a, b);
    todo!("implement 2D matrix multiplication")
}

/// Reverse-mode scalar autograd tape.
#[derive(Debug, Default)]
pub struct Tape {
    nodes: Vec<Node>,
}

#[derive(Debug, Clone, Copy)]
struct Node {
    value: f64,
    op: Op,
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Leaf,
    Add(usize, usize),
    Mul(usize, usize),
    Relu(usize),
}

impl Tape {
    pub fn new() -> Self {
        todo!("create empty tape")
    }

    pub fn var(&mut self, value: f64) -> usize {
        let _ = value;
        todo!("push leaf variable")
    }

    pub fn add(&mut self, a: usize, b: usize) -> usize {
        let _ = (a, b);
        todo!("push addition node")
    }

    pub fn mul(&mut self, a: usize, b: usize) -> usize {
        let _ = (a, b);
        todo!("push multiplication node")
    }

    pub fn relu(&mut self, a: usize) -> usize {
        let _ = a;
        todo!("push ReLU node")
    }

    pub fn value(&self, id: usize) -> f64 {
        let _ = id;
        todo!("return forward value at node id")
    }

    /// Backpropagates from `loss` and returns gradient `d(loss)/d(node[i])` for every node.
    pub fn backward(&self, loss: usize) -> Vec<f64> {
        let _ = loss;
        todo!("propagate adjoints in reverse topological order")
    }
}
