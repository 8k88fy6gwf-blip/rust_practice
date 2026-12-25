//! ALG-17: Simplex Tableau Linear Programming Solver.
//!
//! Pure-`std` Primal Simplex tableau solver with Bland's anti-cycling rule for
//! standard-form maximization problems:
//! `maximize c^T x  subject to  A x <= b,  x >= 0,  b >= 0`.

/// Result of solving a linear program.
#[derive(Debug, Clone, PartialEq)]
pub enum LpStatus {
    Optimal {
        value: f64,
        solution: Vec<f64>,
    },
    Unbounded,
    Infeasible,
}

/// Solve `maximize c^T x` subject to `A x <= b`, `x >= 0` using the Simplex
/// tableau method with Bland's anti-cycling rule.
///
/// Requires `b[i] >= 0.0` (returns `LpStatus::Infeasible` otherwise).
pub fn simplex_max(c: &[f64], a: &[Vec<f64>], b: &[f64]) -> LpStatus {
    let _ = (c, a, b);
    todo!()
}
