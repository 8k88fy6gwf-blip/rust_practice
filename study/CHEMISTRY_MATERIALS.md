# Chemistry, Materials & Molecular Computing — Active Recall Q&A Bank

Companion to [Primer 44 — Chemistry, Materials & Molecular Computing](../catalogue/primers/44_chemistry_materials_molecular.md). Covers stoichiometry, quantum chemistry, MD, thermodynamics, kinetics, cheminformatics, materials, and Rust tooling.

<details><summary>How do you compute molar mass and why is formula parsing tricky?</summary>
Sum atomic weights times element counts. Parsing must handle multi-letter symbols (Cl vs C+l), suffixes, parentheses/nested groups, hydrates, and charges; naive character splitting breaks on two-letter elements.
</details>

<details><summary>Why use typed units/newtypes in scientific Rust?</summary>
Unit mix-ups (Å vs nm, eV vs hartree, K vs °C, kcal vs kJ) cause silent factor-of-10+ errors. Newtypes or `uom` catch dimensional mistakes at compile time and document interfaces.
</details>

<details><summary>What is the Hartree-Fock approximation?</summary>
It approximates the many-electron wavefunction as an antisymmetric Slater determinant and solves coupled one-electron equations self-consistently, capturing exchange exactly but missing electron correlation.
</details>

<details><summary>What does DFT add and what is its main limitation?</summary>
Density Functional Theory computes ground-state properties from electron density with lower cost than wavefunction methods. Accuracy depends on the approximate exchange-correlation functional (LDA/GGA/hybrid), especially for dispersion, strongly correlated, and excited states.
</details>

<details><summary>What is a basis set?</summary>
A finite set of functions used to expand molecular orbitals. Larger/more flexible basis sets improve accuracy but increase cost; small basis sets suffer basis-set superposition and poor geometry/energies.
</details>

<details><summary>What terms appear in typical molecular mechanics force fields?</summary>
Bond stretching (harmonic), angle bending, dihedral/torsion potentials, and nonbonded Lennard-Jones plus electrostatic (Coulomb, often Ewald/PME for periodic systems). Parameters are force-field and atom-type specific.
</details>

<details><summary>Why do MD simulations need timesteps around 1–2 fs with explicit hydrogens?</summary>
Hydrogen stretches and bends are the fastest vibrations; too-large timesteps alias high frequencies and cause energy drift/instability. Constraints (SHAKE/LINCS) allow larger steps in some setups.
</details>

<details><summary>What is the difference between NVE, NVT, and NPT ensembles?</summary>
NVE conserves particles, volume, and energy; NVT fixes temperature via a thermostat; NPT also controls pressure via a barostat. Ensembles correspond to different thermodynamic conditions and fluctuation formulas.
</details>

<details><summary>State the Gibbs free energy criterion for spontaneity.</summary>
At constant temperature and pressure, a process is spontaneous in the direction of negative ΔG (`ΔG = ΔH - TΔS`). Equilibrium occurs at ΔG = 0; `K = exp(-ΔG°/(RT))`.
</details>

<details><summary>What is the Arrhenius equation?</summary>
`k = A exp(-Ea/(RT))`: rate constant increases exponentially with temperature and decreases with activation energy Ea. A is the pre-exponential factor capturing collision/orientation/entropy effects.
</details>

<details><summary>Why are stiff ODEs hard for explicit integrators?</summary>
Fast and slow timescales force tiny stable step sizes for explicit methods, making long simulations impractical. Implicit/BDF/Rosenbrock solvers handle stiffness with nonlinear solves and adaptive steps.
</details>

<details><summary>What is SMILES and what are its limitations?</summary>
A line notation for molecular connectivity using atom symbols, bond symbols, branches, rings, and stereochemistry markers. It is compact but non-canonical variants/tautomers/stereo and aromaticity require careful parsing and canonicalization.
</details>

<details><summary>What is a molecular fingerprint and Tanimoto similarity?</summary>
A bit vector/hashed representation of substructures/features (e.g., Morgan/ECFP). Tanimoto = intersection/union of set bits measures structural similarity for search and clustering.
</details>

<details><summary>What is a CIF file used for?</summary>
Crystallographic Information File describes crystal unit cells, atom positions, symmetry operations/space groups, and experimental metadata; software uses it to compute geometries, diffraction, and periodic structures.
</details>

<details><summary>Why is data leakage common in materials/chemistry ML?</summary>
Random splits can place near-duplicate polymorphs, same-material variants, or DFT-computed labels across train/test, inflating accuracy. Use grouped splits by material family/prototype/composition and external validation.
</details>

<details><summary>What are good invariants to test in molecular simulation code?</summary>
Energy/momentum conservation (NVE), correct equilibrium geometry (zero forces), symmetric neighbor lists/forces, periodic boundary minimum-image consistency, and convergence under timestep/cutoff refinement.
</details>

<details><summary>Why keep provenance and raw inputs in computational chemistry?</summary>
Results depend on geometry, basis/force field, functional, software version, grid, and convergence settings. Without provenance, reproductions and comparisons are impossible.
</details>

<details><summary>Name key Rust crates/tools for computational chemistry.</summary>
`uom` (units), `nalgebra`/`ndarray` (linear algebra/grids), `rayon` (parallel sweeps), `petgraph` (molecular graphs), `polars`/`serde` (datasets), `rustfft` (spectroscopy/periodic), and FFI bindings to mature chemistry libraries when needed.
</details>

<details><summary>What are the safety and regulatory limits of computational chemistry?</summary>
Simulation output does not replace laboratory safety, toxicity/regulatory assessment, or institutional EHS review. Do not use simulations to justify unsafe handling of chemicals or to provide operational hazardous synthesis instructions.
</details>

<details><summary>How do you parse chemical formulas with parentheses/groups?</summary>
Use a recursive descent parser for elements, counts, parentheses `(...)n`, and hydrates, expanding groups multiplicatively and summing element counts. Test nested groups and multi-letter symbols.
</details>
