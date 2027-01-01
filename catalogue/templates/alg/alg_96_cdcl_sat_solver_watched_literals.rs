//! Starter for the CDCL SAT solver with watched literals.

#[derive(Debug, Clone)]
pub struct Cnf { pub num_vars: usize, pub clauses: Vec<Vec<i32>> }
impl Cnf {
    pub fn new(num_vars: usize) -> Self { todo!() }
    pub fn add_clause<I: IntoIterator<Item = i32>>(&mut self, lits: I) { todo!() }
}

pub fn solve_cnf(num_vars: usize, clauses: &[Vec<i32>]) -> Option<Vec<bool>> { todo!() }
pub fn satisfies(clauses: &[Vec<i32>], model: &[bool]) -> bool { todo!() }
pub fn cnf_solve(cnf: &Cnf) -> Option<Vec<bool>> { todo!() }
