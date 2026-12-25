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
    assert_eq!(a.len(), n * n, "matrix must be n x n");
    let mut lu = a.to_vec();
    let mut perm: Vec<usize> = (0..n).collect();
    let mut sign = 1.0;

    for k in 0..n {
        // Select largest pivot in column k on or below diagonal.
        let mut pivot_row = k;
        let mut pivot_val = lu[k * n + k].abs();
        for i in (k + 1)..n {
            let v = lu[i * n + k].abs();
            if v > pivot_val {
                pivot_val = v;
                pivot_row = i;
            }
        }
        if pivot_val < 1e-12 {
            return None;
        }
        if pivot_row != k {
            for j in 0..n {
                lu.swap(k * n + j, pivot_row * n + j);
            }
            perm.swap(k, pivot_row);
            sign = -sign;
        }

        let diag = lu[k * n + k];
        for i in (k + 1)..n {
            let factor = lu[i * n + k] / diag;
            lu[i * n + k] = factor;
            for j in (k + 1)..n {
                lu[i * n + j] -= factor * lu[k * n + j];
            }
        }
    }

    Some(LuFactor { n, lu, perm, sign })
}

/// Solve `Ax = b` using a previously computed `LuFactor` via forward and back
/// substitution.
pub fn lu_solve(factor: &LuFactor, b: &[f64]) -> Vec<f64> {
    let n = factor.n;
    assert_eq!(b.len(), n, "rhs length mismatch");

    // Forward substitution: L y = P b
    let mut y = vec![0.0; n];
    for i in 0..n {
        let mut sum = b[factor.perm[i]];
        for j in 0..i {
            sum -= factor.lu[i * n + j] * y[j];
        }
        y[i] = sum;
    }

    // Back substitution: U x = y
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for j in (i + 1)..n {
            sum -= factor.lu[i * n + j] * x[j];
        }
        x[i] = sum / factor.lu[i * n + i];
    }
    x
}

/// Compute `det(A)` from its `LuFactor`.
pub fn lu_det(factor: &LuFactor) -> f64 {
    let mut det = factor.sign;
    for i in 0..factor.n {
        det *= factor.lu[i * factor.n + i];
    }
    det
}
