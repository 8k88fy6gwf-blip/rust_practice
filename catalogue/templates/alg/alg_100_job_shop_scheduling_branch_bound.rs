//! Starter for job-shop scheduling with branch-and-bound.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobShop { pub jobs: Vec<Vec<(usize, u32)>> }
impl JobShop {
    pub fn new(jobs: Vec<Vec<(usize, u32)>>) -> Self { todo!() }
    pub fn num_jobs(&self) -> usize { todo!() }
    pub fn num_machines(&self) -> usize { todo!() }
    pub fn total_operations(&self) -> usize { todo!() }
    pub fn lower_bound(&self) -> u32 { todo!() }
    pub fn verify_schedule(&self, starts: &[Vec<u32>]) -> bool { todo!() }
    pub fn makespan(&self, starts: &[Vec<u32>]) -> Option<u32> { todo!() }
    pub fn solve(&self) -> (u32, Vec<Vec<u32>>) { todo!() }
}
