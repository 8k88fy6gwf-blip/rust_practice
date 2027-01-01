# Primer 30: Physics & Scientific Simulation — Numerical Methods, Mechanics & Quantum Computing

> From symplectic ODE integrators and N-body/MD simulations to PDEs, Monte Carlo, spectral methods, and quantum statevector simulators — with practical numerical analysis and Rust implementation patterns.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | ODE integrators, energy, stability, units | `ALG-35`, `ALG-65`, `ALG-66` |
| 2 | Statistical physics, Monte Carlo, PDEs/fluids via LBM | `ALG-67`, `ALG-68`, [Primer 31 — Mathematics](31_mathematics_numerical_computing.md) |
| 3 | Spectral methods, FFT, quantum simulation | `ALG-69`, `ALG-70` |
| 4 | Verification: convergence, invariants, reproducibility | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

Use physical intuition to choose methods, then treat every result as a numerical claim requiring convergence tests, conservation checks, and uncertainty quantification.

## Dynamics and symplectic integration

For ODEs `dx/dt = f(x, t)`, explicit Euler is simple but non-symplectic and drifts energy (usually gaining energy on oscillators). Runge-Kutta (`RK4`, adaptive Dormand-Prince) gives high accuracy for general smooth systems. Hamiltonian systems such as `q' = p`, `p' = -dV/dq` benefit from **symplectic** integrators: velocity Verlet (leapfrog) is time-reversible and bounded in energy error over long runs.

```rust
#[derive(Clone)]
struct Body { pos: [f64; 3], vel: [f64; 3], mass: f64 }

fn gravity_acc(bodies: &[Body]) -> Vec<[f64; 3]> {
    let mut acc = vec![[0.0; 3]; bodies.len()];
    for i in 0..bodies.len() {
        for j in i + 1..bodies.len() {
            let r: Vec<f64> = (0..3).map(|d| bodies[j].pos[d] - bodies[i].pos[d]).collect();
            let r2 = r.iter().map(|x| x * x).sum::<f64>() + 1e-9;
            let inv_r3 = 1.0 / (r2 * r2.sqrt());
            for d in 0..3 {
                let a = r[d] * inv_r3;
                acc[i][d] += a * bodies[j].mass;
                acc[j][d] -= a * bodies[i].mass;
            }
        }
    }
    acc
}
```

**Verlet**: `v += 0.5 a dt; x += v dt; recompute a; v += 0.5 a dt`. Tests should track total energy, momentum, and angular momentum. For dielectric/softening potentials, document softening `epsilon` and use it consistently in force and potential so energy stays conservative.

For many particles, direct `O(N^2)` forces are only viable for small systems. **Barnes-Hut** octrees (`ALG-65`) approximate far clusters as their center of mass, reducing to `O(N log N)` for an opening-angle parameter `theta`; validate force error versus direct sums and energy drift at multiple `theta`.

## Molecular dynamics and statistical mechanics

The Lennard-Jones potential `V(r) = 4 epsilon [(sigma/r)^12 - (sigma/r)^6]` models van der Waals attraction and Pauli repulsion; the force is radial. Use periodic boundaries with the minimum-image convention and wrap coordinates carefully. Velocity Verlet plus neighbor/cell lists gives stable trajectories for small timesteps. Thermostats (Berendsen velocity rescaling, Nosé-Hoover, Langevin) control temperature; underdamped Langevin better samples canonical ensembles than simple global rescaling.

The 2D Ising model `H = -J sum_{<ij>} s_i s_j` demonstrates phase transitions and Monte Carlo. Metropolis updates satisfy detailed balance with acceptance `min(1, exp(-beta * delta E))`. Near criticality, single-spin flips suffer critical slowing down; the **Wolff cluster** algorithm flips a connected same-spin cluster grown with probability `1 - exp(-2 beta J)`. Measure energy, magnetization, specific heat, susceptibility, and autocorrelation times.

Fluid PDEs: finite differences, finite volumes, finite elements, spectral methods, particle methods (SPH), and **Lattice Boltzmann** (`D2Q9`) all discretize continuum mechanics differently. In LBM, collision relaxes distributions toward Maxwellian equilibrium with relaxation parameter `omega`; viscosity is `nu = (1/omega - 1/2)/3`. Check mass/momentum conservation, analytic shear-wave decay, and grid convergence.

## Spectral methods and quantum simulation

FFT-based spectral derivatives achieve exponential accuracy for smooth periodic problems. The time-dependent Schrödinger equation `i dpsi/dt = [-1/2 d^2/dx^2 + V(x)] psi` is solved efficiently by **split-step Fourier**: apply half potential phase, FFT to momentum space and apply kinetic phase `exp(-i k^2 dt/2)`, inverse FFT, then the second half potential phase. Splitting is second-order accurate and unitary, conserving norm. Validate against analytic Gaussian wavepacket spreading `sigma_x^2(t) = sigma^2 + t^2/(4 sigma^2)` (in units `hbar = m = 1`).

Quantum circuits simulate pure states as complex vectors of `2^n` amplitudes. Single-qubit gates are `2x2` unitaries applied to pairs of amplitudes; controlled gates condition on a control bit. Measurement samples according to Born rule `p(i) = |a_i|^2` and collapses to the observed subspace. Statevector simulation needs exponential memory; exact simulation of ~25-30 qubits approaches workstation limits, motivating tensor-network and stabilizer specializations.

## Units, error analysis, and reproducibility

- Use SI units consistently; store constants with uncertainty and document unit boundaries. Crates like `uom` encode units in the type system.
- **Timestep convergence:** halve `dt` and check error order. For stochastic methods, report Monte Carlo standard error `sigma/sqrt(N)` and use independent seeds.
- **Invariants:** conservation laws, positive densities, normalized probabilities, and symmetry checks catch bugs earlier than visual plots.
- **Reproducibility:** log git commit, parameters, seeds, platform, and numerical precision. Deterministic floating-point reductions require fixed summation order.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `nalgebra` / `ndarray` | Dense linear algebra and N-D arrays |
| `rayon` | Data-parallel force evaluation, sweeps, and FFT batches |
| `rustfft` | Production-grade FFTs for spectral methods |
| `num-complex` | Complex arithmetic for quantum/spectral code |
| `ode-solvers` / `differential-equations` | ODE/PDE solver ecosystems (validate APIs and accuracy) |
| `rerun` / `plotters` | Scientific visualization and logging |
| `uom` | Compile-time physical units |
| `rand` / `rand_chacha` | Reproducible PRNGs for Monte Carlo |

## Testing and verification

Test conserved quantities tolerance-wise over long runs, compare approximate methods (Barnes-Hut, integrators, lattice) against analytic or brute-force references, and assert convergence rates under refinement. Use `proptest` for invariants (e.g., antisymmetric pair forces, probability normalization) and benchmark `cargo bench`. Profile memory bandwidth before parallelizing: scientific kernels are often bandwidth-bound, not FLOP-bound.

## Hands-on exercises

1. Implement RK4 and velocity Verlet for a harmonic oscillator and compare energy drift over 10^5 steps.
2. Build a Barnes-Hut octree and plot force error vs opening angle on a Plummer sphere.
3. Simulate a Lennard-Jones fluid with cell lists; measure radial distribution function and diffusion.
4. Implement Wolff and Metropolis Ising sweeps and estimate autocorrelation near `T_c`.
5. Add bounce-back walls to the D2Q9 solver and reproduce a Poiseuille velocity profile.
6. Run split-step Schrödinger for a harmonic oscillator potential and check interference revivals.

## Further reading

- [Barnes & Hut N-body paper (Nature abstract)](https://www.nature.com/articles/324446a0)
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/)
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/)
- [Quantum Computing reference — Nielsen & Chuang publisher page](https://www.cambridge.org/core/books/quantum-computation-and-quantum-information/01E10196D0A682A6AEFFEA52D53BE9AE)
- [SciPy documentation — scientific computing concepts](https://docs.scipy.org/doc/scipy/)
