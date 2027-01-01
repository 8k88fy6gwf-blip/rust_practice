//! Starter for two-phase commit and Saga compensation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipantState { Init, Prepared, Committed, Aborted }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoordEvent { Prepare(usize), Vote(usize, bool), Commit(usize), Abort(usize), Done }
#[derive(Debug, Clone)]
pub struct TwoPhaseCommit { pub participants: Vec<ParticipantState>, pub log: Vec<CoordEvent> }
impl TwoPhaseCommit {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn run(&mut self, votes: &[bool]) -> bool { todo!() }
    pub fn all_in(&self, state: ParticipantState) -> bool { todo!() }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SagaStep { pub name: String, pub compensate: String, pub succeeds: bool }
impl SagaStep { pub fn new(name: &str, compensate: &str, succeeds: bool) -> Self { todo!() } }
pub fn run_saga(steps: &[SagaStep]) -> (bool, Vec<String>) { todo!() }
