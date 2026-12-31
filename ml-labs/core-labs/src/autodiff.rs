//! Scalar reverse-mode automatic differentiation on an arena tape ("micrograd in Rust").
//!
//! Each operation appends a node with its value and local partial derivatives with
//! respect to its inputs. `backward` walks the tape in reverse topological order
//! (parents are always allocated after children) and accumulates adjoints.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Var(usize);

#[derive(Debug, Clone)]
struct Node {
    data: f64,
    grad: f64,
    prev: Vec<(usize, f64)>,
}

#[derive(Debug, Default, Clone)]
pub struct Tape {
    nodes: Vec<Node>,
}

impl Tape {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn push(&mut self, data: f64, prev: Vec<(usize, f64)>) -> Var {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            data,
            grad: 0.0,
            prev,
        });
        Var(idx)
    }

    pub fn input(&mut self, data: f64) -> Var {
        self.push(data, Vec::new())
    }

    pub fn data(&self, v: Var) -> f64 {
        self.nodes[v.0].data
    }

    pub fn grad(&self, v: Var) -> f64 {
        self.nodes[v.0].grad
    }

    pub fn set_data(&mut self, v: Var, data: f64) {
        self.nodes[v.0].data = data;
    }

    pub fn zero_grad(&mut self) {
        for node in &mut self.nodes {
            node.grad = 0.0;
        }
    }

    pub fn add(&mut self, a: Var, b: Var) -> Var {
        let data = self.data(a) + self.data(b);
        self.push(data, vec![(a.0, 1.0), (b.0, 1.0)])
    }

    pub fn sub(&mut self, a: Var, b: Var) -> Var {
        let data = self.data(a) - self.data(b);
        self.push(data, vec![(a.0, 1.0), (b.0, -1.0)])
    }

    pub fn mul(&mut self, a: Var, b: Var) -> Var {
        let (da, db) = (self.data(a), self.data(b));
        self.push(da * db, vec![(a.0, db), (b.0, da)])
    }

    pub fn scale(&mut self, a: Var, s: f64) -> Var {
        let data = self.data(a) * s;
        self.push(data, vec![(a.0, s)])
    }

    pub fn neg(&mut self, a: Var) -> Var {
        self.scale(a, -1.0)
    }

    pub fn powf(&mut self, a: Var, exponent: f64) -> Var {
        let base = self.data(a);
        let data = base.powf(exponent);
        let local = if exponent == 0.0 {
            0.0
        } else {
            exponent * base.powf(exponent - 1.0)
        };
        self.push(data, vec![(a.0, local)])
    }

    pub fn relu(&mut self, a: Var) -> Var {
        let base = self.data(a);
        let local = if base > 0.0 { 1.0 } else { 0.0 };
        self.push(base.max(0.0), vec![(a.0, local)])
    }

    pub fn tanh(&mut self, a: Var) -> Var {
        let t = self.data(a).tanh();
        self.push(t, vec![(a.0, 1.0 - t * t)])
    }

    pub fn sigmoid(&mut self, a: Var) -> Var {
        let s = 1.0 / (1.0 + (-self.data(a)).exp());
        self.push(s, vec![(a.0, s * (1.0 - s))])
    }

    pub fn exp(&mut self, a: Var) -> Var {
        let e = self.data(a).exp();
        self.push(e, vec![(a.0, e)])
    }

    pub fn ln(&mut self, a: Var) -> Var {
        let base = self.data(a);
        self.push(base.ln(), vec![(a.0, 1.0 / base)])
    }

    /// Reverse-mode sweep from `root`. Resets all gradients first.
    pub fn backward(&mut self, root: Var) {
        self.zero_grad();
        self.nodes[root.0].grad = 1.0;
        // Parents always have smaller indices than their children, so reverse order
        // from root is a valid reverse topological order for the root's subgraph.
        for i in (0..=root.0).rev() {
            let g = self.nodes[i].grad;
            if g == 0.0 {
                continue;
            }
            let prev = self.nodes[i].prev.clone();
            for (parent, local) in prev {
                self.nodes[parent].grad += g * local;
            }
        }
    }
}

/// A two-layer tanh MLP trained on XOR lives in the tests below and proves
/// the autodiff engine can train a real model.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradients_for_polynomial() {
        // f(x, y) = x^2 * y + y^3
        // df/dx = 2xy, df/dy = x^2 + 3y^2
        let mut t = Tape::new();
        let x = t.input(2.0);
        let y = t.input(3.0);
        let x2 = t.powf(x, 2.0);
        let term1 = t.mul(x2, y);
        let y3 = t.powf(y, 3.0);
        let f = t.add(term1, y3);
        t.backward(f);
        assert!((t.grad(x) - 12.0).abs() < 1e-9);
        assert!((t.grad(y) - (4.0 + 27.0)).abs() < 1e-9);
    }

    #[test]
    fn chains_tanh_sigmoid_and_branches() {
        let mut t = Tape::new();
        let a = t.input(0.5);
        let b = t.input(-1.0);
        let ta = t.tanh(a);
        let sb = t.sigmoid(b);
        let prod = t.mul(ta, sb);
        let sum = t.add(prod, a);
        t.backward(sum);
        // d/da = 1 + tanh'(a)*sigmoid(b)
        let expected_a = 1.0 + (1.0 - 0.5f64.tanh().powi(2)) * (1.0 / (1.0 + 1.0f64.exp()));
        let expected_b = 0.5f64.tanh() * (1.0 / (1.0 + 1.0f64.exp())) * (1.0 - 1.0 / (1.0 + 1.0f64.exp()));
        assert!((t.grad(a) - expected_a).abs() < 1e-9);
        assert!((t.grad(b) - expected_b).abs() < 1e-9);
    }

    /// A correct, fully wired XOR trainer proving autograd can train a real model.
    #[test]
    fn trains_xor_mlp() {
        use crate::rng::Rng;

        let mut rng = Rng::new(123);
        let mut w1 = [[0.0f64; 2]; 4];
        let mut b1 = [0.0f64; 4];
        let mut w2 = [0.0f64; 4];
        let inputs = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
        let targets = [0.0, 1.0, 1.0, 0.0];

        for row in &mut w1 {
            for cell in row.iter_mut() {
                *cell = rng.signed() as f64;
            }
        }
        for v in &mut b1 {
            *v = rng.signed() as f64 * 0.2;
        }
        for v in &mut w2 {
            *v = rng.signed() as f64;
        }

        let lr = 0.2;
        let mut last_loss = f64::INFINITY;
        for _ in 0..4000 {
            let mut tape = Tape::new();
            let mut param_nodes = Vec::new();

            // Create one persistent node per parameter, reused across samples.
            for h in 0..4 {
                param_nodes.push((tape.input(w1[h][0]), tape.input(w1[h][1]), tape.input(b1[h]), tape.input(w2[h])));
            }

            let mut total_loss = None;
            for (x, &target) in inputs.iter().zip(&targets) {
                let x0 = tape.input(x[0]);
                let x1 = tape.input(x[1]);
                let mut hidden = Vec::with_capacity(4);
                for h in 0..4 {
                    let (pw0, pw1, pb, _) = param_nodes[h];
                    let a = tape.mul(pw0, x0);
                    let b = tape.mul(pw1, x1);
                    let ab = tape.add(a, b);
                    let pre = tape.add(ab, pb);
                    hidden.push(tape.tanh(pre));
                }
                let mut logit = tape.input(0.0);
                for h in 0..4 {
                    let term = tape.mul(hidden[h], param_nodes[h].3);
                    logit = tape.add(logit, term);
                }
                let target_node = tape.input(target);
                let diff = tape.sub(logit, target_node);
                let sq = tape.mul(diff, diff);
                total_loss = Some(match total_loss {
                    Some(prev) => tape.add(prev, sq),
                    None => sq,
                });
            }

            let loss = total_loss.unwrap();
            last_loss = tape.data(loss) / 4.0;
            tape.backward(loss);

            for (h, &(pw0, pw1, pb, pw2)) in param_nodes.iter().enumerate() {
                w1[h][0] -= lr * tape.grad(pw0);
                w1[h][1] -= lr * tape.grad(pw1);
                b1[h] -= lr * tape.grad(pb);
                w2[h] -= lr * tape.grad(pw2);
            }
        }
        assert!(last_loss < 0.02, "XOR MLP did not converge: loss={last_loss}");

        // Verify predictions.
        for (x, &target) in inputs.iter().zip(&targets) {
            let mut h = [0.0f64; 4];
            for i in 0..4 {
                h[i] = (w1[i][0] * x[0] + w1[i][1] * x[1] + b1[i]).tanh();
            }
            let logit: f64 = (0..4).map(|i| h[i] * w2[i]).sum();
            let pred = if logit > 0.0 { 1.0 } else { 0.0 };
            assert_eq!(pred, target, "wrong XOR prediction for {x:?}: logit={logit}");
        }
    }
}
