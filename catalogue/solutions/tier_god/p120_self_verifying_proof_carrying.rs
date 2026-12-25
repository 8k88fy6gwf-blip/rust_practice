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
    if program.is_empty() {
        return Err(VerifyError::EmptyProgram);
    }
    let mut depth = 0usize;
    let mut peak = 0usize;
    let mut steps = 0usize;

    for (pc, &op) in program.iter().enumerate() {
        steps += 1;
        if steps > cert.step_bound {
            return Err(VerifyError::StepBoundExceeded {
                steps,
                limit: cert.step_bound,
            });
        }
        match op {
            Op::Push(_) => depth += 1,
            Op::Add | Op::Sub => {
                if depth < 2 {
                    return Err(VerifyError::StackUnderflow { pc });
                }
                depth -= 1;
            }
            Op::Dup => {
                if depth < 1 {
                    return Err(VerifyError::StackUnderflow { pc });
                }
                depth += 1;
            }
            Op::Swap => {
                if depth < 2 {
                    return Err(VerifyError::StackUnderflow { pc });
                }
            }
            Op::Pop => {
                if depth < 1 {
                    return Err(VerifyError::StackUnderflow { pc });
                }
                depth -= 1;
            }
            Op::Halt => return Ok(peak),
        }
        if depth > cert.max_stack {
            return Err(VerifyError::StackOverflow {
                pc,
                depth,
                limit: cert.max_stack,
            });
        }
        peak = peak.max(depth);
    }

    Err(VerifyError::MissingHalt)
}

/// Admits and executes `program` only after `verify_pcc` succeeds.
pub fn execute_verified(program: &[Op], cert: &Certificate) -> Result<Vec<i64>, VerifyError> {
    verify_pcc(program, cert)?;
    let mut stack = Vec::new();
    for &op in program {
        match op {
            Op::Push(v) => stack.push(v),
            Op::Add => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a.wrapping_add(b));
            }
            Op::Sub => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a.wrapping_sub(b));
            }
            Op::Dup => {
                let top = *stack.last().unwrap();
                stack.push(top);
            }
            Op::Swap => {
                let len = stack.len();
                stack.swap(len - 1, len - 2);
            }
            Op::Pop => {
                stack.pop();
            }
            Op::Halt => break,
        }
    }
    Ok(stack)
}
