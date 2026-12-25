//! ALG-34: LU, QR & Singular Value Decomposition (SVD).
//!
//! Pure-`std` LU decomposition with partial pivoting (`PA = LU`) plus forward
//! and back substitution linear system solver.

/// Result of partial-pivoting LU factorization `PA = LU` of an `n × n` matrix.
#[derive(Debug, Clone)]
pub struct LuFactor {
    pub n: usize,
    /// Packed `L` (strictly lower triangle, implicit unit diagonal) and `U`
    /// (upper triangle including diagonal) in row-major order.
    pub lu: Vec<f64>,
    /// Row permutation vector `perm[i]` gives the original row index at position `i`.
    pub perm: Vec<usize>,
    /// Sign of the permutation (`+1.0` or `-1.0`) for determinant computation.
    pub sign: f64,
}

/// Factor a square row-major `n × n` matrix `a` into `PA = LU` using partial pivoting.
/// Returns `None` if the matrix is singular (pivot magnitude `< 1e-12`).
pub fn lu_decompose(a: &[f64], n: usize) -> Option<LuFactor> {
    let _ = (a, n);
    todo!()
}

/// Solve `Ax = b` using a previously computed `LuFactor` via forward and back
/// substitution.
pub fn lu_solve(factor: &LuFactor, b: &[f64]) -> Vec<f64> {
    let _ = (factor, b);
    todo!()
}

/// Compute `det(A)` from its `LuFactor`.
pub fn lu_det(factor: &LuFactor) -> f64 {
    let _ = factor;
    todo!()
}
