//! ALG-36: Hungarian Algorithm & Edmonds' Blossom.
//!
//! Pure-`std` `O(n^3)` Kuhn-Munkres (Hungarian) solver for minimum-cost
//! bipartite assignment over rectangular or square cost matrices.

/// Solve the minimum-cost assignment problem for an `rows × cols` matrix
/// (`rows <= cols`).
///
/// Returns `(min_total_cost, assignment)` where `assignment[r]` is the chosen
/// distinct column index for row `r`.
pub fn hungarian(costs: &[Vec<i64>]) -> (i64, Vec<usize>) {
    let n = costs.len();
    if n == 0 {
        return (0, Vec::new());
    }
    let m = costs[0].len();
    assert!(n <= m, "expected rows <= cols");

    // 1-indexed classic Kuhn-Munkres with dual potentials u, v.
    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; m + 1];
    let mut p = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];

    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0usize;
        let mut minv = vec![i64::MAX / 4; m + 1];
        let mut used = vec![false; m + 1];

        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = i64::MAX / 4;
            let mut j1 = 0usize;

            for j in 1..=m {
                if !used[j] {
                    let cur = costs[i0 - 1][j - 1] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }

            for j in 0..=m {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }

        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }

    let mut assignment = vec![0usize; n];
    for j in 1..=m {
        if p[j] != 0 {
            assignment[p[j] - 1] = j - 1;
        }
    }
    let total: i64 = (0..n).map(|r| costs[r][assignment[r]]).sum();
    (total, assignment)
}
