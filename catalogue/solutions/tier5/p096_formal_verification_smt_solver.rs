//! Project 96: Formal Verification & SMT Solver Engine
//!
//! Pure-`std` DPLL SAT solver with unit propagation over DIMACS-style CNF clauses
//! (variables numbered `1..=num_vars`; negative literals denote negation).

/// A CNF formula represented as a list of clauses of signed literals.
pub type Cnf = Vec<Vec<i32>>;

fn eval_lit(lit: i32, assign: &[Option<bool>]) -> Option<bool> {
    let var = lit.unsigned_abs() as usize - 1;
    let val = *assign.get(var)?;
    val.map(|b| if lit > 0 { b } else { !b })
}

fn dpll(clauses: &Cnf, assign: &mut [Option<bool>]) -> bool {
    // Unit propagation loop.
    loop {
        let mut propagated = false;
        let mut all_sat = true;

        for clause in clauses {
            let mut sat = false;
            let mut unassigned_count = 0usize;
            let mut last_unassigned = 0i32;

            for &lit in clause {
                match eval_lit(lit, assign) {
                    Some(true) => {
                        sat = true;
                        break;
                    }
                    Some(false) => {}
                    None => {
                        unassigned_count += 1;
                        last_unassigned = lit;
                    }
                }
            }

            if sat {
                continue;
            }
            all_sat = false;
            if unassigned_count == 0 {
                return false;
            }
            if unassigned_count == 1 {
                let var = last_unassigned.unsigned_abs() as usize - 1;
                assign[var] = Some(last_unassigned > 0);
                propagated = true;
            }
        }

        if all_sat {
            return true;
        }
        if !propagated {
            break;
        }
    }

    let Some(next_var) = assign.iter().position(|v| v.is_none()) else {
        return true;
    };

    for choice in [true, false] {
        let mut snapshot = assign.to_vec();
        snapshot[next_var] = Some(choice);
        if dpll(clauses, &mut snapshot) {
            assign.copy_from_slice(&snapshot);
            return true;
        }
    }
    false
}

/// Solves `clauses` over variables `1..=num_vars` using DPLL with unit propagation.
/// Returns `Some(model)` where `model[v]` is the truth value of variable `v + 1`,
/// or `None` if the formula is unsatisfiable.
pub fn solve_dpll(num_vars: usize, clauses: &Cnf) -> Option<Vec<bool>> {
    let mut assign = vec![None; num_vars];
    if dpll(clauses, &mut assign) {
        Some(assign.into_iter().map(|v| v.unwrap_or(false)).collect())
    } else {
        None
    }
}

/// Checks whether a full boolean `model` (0-indexed for variables `1..=n`)
/// satisfies every clause in `clauses`.
pub fn verify_model(clauses: &Cnf, model: &[bool]) -> bool {
    clauses.iter().all(|clause| {
        clause.iter().any(|&lit| {
            let var = lit.unsigned_abs() as usize - 1;
            model
                .get(var)
                .map(|&b| if lit > 0 { b } else { !b })
                .unwrap_or(false)
        })
    })
}
