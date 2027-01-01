# Primer 31: Mathematics & Numerical Computing — Linear Algebra, Number Theory & Optimization

> Floating-point numerics, matrix factorizations, Krylov solvers, FFT/NTT, integer factorization, continuous optimization, polynomial roots, computational geometry, and how to verify math software in Rust.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Floating-point arithmetic, stability, condition numbers | [Primer 30 — Physics & Simulation](30_physics_scientific_simulation.md) |
| 2 | Dense factorizations, eigen/SVD, iterative solvers | `ALG-71`–`ALG-74` |
| 3 | Optimization, polynomial roots, geometry | `ALG-75`, `ALG-76`, `ALG-62`, `ALG-63` |
| 4 | Exact arithmetic, verification, reproducible numerics | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

Mathematical software is judged by **correctness over the stated domain**, **quantified error**, and **failure modes**. Every numerical routine should document assumptions (SPD, smoothness, spectrum) and behavior on violation.

## Floating point and conditioning

IEEE-754 doubles have 53 bits of significand, machine epsilon `u ≈ 1.11e-16`, and exponent range ~`10^-308..10^308`. Error analysis distinguishes:
- **Condition number** of a problem: sensitivity of output to input perturbations; `cond(A) = ||A|| ||A^{-1}||`.
- **Stability** of an algorithm: backward error of order machine epsilon.
- **Cancellation** when subtracting nearly equal numbers loses significant digits.

Check `is_finite()` on intermediate results, use scaled norms for residual checks, and compare floats with combined relative/absolute tolerances. For exact decimal/financial/accounting math, use decimal or integer scaled types; for exact rational geometry, consider integer predicates.

## Linear algebra, eigenproblems, and iterative methods

Dense factorizations underpin most numerical work:
- **LU with partial pivoting** solves general square systems and exposes singularity via small pivots.
- **Cholesky** `A = L L^T` exists for SPD matrices; it fails fast on non-PD input and is twice as fast as LU.
- **QR** with Householder reflections is backward stable for least squares and eigenproblems.
- **SVD** `A = U Sigma V^T` gives rank, pseudoinverse, and optimal low-rank approximations.
- **Jacobi eigensolver** rotates symmetric matrices to diagonal form; shifted QR finds general real eigenvalues; power/inverse iteration targets extreme/shifted eigenvalues.

Iterative solvers scale to sparse systems. **Conjugate Gradient** minimizes the quadratic `1/2 x^T A x - b^T x` for SPD `A`, using preconditioning (`M^{-1} ≈ A^{-1}`) to cluster eigenvalues. **GMRES** solves general nonsymmetric systems by minimizing residual over a Krylov subspace; restarted GMRES trades memory for convergence speed. Always monitor true residual norm `||b - Ax||` and cap iterations.

## Transforms, number theory, and polynomials

The **FFT** computes discrete Fourier transforms in `O(n log n)` for smooth spectra; the **NTT** performs analogous convolutions modulo a prime `p = c*2^k + 1` with a primitive root, enabling exact polynomial multiplication. Watch modular normalization and padding to powers of two.

Integer factorization for 64-bit numbers combines deterministic **Miller-Rabin** (witness bases valid for all `u64`), **Pollard rho/Brent** for general composites, and **Pollard p-1** for smooth-order factors; trial division handles tiny factors. Use `u128` intermediate products for safe modular multiplication.

Polynomial root finding: Horner evaluation minimizes operations; Cauchy bounds locate roots; Durand-Kerner and **Aberth-Ehrlich** iterate simultaneously on all roots. For ill-conditioned polynomials (multiple/clustered roots), report conditioning and use exact/gcd deflation where needed.

## Optimization and geometry

Optimization taxonomy: convex vs nonconvex, smooth vs nonsmooth, constrained vs unconstrained. **Gradient descent** converges for smooth functions with appropriate step size; **Newton's method** needs Hessians; **quasi-Newton (BFGS/L-BFGS)** approximates curvature. Projected gradient handles simple constraints via projection onto the simplex or box; interior-point methods handle large convex programs.

Computational geometry relies on robust orientation tests. The sign of the 2D cross product and 3D determinant must be exact for degeneracies; Shewchuk-style adaptive predicates or `i128` arithmetic prevent topological corruption. Monotone-chain hulls, rotating calipers for diameter, and Sutherland-Hodgman clipping are foundational (`ALG-75`).

## Rust for numerical computing

```rust
/// Solve dense A x = b with partial-pivoting Gaussian elimination.
pub fn solve(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut m: Vec<Vec<f64>> = a.to_vec();
    let mut x = b.to_vec();
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| m[i][col].abs().partial_cmp(&m[j][col].abs()).unwrap())?;
        if m[piv][col].abs() < 1e-14 { return None; }
        m.swap(col, piv); x.swap(col, piv);
        for row in col + 1..n {
            let f = m[row][col] / m[col][col];
            for k in col..n { m[row][k] -= f * m[col][k]; }
            x[row] -= f * x[col];
        }
    }
    let mut sol = vec![0.0; n];
    for i in (0..n).rev() {
        let mut rhs = x[i];
        for j in i + 1..n { rhs -= m[i][j] * sol[j]; }
        sol[i] = rhs / m[i][i];
    }
    Some(sol)
}
```

Use slices and iterators to avoid bounds-check overhead in hot loops where proven safe; prefer specialized crates for production dense linear algebra, but implement kernels yourself to learn stability and performance. SIMD (portable `std::simd` on nightly, or `wide`) and cache-aware blocking matter for matrix multiplication; benchmark with `criterion` and pin CPU features.

## Verification and mathematical software

Testing strategies:
- Residual checks: `||Ax - b||` relative to `||A|| ||x|| + ||b||`.
- Known analytic solutions and manufactured solutions.
- Property tests (orthogonality, determinant identities, permutation/order invariants).
- Randomized differential testing against high-precision references (`rug`, Python mpmath).
- Formal verification for critical properties: Kani bounded model checking, Verus, or depends on proof assistants; SMT solvers for algebraic invariants.

Beware of `unsafe` in matrix kernels: aliasing and out-of-bounds bugs are common. Use Miri and sanitizers; document NaN/Infinity behavior. Ensure reproducibility: avoid data races and nondeterministic reduction order if bitwise reproducibility matters.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `nalgebra` / `faer` | Dense linear algebra and matrix decompositions |
| `ndarray` | N-dimensional arrays/slicing |
| `num-traits`, `num-complex`, `num-integer`, `num-bigint`, `num-rational` | Numeric traits and exact arithmetic |
| `rug` | Arbitrary precision arithmetic via GMP/MPFR |
| `rustfft` | FFT library |
| `argmin` | Optimization algorithms |
| `geo` / `spade` | Computational geometry and Delaunay triangulation |
| `proptest`, `quickcheck`, `approx` | Property testing and tolerant comparisons |

## Hands-on exercises

1. Compare Gaussian elimination with and without partial pivoting on a Hilbert matrix; measure forward error and condition number.
2. Implement CG with Jacobi, SSOR, and incomplete Cholesky preconditioners on a 2D Poisson problem.
3. Multiply large polynomials with NTT under 998244353 and with three NTT primes + CRT for i64 coefficients.
4. Factor random 64-bit semiprimes and benchmark Brent rho vs p-1.
5. Implement an exact `i128` orientation predicate and compare with naive f64 hulls on near-collinear points.
6. Find all roots of a Chebyshev polynomial with Aberth-Ehrlich and check residual/conditioning.

## Further reading

- [Numerical Recipes (online books)](http://numerical.recipes/)
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/)
- [Rust `num` crate documentation](https://docs.rs/num/latest/num/)
- [Shewchuk, Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric Predicates](https://www.cs.cmu.edu/~quake/robust.html)
- [Kani Rust Verifier documentation](https://model-checking.github.io/kani/)
