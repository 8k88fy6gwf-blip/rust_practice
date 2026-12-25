//! ALG-17: Simplex Tableau Linear Programming Solver — Reference Solution.

const EPS: f64 = 1e-9;

#[derive(Debug, Clone, PartialEq)]
pub enum LpStatus {
    Optimal {
        value: f64,
        solution: Vec<f64>,
    },
    Unbounded,
    Infeasible,
}

pub fn simplex_max(c: &[f64], a: &[Vec<f64>], b: &[f64]) -> LpStatus {
    let m = a.len();
    let n = c.len();
    assert_eq!(b.len(), m, "rhs length must match constraint count");
    if b.iter().any(|&rhs| rhs < -EPS) {
        return LpStatus::Infeasible;
    }

    // Tableau layout: m constraint rows + 1 objective row;
    // n decision vars + m slack vars + 1 RHS column.
    let cols = n + m;
    let mut tab = vec![vec![0.0; cols + 1]; m + 1];
    let mut basis = vec![0usize; m];

    for i in 0..m {
        assert_eq!(a[i].len(), n, "constraint row width must match c length");
        for j in 0..n {
            tab[i][j] = a[i][j];
        }
        tab[i][n + i] = 1.0;
        tab[i][cols] = b[i].max(0.0);
        basis[i] = n + i;
    }

    // Objective row: z - c^T x = 0.
    for j in 0..n {
        tab[m][j] = -c[j];
    }

    let max_iters = 10_000;
    for _ in 0..max_iters {
        // Bland's rule: pick smallest entering variable index with negative cost.
        let Some(enter) = (0..cols).find(|&j| tab[m][j] < -EPS) else {
            let mut solution = vec![0.0; n];
            for (i, &var) in basis.iter().enumerate() {
                if var < n {
                    solution[var] = tab[i][cols];
                }
            }
            return LpStatus::Optimal {
                value: tab[m][cols],
                solution,
            };
        };

        // Minimum-ratio test with Bland's tie-break (smallest basis variable index).
        let mut leave: Option<usize> = None;
        let mut best_ratio = f64::INFINITY;
        for i in 0..m {
            let coeff = tab[i][enter];
            if coeff > EPS {
                let ratio = tab[i][cols] / coeff;
                let better = match leave {
                    None => true,
                    Some(prev) => {
                        ratio < best_ratio - EPS
                            || ((ratio - best_ratio).abs() <= EPS && basis[i] < basis[prev])
                    }
                };
                if better {
                    best_ratio = ratio;
                    leave = Some(i);
                }
            }
        }

        let Some(pivot_row) = leave else {
            return LpStatus::Unbounded;
        };

        // Pivot on (pivot_row, enter).
        let pivot = tab[pivot_row][enter];
        for j in 0..=cols {
            tab[pivot_row][j] /= pivot;
        }
        for i in 0..=m {
            if i == pivot_row {
                continue;
            }
            let factor = tab[i][enter];
            if factor.abs() > 0.0 {
                for j in 0..=cols {
                    tab[i][j] -= factor * tab[pivot_row][j];
                }
            }
        }
        basis[pivot_row] = enter;
    }

    panic!("simplex did not terminate within iteration budget");
}
