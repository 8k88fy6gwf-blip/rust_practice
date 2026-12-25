//! Project 96: Formal Verification & SMT Solver Engine
//!
//! Pure-`std` DPLL SAT solver with unit propagation over DIMACS-style CNF clauses
//! (variables numbered `1..=num_vars`; negative literals denote negation).

/// A CNF formula represented as a list of clauses of signed literals.
pub type Cnf = Vec<Vec<i32>>;

/// Solves `clauses` over variables `1..=num_vars` using DPLL with unit propagation.
/// Returns `Some(model)` where `model[v]` is the truth value of variable `v + 1`,
/// or `None` if the formula is unsatisfiable.
pub fn solve_dpll(num_vars: usize, clauses: &Cnf) -> Option<Vec<bool>> {
    let _ = (num_vars, clauses);
    todo!("implement DPLL with unit propagation and backtracking")
}

/// Checks whether a full boolean `model` (0-indexed for variables `1..=n`)
/// satisfies every clause in `clauses`.
pub fn verify_model(clauses: &Cnf, model: &[bool]) -> bool {
    let _ = (clauses, model);
    todo!("ensure every clause has at least one true literal")
}
