# Mathematics & Numerical Computing — Active Recall Q&A Bank

Companion to [Primer 31 — Mathematics & Numerical Computing](../catalogue/primers/31_mathematics_numerical_computing.md). Drill floating point, linear algebra, transforms, number theory, optimization, geometry, and verification.

<details><summary>Define machine epsilon and why it matters.</summary>
Machine epsilon is the gap between 1 and the next representable floating-point number (`≈1.11e-16` for f64). It bounds relative roundoff and explains why exact equality of computed floats is rarely appropriate.
</details>

<details><summary>What is the difference between a problem's condition number and an algorithm's stability?</summary>
Condition number measures intrinsic sensitivity of the problem to input perturbations. Stability measures whether the algorithm introduces additional error comparable to backward error of order machine epsilon times condition.
</details>

<details><summary>When does catastrophic cancellation occur?</summary>
When subtracting two nearly equal floating-point numbers, leading significant digits cancel and relative error explodes. Use algebraic rearrangement, compensated summation, or higher precision.
</details>

<details><summary>Why is Cholesky preferable to LU for SPD matrices?</summary>
Cholesky exploits symmetry and positive definiteness, uses half the work and memory, needs no pivoting, and fails immediately when the matrix is not positive definite.
</details>

<details><summary>What is the cost of dense LU, QR, and SVD for an n×n matrix?</summary>
LU and Cholesky are `O(n^3)` with constants ~`2/3 n^3` and `1/3 n^3`; Householder QR is ~`4/3 n^3`; SVD is also `O(n^3)` with a larger constant due to bidiagonalization and iterative steps.
</details>

<details><summary>What problem does the Jacobi eigensolver solve and how does it work?</summary>
It diagonalizes real symmetric matrices by repeatedly applying orthogonal Givens rotations to zero off-diagonal entries, accumulating rotations in the eigenvector matrix.
</details>

<details><summary>Why is preconditioning important for iterative solvers?</summary>
Preconditioning transforms the system so eigenvalues are clustered and condition number is reduced, dramatically accelerating Krylov convergence for ill-conditioned sparse systems.
</details>

<details><summary>What assumption does Conjugate Gradient require, and what happens if violated?</summary>
CG requires a symmetric positive-definite matrix. For indefinite or nonsymmetric matrices it can break down or fail to converge; use MINRES (symmetric indefinite) or GMRES/BiCGSTAB (nonsymmetric).
</details>

<details><summary>How does GMRES minimize the residual?</summary>
At step k, GMRES builds an orthonormal Krylov basis via Arnoldi and solves a least-squares problem for the coefficients minimizing `||beta e1 - H_k y||`, using Givens rotations to solve efficiently.
</details>

<details><summary>What is the difference between FFT and NTT?</summary>
FFT uses roots of unity in complex numbers with floating-point rounding. NTT works over a finite field modulo a prime with a primitive root, giving exact modular convolution.
</details>

<details><summary>What conditions must a modulus satisfy for an NTT of length n?</summary>
The prime `p` must satisfy `n | (p - 1)` and the primitive root `g` generates the multiplicative group; for 998244353 = 119*2^23 + 1, powers of two up to 2^23 are supported.
</details>

<details><summary>How does deterministic Miller-Rabin prove 64-bit primality?</summary>
Testing the first known set of witness bases `{2, 325, 9375, 28178, 450775, 9780504, 1795265022}` is deterministic for all 64-bit integers: if all pass, n is prime.
</details>

<details><summary>What is Pollard p-1 good at finding?</summary>
Factors p where p-1 is smooth (all prime power factors below a bound B). It computes a^(product of prime powers) mod n and takes gcd(a-1, n).
</details>

<details><summary>Why can direct polynomial root finding be ill-conditioned?</summary>
Small coefficient perturbations can move roots dramatically, especially for multiple/clustered roots (Wilkinson polynomial). Conditioning is worsened by large root magnitudes and repeated factors.
</details>

<details><summary>What is the Aberth-Ehrlich iteration?</summary>
It simultaneously approximates all roots with a Newton step corrected by a sum of inverse distances to other estimates, avoiding convergence to already-found roots.
</details>

<details><summary>Why do computational geometry implementations need robust orientation predicates?</summary>
Floating-point orientation signs can be wrong for nearly collinear points, breaking hull/triangulation combinatorics. Exact predicates (adaptive f64 expansions or integer arithmetic) preserve topological consistency.
</details>

<details><summary>When is simple gradient descent guaranteed to converge?</summary>
For a smooth convex function with L-Lipschitz gradient (or L-smooth) and step size `alpha <= 1/L`, gradient descent decreases the objective and converges to a minimizer.
</details>

<details><summary>What is projected gradient descent and where is it used?</summary>
An extension of gradient descent for constrained problems: take a gradient step then project onto the feasible set. Examples: simplex projection for portfolio weights, box constraints in MPC.
</details>

<details><summary>Name two tools for verifying Rust math kernels beyond unit tests.</summary>
`proptest` for randomized property tests and differential comparisons; `criterion` for performance; Kani/Verus for bounded formal proofs; Miri for UB checks in `unsafe` kernels; `rug`/high-precision references for numerical cross-checks.
</details>

<details><summary>How do you check a numerical linear solve reliably?</summary>
Compute both forward error versus a known solution (in tests) and backward/residual error `||Ax-b|| / (||A|| ||x|| + ||b||)`. Track condition number to interpret expected accuracy.
</details>
