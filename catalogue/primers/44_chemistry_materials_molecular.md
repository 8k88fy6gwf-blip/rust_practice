# Primer 44: Chemistry, Materials & Molecular Computing — Simulation, Cheminformatics & Computational Discovery

> Quantum chemistry, molecular mechanics, thermodynamics, kinetics, cheminformatics, crystallography, materials informatics, and Rust tooling for reproducible computational science.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Atoms, bonding, formulas, stoichiometry, units | [Primer 30 — Physics & Simulation](30_physics_scientific_simulation.md) |
| 2 | Quantum chemistry, molecular dynamics, thermodynamics/kinetics | `ALG-66`, `ALG-67`, [Primer 31 — Mathematics](31_mathematics_numerical_computing.md) |
| 3 | Cheminformatics, SMILES/formats, materials informatics | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |
| 4 | Reproducibility, data provenance, safety and ethics | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

Computational chemistry spans many scales (electrons, atoms, mesoscale, bulk materials). Every method makes approximations; know the model, units, convergence, and applicability domain before trusting a number.

## Foundations: atoms, molecules, and stoichiometry

Atoms are described by electron configuration; chemical bonds arise from quantum mechanical electron sharing/transfer (covalent, ionic, metallic, hydrogen bonding, van der Waals). Molecular formulas encode composition; molar mass sums standard atomic weights. **Stoichiometry** balances reactions so atom counts and charge are conserved; limiting reagents determine theoretical yield, with mole calculations `n = m / M` and concentration `c = n / V`.

Units and constants are frequent bug sources: use SI internally, convert carefully (Å vs nm vs bohr, kcal/mol vs kJ/mol, eV vs hartree, Kelvin vs Celsius). Scientific Rust benefits from newtypes (`struct Meters(f64)`) or `uom` to catch dimensional errors at compile time. Significant figures and measurement uncertainty should be propagated (Monte Carlo or analytic error propagation), not silently dropped.

## Quantum chemistry and molecular simulation

The time-independent Schrödinger equation `H psi = E psi` underlies electronic structure. **Hartree-Fock** approximates the many-electron wavefunction as an antisymmetric Slater determinant solved self-consistently; **DFT** replaces the wavefunction with electron density plus exchange-correlation functional approximations (LDA/GGA/hybrids), cheaper but functional-dependent. Basis sets (STO-3G, 6-31G*, cc-pVDZ) and basis-set superposition error matter. Post-HF (MP2, coupled cluster) and multireference methods are more accurate/costly. Validate geometry optimization and frequencies (imaginary frequencies indicate saddle points).

**Molecular mechanics** uses empirical force fields: bond stretching (harmonic), angle bending, dihedrals, and nonbonded Lennard-Jones + electrostatics (Ewald/PME for periodic systems). Force fields are parameter-specific; cutoffs, switching functions, and long-range corrections affect energies. **Molecular dynamics** integrates Newton's equations (Velocity Verlet, thermostat/barostat ensembles NVE/NVT/NPT), with timesteps ~1-2 fs for explicit hydrogen. Watch energy drift, equilibration, periodic boundary artifacts, and finite-size effects.

```rust
// Parse a flat Hill-style formula (e.g. "C6H12O6"); returns Err on unsupported syntax.
use std::collections::BTreeMap;

pub fn parse_formula(formula: &str) -> Result<BTreeMap<String, u32>, String> {
    let bytes = formula.as_bytes();
    let mut out: BTreeMap<String, u32> = BTreeMap::new();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_uppercase() {
            return Err(format!("expected element at byte {i}"));
        }
        let start = i;
        i += 1; // element symbol: one uppercase letter plus optional lowercase letters
        while i < bytes.len() && bytes[i].is_ascii_lowercase() { i += 1; }
        let elem = &formula[start..i];
        let num_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
        let count = if num_start == i {
            1
        } else {
            formula[num_start..i].parse::<u32>()
                .map_err(|_| format!("invalid count for {elem}"))?
        };
        if count == 0 { return Err(format!("zero count for {elem}")); }
        let slot = out.entry(elem.to_string()).or_insert(0);
        *slot = slot.checked_add(count).ok_or_else(|| format!("count overflow for {elem}"))?;
    }
    if out.is_empty() { return Err("empty formula".into()); }
    Ok(out)
}
```

This flat parser intentionally rejects parentheses, charges and hydrate separators instead of looping forever; for full chemical notation use a dedicated parser (`pymatgen`, `RDKit`) or add recursive group parsing with tests for `CH4`, `CO2`, `NaCl` and `Ca(OH)2`.

**Thermodynamics** links microscopic states to macroscopic observables: internal energy U, enthalpy H = U + PV, entropy S, Gibbs/Helmholtz free energies G/A. A reaction is spontaneous at constant T,P when ΔG < 0; equilibrium constants relate to ΔG° via `K = exp(-ΔG°/(RT))`. **Kinetics** describes rates and mechanisms: rate laws, Arrhenius `k = A exp(-Ea/(RT))`, transition-state theory, steady-state approximation, and numerical ODE integration of stiff systems (implicit methods like BDF/Rosenbrock).

## Cheminformatics and materials informatics

Molecular representations: connection tables (MOL/SDF), SMILES, InChI, canonical identifiers, fingerprints (ECFP/Morgan), molecular graphs, 3D conformers. Cheminformatics tasks include canonicalization, substructure search, descriptors, similarity (Tanimoto), QSAR/QSPR modeling, and reaction mapping. Stereo/tautomer/protonation state handling is hard—validate against reference toolkits (RDKit/Open Babel).

Materials data includes crystal structures (CIF), symmetry/space groups, reciprocal lattices, X-ray diffraction patterns, electronic band structures, phonons, and finite-element/phase-field simulations. **Materials informatics** uses databases (Materials Project, ICSD, AFLOW) with ML potentials/descriptors; beware data leakage, sparse coverage, and extrapolation. Graph neural networks and equivariant models (e3nn/nequIP style) are active research, but classical simulation remains essential for validation.

## Rust ecosystem & crates

| Crate / tool | Use |
|---|---|
| `uom` | Compile-time units and dimensional analysis |
| `nalgebra` / `ndarray` | Geometry, matrices, tensors, ODE/PDE grids |
| `rayon` | Parallel force evaluation, MD sweeps, parameter scans |
| `serde` / `csv` / `polars` | Chemical datasets, assay tables, provenance |
| `petgraph` | Molecular graphs, reaction networks, crystal connectivity |
| `chemfiles` Rust bindings | Reading/writing molecular simulation trajectories (check version/API) |
| `rustfft` | Spectroscopy/signal and periodic PDE methods |
| `rerun` / `plotters` | Visualization and scientific diagnostics |

Calling mature C/C++/Fortran libraries (LAPACK, libint, RDKit, OpenMM, ASE) via FFI is normal in production computational chemistry; isolate unsafe FFI, validate versions, and document build prerequisites. For education, implement small kernels in pure Rust (harmonic oscillator, LJ MD, thermochemistry, graph descriptors).

## Reproducibility, safety, and verification

- Record method, basis set/force field, software/version, random seeds, geometry/input files, and convergence thresholds.
- Validate numerical convergence (grid, timestep, cutoff, basis), compare against reference datasets, and report uncertainties.
- Check physical invariants: conservation of mass/charge/energy, symmetry, positive heat capacities, detailed balance where applicable.
- **Safety:** many chemicals/reactions are hazardous; simulations are not substitutes for lab safety and regulatory/toxicity assessment. Avoid giving operational synthesis instructions; follow institutional EHS and chemical regulations.

## Hands-on exercises

1. Implement formula parsing, molar mass, and reaction balancing with charge/atom conservation checks.
2. Build a 1D/2D Lennard-Jones MD simulation with Velocity Verlet and measure energy drift/timestep convergence.
3. Solve a stiff kinetic ODE system (e.g., Robertson or simple Michaelis-Menten) with adaptive implicit methods and compare.
4. Compute thermodynamic equilibrium constants vs temperature from enthalpy/entropy data and plot species distribution.
5. Parse SMILES-like molecular graphs; compute atom counts, rings, and simple descriptors/fingerprints.
6. Parse a CIF crystallographic file and compute lattice volumes/space-group symmetries.

## Further reading

- [SciPy documentation — scientific computing reference](https://docs.scipy.org/doc/scipy/)
- [Rust `uom` documentation](https://docs.rs/uom/latest/uom/)
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/)
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/)
- [Rust `petgraph` documentation](https://docs.rs/petgraph/latest/petgraph/)
- [NIST Chemistry WebBook](https://webbook.nist.gov/chemistry/)
