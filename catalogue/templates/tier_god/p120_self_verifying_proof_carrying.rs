//! Project 120: Self-Verifying Proof-Carrying Autonomous Operating System
//!
//! Pure-`std` Proof-Carrying Code (PCC) stack-machine verifier checking static
//! stack-safety, peak stack-depth bounds, termination, and step bounds before
//! admitting untrusted bytecode for execution.

/// Stack bytecode instructions accepted by the trusted PCC checker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Push(i64),
    Add,
    Sub,
    Dup,
    Swap,
    Pop,
    Halt,
}

/// Producer-supplied safety proof bounds checked by the kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Certificate {
    pub max_stack: usize,
    pub step_bound: usize,
}

/// Verification failures preventing untrusted bytecode admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    EmptyProgram,
    MissingHalt,
    StackUnderflow { pc: usize },
    StackOverflow { pc: usize, depth: usize, limit: usize },
    StepBoundExceeded { steps: usize, limit: usize },
}

/// Statically verifies `program` against `cert` and returns the proven peak
/// stack depth on success.
pub fn verify_pcc(program: &[Op], cert: &Certificate) -> Result<usize, VerifyError> {
    let _ = (program, cert);
    todo!("check stack depth transitions, step bound, and Halt terminator")
}

/// Admits and executes `program` only after `verify_pcc` succeeds.
pub fn execute_verified(program: &[Op], cert: &Certificate) -> Result<Vec<i64>, VerifyError> {
    let _ = (program, cert);
    todo!("verify certificate first, then interpret stack program")
}
