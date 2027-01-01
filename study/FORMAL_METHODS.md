# Formal Methods & Programming Language Theory — Active Recall Q&A Bank

Companion to [Primer 43 — Formal Methods & PL Theory](../catalogue/primers/43_formal_methods_pl_theory.md). Drill semantics, types, SAT/SMT, temporal logic, verification tools, and Rust proof engineering.

<details><summary>What is the difference between soundness and completeness in logic?</summary>
Soundness: every provable statement is true (no false proofs). Completeness: every true statement (within the logic) is provable. A tool may be sound but incomplete (can't prove all true properties) or unsound (dangerous).
</details>

<details><summary>What are the three main styles of programming language semantics?</summary>
Operational semantics defines execution via transition rules; denotational maps programs to mathematical objects compositionally; axiomatic semantics uses logical assertions/Hoare triples about program state.
</details>

<details><summary>What do progress and preservation guarantee for a type system?</summary>
Progress: a well-typed non-terminal program can take a step (not stuck). Preservation: a step from a well-typed term yields another well-typed term. Together they imply well-typed programs do not get stuck.
</details>

<details><summary>What is a Hoare triple and weakest precondition?</summary>
`{P} c {Q}` means if P holds before c and c terminates, Q holds after. The weakest precondition wp(c, Q) is the weakest initial condition guaranteeing Q after c; verification checks P => wp(c, Q).
</details>

<details><summary>What is separation logic and why does it fit Rust?</summary>
It extends Hoare logic with separating conjunction `P * Q` for disjoint heap regions and ownership/fractional permissions. Rust's ownership and borrowing embody similar disjointness and aliasing rules.
</details>

<details><summary>What is the difference between SAT and SMT?</summary>
SAT decides Boolean formula satisfiability. SMT adds theories (integers/reals, bitvectors, arrays, strings, uninterpreted functions) and combines a SAT core with theory solvers.
</details>

<details><summary>What techniques make CDCL SAT solvers fast?</summary>
Two-watched literals for unit propagation, 1-UIP clause learning, backjumping, VSIDS activity heuristic, clause database reduction, and restarts.
</details>

<details><summary>What is bounded model checking?</summary>
Unrolls program executions up to a bound (k steps) and encodes reachability of bad states as SAT/SMT; bounded proofs are complete up to depth k, not unbounded proofs. Kani uses this for Rust/MIR.
</details>

<details><summary>What is the difference between safety and liveness properties?</summary>
Safety: "nothing bad happens" (e.g., mutual exclusion violation is unreachable within finite prefix). Liveness: "something good eventually happens" (e.g., every request eventually gets a response), requiring fairness/well-foundedness.
</details>

<details><summary>What do LTL operators G, F, X, U mean?</summary>
G: always/globally; F: eventually/finally; X: next state; U: until (`p U q`: p holds until q becomes true). They describe temporal ordering over all executions.
</details>

<details><summary>What is CEGAR?</summary>
Counterexample-Guided Abstraction Refinement: model check an abstract system; if spurious counterexample arises, refine the abstraction and repeat until a real bug or verified property.
</details>

<details><summary>What is abstract interpretation?</summary>
Soundly over-approximating the set of reachable states with abstract domains (intervals, octagons, polyhedra). Widening accelerates convergence at precision cost; useful for proving absence of runtime errors.
</details>

<details><summary>What can Kani verify and what are its limits?</summary>
Kani verifies Rust (including unsafe) properties with symbolic inputs up to bounded loop/recursion unwinding. It can miss bugs beyond the bound unless harnesses establish sufficient unwinding proofs; environment/model assumptions must be encoded.
</details>

<details><summary>What is Verus and what key concepts does it add to Rust?</summary>
Verus embeds specifications and proofs in Rust using ghost/spec code, quantifiers, and linear permission/ownership reasoning; SMT discharges verification conditions, with limitations on trusted/unsafe code.
</details>

<details><summary>Why use a refinement type system?</summary>
Refinement types attach logical predicates to types (e.g., `{v: i32 | v > 0}`) so the type checker verifies index/bounds/nonzero invariants at compile time, catching whole classes of bugs with SMT assistance.
</details>

<details><summary>What is TLA+ good for compared to Rust verification?</summary>
TLA+ models high-level concurrent/distributed algorithms and temporal properties independent of implementation, finding design-level bugs (split brain, lost updates) before coding. It doesn't prove the Rust code matches the spec.
</details>

<details><summary>How does loom differ from formal proof tools?</summary>
Loom exhaustively explores possible interleavings of a bounded concurrent Rust test harness under the C++ memory model, finding actual ordering bugs. It verifies tests/scenarios, not unbounded proofs.
</details>

<details><summary>What is a trusted computing base (TCB) in formal verification?</summary>
The set of tools, hardware, specs, and unchecked assumptions that must be trusted for a proof to guarantee real correctness. Smaller TCB means stronger assurance.
</details>

<details><summary>Why are specifications often harder than proofs?</summary>
A proof only shows implementation matches spec. Wrong/incomplete specs can verify the wrong behavior; writing precise, reviewable specs tied to user intent is a major source of difficulty.
</details>

<details><summary>Name key Rust formal-methods tools and proof assistants.</summary>
Kani (bounded model checking), Verus (SMT-backed specs/proofs), Prusti/Creusot/MIRAI/Flux (contracts/refinement/abstract interpretation), TLA+/Apalache for protocols, and Coq/Lean/Isabelle for deep proofs.
</details>
