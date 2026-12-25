//! Project 108: RISC-V Zero-Knowledge Virtual Machine (zkVM)
//!
//! Pure-`std` minimal register-machine execution-trace generator and
//! algebraic transition-constraint verifier with hardwired zero register `x0`.

/// Minimal RISC-V-inspired instruction subset over 8 64-bit registers (`x0 == 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instr {
    Addi { rd: usize, rs1: usize, imm: i64 },
    Add { rd: usize, rs1: usize, rs2: usize },
    Sub { rd: usize, rs1: usize, rs2: usize },
    Mul { rd: usize, rs1: usize, rs2: usize },
    Beq { rs1: usize, rs2: usize, offset: isize },
    Halt,
}

/// One execution-trace row proving the state transition at `step`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceRow {
    pub step: usize,
    pub pc: usize,
    pub regs: [u64; 8],
    pub next_pc: usize,
}

/// Reason a trace row failed execution or AIR constraint verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceError {
    pub step: usize,
    pub reason: String,
}

fn step_state(instr: Instr, pc: usize, regs: [u64; 8]) -> Result<([u64; 8], usize), String> {
    let mut next = regs;
    next[0] = 0;
    let next_pc = match instr {
        Instr::Addi { rd, rs1, imm } => {
            if rd >= 8 || rs1 >= 8 {
                return Err("register out of range".into());
            }
            if rd != 0 {
                next[rd] = regs[rs1].wrapping_add(imm as u64);
            }
            pc + 1
        }
        Instr::Add { rd, rs1, rs2 } => {
            if rd >= 8 || rs1 >= 8 || rs2 >= 8 {
                return Err("register out of range".into());
            }
            if rd != 0 {
                next[rd] = regs[rs1].wrapping_add(regs[rs2]);
            }
            pc + 1
        }
        Instr::Sub { rd, rs1, rs2 } => {
            if rd >= 8 || rs1 >= 8 || rs2 >= 8 {
                return Err("register out of range".into());
            }
            if rd != 0 {
                next[rd] = regs[rs1].wrapping_sub(regs[rs2]);
            }
            pc + 1
        }
        Instr::Mul { rd, rs1, rs2 } => {
            if rd >= 8 || rs1 >= 8 || rs2 >= 8 {
                return Err("register out of range".into());
            }
            if rd != 0 {
                next[rd] = regs[rs1].wrapping_mul(regs[rs2]);
            }
            pc + 1
        }
        Instr::Beq { rs1, rs2, offset } => {
            if rs1 >= 8 || rs2 >= 8 {
                return Err("register out of range".into());
            }
            if regs[rs1] == regs[rs2] {
                let target = pc as isize + offset;
                if target < 0 {
                    return Err("negative branch target".into());
                }
                target as usize
            } else {
                pc + 1
            }
        }
        Instr::Halt => pc,
    };
    next[0] = 0;
    Ok((next, next_pc))
}

/// Executes `program` from `init_regs` (forcing `x0 = 0`) and records the trace.
pub fn execute(
    program: &[Instr],
    mut init_regs: [u64; 8],
    max_steps: usize,
) -> Result<Vec<TraceRow>, TraceError> {
    init_regs[0] = 0;
    let mut pc = 0usize;
    let mut regs = init_regs;
    let mut trace = Vec::new();

    for step in 0..max_steps {
        let Some(&instr) = program.get(pc) else {
            return Err(TraceError {
                step,
                reason: "pc out of bounds".into(),
            });
        };
        let (next_regs, next_pc) = step_state(instr, pc, regs)
            .map_err(|reason| TraceError { step, reason })?;
        trace.push(TraceRow {
            step,
            pc,
            regs,
            next_pc,
        });
        regs = next_regs;
        pc = next_pc;
        if instr == Instr::Halt {
            return Ok(trace);
        }
    }
    Err(TraceError {
        step: max_steps,
        reason: "exceeded max_steps".into(),
    })
}

/// Verifies every transition constraint in `trace` against `program`.
pub fn verify_trace(program: &[Instr], trace: &[TraceRow]) -> Result<(), TraceError> {
    if trace.is_empty() {
        return Err(TraceError {
            step: 0,
            reason: "empty trace".into(),
        });
    }
    if trace[0].pc != 0 {
        return Err(TraceError {
            step: 0,
            reason: "initial pc must be 0".into(),
        });
    }

    for i in 0..trace.len() {
        let row = trace[i];
        if row.step != i {
            return Err(TraceError {
                step: i,
                reason: "non-sequential step index".into(),
            });
        }
        if row.regs[0] != 0 {
            return Err(TraceError {
                step: i,
                reason: "x0 invariant violated".into(),
            });
        }
        let Some(&instr) = program.get(row.pc) else {
            return Err(TraceError {
                step: i,
                reason: "pc out of bounds".into(),
            });
        };
        let (expected_regs, expected_next_pc) = step_state(instr, row.pc, row.regs)
            .map_err(|reason| TraceError { step: i, reason })?;
        if row.next_pc != expected_next_pc {
            return Err(TraceError {
                step: i,
                reason: "next_pc mismatch".into(),
            });
        }
        if instr == Instr::Halt {
            if i + 1 != trace.len() {
                return Err(TraceError {
                    step: i,
                    reason: "trace continues after Halt".into(),
                });
            }
            return Ok(());
        }
        let Some(&next_row) = trace.get(i + 1) else {
            return Err(TraceError {
                step: i,
                reason: "trace missing Halt terminator".into(),
            });
        };
        if next_row.pc != expected_next_pc {
            return Err(TraceError {
                step: i + 1,
                reason: "pc transition broken".into(),
            });
        }
        if next_row.regs != expected_regs {
            return Err(TraceError {
                step: i + 1,
                reason: "register transition mismatch".into(),
            });
        }
    }
    Err(TraceError {
        step: trace.len() - 1,
        reason: "missing Halt".into(),
    })
}
