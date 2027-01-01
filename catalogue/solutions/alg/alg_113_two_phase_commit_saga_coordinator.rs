//! Two-phase commit coordinator simulation and compensating Saga execution.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipantState { Init, Prepared, Committed, Aborted }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoordEvent { Prepare(usize), Vote(usize, bool), Commit(usize), Abort(usize), Done }

#[derive(Debug, Clone)]
pub struct TwoPhaseCommit {
    pub participants: Vec<ParticipantState>,
    pub log: Vec<CoordEvent>,
}

impl TwoPhaseCommit {
    pub fn new(n: usize) -> Self {
        Self { participants: vec![ParticipantState::Init; n], log: Vec::new() }
    }
    pub fn run(&mut self, votes: &[bool]) -> bool {
        assert_eq!(votes.len(), self.participants.len());
        for (i, state) in self.participants.iter_mut().enumerate() {
            self.log.push(CoordEvent::Prepare(i));
            assert_eq!(*state, ParticipantState::Init);
            *state = ParticipantState::Prepared;
        }
        for (i, &vote) in votes.iter().enumerate() { self.log.push(CoordEvent::Vote(i, vote)); }
        let commit = votes.iter().all(|&v| v);
        if commit {
            for i in 0..self.participants.len() {
                self.participants[i] = ParticipantState::Committed;
                self.log.push(CoordEvent::Commit(i));
            }
        } else {
            for i in 0..self.participants.len() {
                self.participants[i] = ParticipantState::Aborted;
                self.log.push(CoordEvent::Abort(i));
            }
        }
        self.log.push(CoordEvent::Done);
        commit
    }
    pub fn all_in(&self, state: ParticipantState) -> bool { self.participants.iter().all(|&s| s == state) }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SagaStep { pub name: String, pub compensate: String, pub succeeds: bool }

impl SagaStep {
    pub fn new(name: &str, compensate: &str, succeeds: bool) -> Self {
        Self { name: name.into(), compensate: compensate.into(), succeeds }
    }
}

/// Runs forward until the first failure; on failure compensates completed steps in reverse.
pub fn run_saga(steps: &[SagaStep]) -> (bool, Vec<String>) {
    let mut completed: Vec<&SagaStep> = Vec::new();
    let mut trace = Vec::new();
    for step in steps {
        trace.push(format!("do:{}", step.name));
        if !step.succeeds {
            for prev in completed.iter().rev() {
                trace.push(format!("undo:{}", prev.compensate));
            }
            return (false, trace);
        }
        completed.push(step);
    }
    (true, trace)
}
