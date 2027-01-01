# Physics & Scientific Simulation — Active Recall Q&A Bank

Companion to [Primer 30 — Physics & Scientific Simulation](../catalogue/primers/30_physics_scientific_simulation.md). Covers numerical integration, N-body/MD, Monte Carlo, PDEs, spectral methods, and quantum simulation.

<details><summary>Why is velocity Verlet preferred over explicit Euler for Hamiltonian mechanics?</summary>
Velocity Verlet is symplectic and time-reversible, so energy error stays bounded over long integrations. Explicit Euler systematically adds or removes energy and is not time-reversible.
</details>

<details><summary>Write the velocity Verlet update for force-based dynamics.</summary>
`v += 0.5 * (F/m) * dt`, `x += v * dt`, recompute `F(x)`, then `v += 0.5 * (F/m) * dt`. Each step uses one new force evaluation while reusing the previous acceleration.
</details>

<details><summary>What is the minimum-image convention?</summary>
In a periodic box of length `L`, a pair separation component is replaced by `dx - L*round(dx/L)`, selecting the shortest periodic image so each pair interacts once with distance consistent with the periodic system.
</details>

<details><summary>How does Barnes-Hut reduce N-body cost and what accuracy parameter controls it?</summary>
It builds a spatial octree and approximates distant groups by their center of mass, accepting a node when `size/distance < theta`. Larger theta is faster but less accurate; validate force error against direct summation.
</details>

<details><summary>Write the Lennard-Jones potential and explain the repulsive and attractive terms.</summary>
`V(r) = 4 epsilon [(sigma/r)^12 - (sigma/r)^6]`. The `r^-12` term models Pauli repulsion at short range; `-r^-6` is the attractive van der Waals tail. Minimum energy is `-epsilon` at `r = 2^(1/6) sigma`.
</details>

<details><summary>What is the purpose of a thermostat in molecular dynamics?</summary>
A thermostat couples simulated particles to a heat bath so average kinetic temperature matches a target. Berendsen rescaling is simple but does not generate the exact canonical ensemble; Langevin or Nosé-Hoover methods improve sampling.
</details>

<details><summary>State the 2D Ising Hamiltonian and the Metropolis flip energy.</summary>
`H = -J sum_{<ij>} s_i s_j`. Flipping spin `s_i` changes energy by `delta E = 2 J s_i sum_{neighbors} s_j`; accept with probability `min(1, exp(-beta delta E))`.
</details>

<details><summary>Why does Wolff cluster updating help near the Ising critical point?</summary>
Single-spin Metropolis suffers critical slowing down because correlated domains flip slowly. Wolff grows and flips a whole same-spin cluster with probability controlled by `1 - exp(-2 beta J)`, reducing autocorrelation time.
</details>

<details><summary>What lattice Boltzmann collision model does D2Q9 BGK use?</summary>
`f_i <- f_i + omega (f_i^eq - f_i)`, relaxing distributions toward the discrete Maxwellian equilibrium with relaxation parameter omega. Smaller omega means higher kinematic viscosity `nu = (1/omega - 1/2)/3`.
</details>

<details><summary>Why does split-step Fourier conserve wavefunction norm?</summary>
Each substep multiplies Fourier amplitudes by unit-modulus phases, and the FFT is unitary up to normalization. Products of unitary operators preserve the L2 norm up to floating-point error.
</details>

<details><summary>What is the second-order Strang splitting for Schrödinger propagation?</summary>
Apply half of the potential phase, then the full kinetic phase in Fourier space, then the second half of the potential phase. This symmetric composition cancels the first-order split error.
</details>

<details><summary>Compare finite difference, finite element, spectral, and particle methods for PDEs.</summary>
Finite differences are simple on structured grids; finite elements handle complex geometry and variational forms; spectral methods are exponentially accurate for smooth periodic domains; particle methods (SPH/LBM) handle free surfaces/complex flows but need validation.
</details>

<details><summary>How large can an exact statevector simulator be?</summary>
Memory is `2^n` complex amplitudes (16 bytes each), so 30 qubits needs about 16 GiB just for amplitudes. Practical pure-state simulation on a workstation is usually ~25-30 qubits; special structure or approximation is needed beyond that.
</details>

<details><summary>What does measuring one qubit do to a statevector?</summary>
Sample outcome 0 or 1 with marginal probability computed from amplitudes, set amplitudes inconsistent with the outcome to zero, then renormalize. This collapses entanglement and changes subsequent measurement distributions.
</details>

<details><summary>Why are unit tests alone insufficient for scientific kernels?</summary>
Tests may pass at one input while numerical error, instability, or convergence issues remain. Add convergence studies (halve dt/dx), invariant checks (energy, mass, norm), analytical solutions, and Monte Carlo uncertainty estimates.
</details>

<details><summary>How do you estimate Monte Carlo integration error?</summary>
For independent samples with variance `sigma^2`, the standard error of the mean scales as `sigma/sqrt(N)`. Report confidence intervals and use variance reduction techniques such as antithetic variates or importance sampling.
</details>

<details><summary>Why is deterministic summation order important for reproducibility?</summary>
Floating-point addition is not associative. Parallel reductions or changing thread schedules can change low-order bits and sometimes trigger chaos in nonlinear simulations; fixed reduction trees or compensated summation improve reproducibility.
</details>

<details><summary>What should a simulation log for reproducibility?</summary>
Code commit/version, all parameters, RNG seeds and algorithm, floating-point precision/compiler flags, hardware/thread count, and output checksums or reference invariants.
</details>

<details><summary>Name two Rust crates for scientific computing and their roles.</summary>
`nalgebra` provides dense linear algebra and geometric types; `ndarray` provides N-dimensional arrays and slicing; `rustfft` provides high-performance FFTs; `rayon` parallelizes data-parallel kernels.
</details>

<details><summary>How do you validate an N-body or lattice solver against a reference?</summary>
Compare invariant quantities and observables against direct/brute-force implementations or analytic solutions on small systems, then run resolution/timestep convergence tests and scaling benchmarks.
</details>
