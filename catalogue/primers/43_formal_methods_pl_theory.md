# Primer 43: Formal Methods & Programming Language Theory — Proofs, Types, Model Checking & Verified Rust

> Semantics, types, logics, SAT/SMT, model checking, abstract interpretation, refinement types, separation logic, and practical Rust verification with Kani, Verus, Miri, and proof assistants.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Logic, deductive proofs, semantics, types and lambda calculus | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 2 | SAT/SMT, model checking, temporal logics, abstract interpretation | `ALG-96`, [Primer 23 — Compilers & VMs](23_compilers_interpreters_vms.md) |
| 3 | Rust verification: types, contracts, Kani, Verus, unsafe/loom | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 4 | Proof assistants, verified compilers/systems, research frontiers | [Primer 41 — Architecture & Performance](41_computer_architecture_performance.md) |

Testing samples behaviors; formal methods reason about **all** behaviors within a model. The hard part is usually writing the right specification and keeping model and implementation aligned.

## Logics, semantics, and type theory

Propositional logic has booleans, implication, and satisfiability; first-order logic adds quantifiers and predicates over domains; higher-order logic and dependent type theory let types depend on values. Proof systems include natural deduction, sequent calculus, resolution, and Hilbert systems; soundness ensures provable statements are true, completeness that true statements are provable (for the logic).

Programming language semantics:
- **Operational** (small-step/big-step transitions),
- **Denotational** (mathematical meanings/compositionality),
- **Axiomatic** (Hoare triples `{P} c {Q}` / weakest preconditions).

The simply typed lambda calculus introduces function types and beta reduction; System F adds polymorphism; dependent types unify types and terms. Soundness of a type system guarantees well-typed programs do not get stuck (progress + preservation). Real languages add effects, mutability, lifetimes, concurrency, and unsafe escape hatches.

## SAT, SMT, and model checking

**SAT** decides Boolean satisfiability; CDCL solvers (`ALG-96`) use watched literals, clause learning, VSIDS, and restarts. **SMT** extends SAT with theories (linear arithmetic, bitvectors, arrays, strings, uninterpreted functions) via DPLL(T) and theory solvers. SMT is the engine behind symbolic execution, bounded model checking, refinement types, and contract verification.

**Temporal logic** specifies reactive/concurrent systems: LTL (`G`, `F`, `X`, `U`) and CTL. Explicit-state model checking explores a finite transition system and checks properties (safety: bad state unreachable; liveness: eventually something happens) using DFS, strongly connected components, and partial-order reduction. Symbolic model checking uses BDDs/SAT; abstraction and CEGAR scale to larger systems.

**Abstract interpretation** computes sound over-approximations of program states (intervals, octagons, polyhedra) to prove absence of runtime errors. Tradeoff: precision vs cost; widening ensures termination but may lose precision.

## Deductive verification and Rust

Deductive verification generates verification conditions from specifications and discharges them with SMT solvers or interactive proofs:
- **Hoare logic / weakest precondition**: `{P} x := e {Q}` requires `P => Q[x := e]`.
- **Separation logic**: `P * Q` asserts disjoint heap regions, enabling local reasoning about pointers and ownership — conceptually aligned with Rust's ownership/borrowing.
- **Refinement types**: types carry logical predicates (Liquid Haskell, Flux for Rust).
- **Contracts**: preconditions, postconditions, loop invariants, termination measures.

Rust verification tools:
- **Kani**: bounded model checking for Rust/MIR using CBMC; proves properties up to a bounded unwinding depth, excellent for unsafe blocks, integer overflow, bounds checks, and state machines. Use `kani::any()` symbolic inputs, `kani::assume`, and `#[kani::proof]`.
- **Verus**: Rust-embedded specification/proof language with linear/ghost types, invariants over ownership and permissions; supports quantified specs and SMT-backed proofs (with limitations/unsafe boundaries).
- **Prusti / Creusot / MIRAI / Flux**: contract/refinement/abstract-interpretation tools with varying maturity.
- **Miri + loom**: dynamic undefined-behavior and concurrency interleaving detection (testing-adjacent, not full proofs).
- **TLA+/Apalache**: specification of concurrent/distributed protocols before implementation (`TLC` model checker, `Apalache` symbolic); Coq, Lean 4, Isabelle/HOL, Agda for deep mathematics and verified systems.

```rust
// Kani-style proof harness (illustrative; run with `cargo kani`).
#[cfg(kani)]
mod proofs {
    #[kani::proof]
    fn checked_add_does_not_wrap() {
        let a: u8 = kani::any();
        let b: u8 = kani::any();
        kani::assume(a as u16 + b as u16 <= 255);
        assert_eq!(a.checked_add(b), Some(a + b));
    }
}
```

## Research frontiers and verified systems

Verified compilers (CompCert), verified OS kernels (seL4), verified cryptography (HACL*, EverCrypt, fiat-crypto), verified storage/network stacks, and proof-carrying code show large systems can be verified with heroic effort. Rust's ownership enables safe systems programming; `unsafe` still needs formal/dynamic verification. The future likely combines types + contracts + SMT with proof automation and smart specifications.

## Practical verification workflow

1. Write precise specs/invariants (state machines, data-structure invariants, safety properties); keep specs reviewable and executable where possible.
2. Use strong types to make illegal states unrepresentable; leverage typestates/const generics.
3. Add property-based tests and fuzzing; then Kani for bounded unsafe/edge-case proofs and loom for concurrency.
4. For critical invariants, attempt Verus/Prusti or model the protocol in TLA+/Alloy to find design bugs early.
5. Re-run proofs in CI; avoid brittle proofs and document assumptions (trusted base, bounds, environment).

## Rust ecosystem & tools

| Tool | Use |
|---|---|
| Kani | Bounded model checking of Rust/MIR with CBMC |
| Verus | Rust specification/proof language with SMT |
| Prusti, Creusot, MIRAI, Flux | Contracts/refinement/abstract interpretation for Rust |
| TLA+ / Apalache / TLC | Distributed/concurrent protocol modeling and model checking |
| Alloy | Bounded relational modeling for designs |
| Coq, Lean 4, Isabelle/HOL | Interactive theorem provers |
| Miri, loom | UB detection and concurrency interleaving exploration |
| `proptest`, `cargo-fuzz` | Property/fuzz testing complementing proofs |

## Hands-on exercises

1. Encode a small imperative language in operational semantics and prove type safety (progress/preservation) on paper or in Lean.
2. Implement an LTL model checker for finite Kripke structures and verify mutual exclusion/deadlock freedom.
3. Write Kani proofs for a sorting network, a ring buffer, and integer overflow safety.
4. Specify and verify a Vec-like push/pop invariant with Verus or Prusti.
5. Model Raft leader election safety in TLA+ and run TLC on small configurations.
6. Compare model checking, SMT contracts, and testing on the same bug to understand strengths/costs.

## Further reading

- [Kani Rust Verifier documentation](https://model-checking.github.io/kani/)
- [Verus guide](https://verus-lang.github.io/verus/guide/)
- [Lean theorem prover](https://lean-lang.org/)
- [TLA+ resources (Leslie Lamport)](https://lamport.azurewebsites.net/tla/tla.html)
- [The Rust Reference](https://doc.rust-lang.org/reference/)
- [Coq proof assistant](https://coq.inria.fr/)
- [Apalache TLA+ model checker](https://apalache-mc.org/)
