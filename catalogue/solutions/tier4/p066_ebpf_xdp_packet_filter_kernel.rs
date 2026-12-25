//! Project 66: eBPF XDP Packet Filter & Kernel Profiler
//!
//! Toy eBPF bytecode instruction set, static safety/bounds verifier, and XDP
//! packet-filter interpreter (`R0` return value, `R1` packet start, `R2` packet end).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XdpAction {
    Aborted = 0,
    Drop = 1,
    Pass = 2,
    Tx = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Insn {
    MovImm { dst: u8, imm: i64 },
    AddImm { dst: u8, imm: i64 },
    DivImm { dst: u8, imm: i64 },
    /// Loads a single byte at `packet[offset]` into `dst` (requires bounds check).
    LoadPktByte { dst: u8, offset: usize },
    /// Jumps forward to `target` if `packet.len() < min_len`.
    JmpIfPktTooShort { min_len: usize, target: usize },
    /// Jumps forward to `target` if `reg == imm`.
    JmpEqImm { reg: u8, imm: i64, target: usize },
    Exit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    EmptyProgram,
    InvalidRegister(u8),
    WriteToFramePointer,
    UninitializedRegister(u8),
    DivisionByZero,
    InvalidJumpTarget(usize),
    UncheckedPacketLoad { pc: usize, offset: usize, proven_len: usize },
    MissingExit,
}

fn check_dst(reg: u8) -> Result<(), VerifyError> {
    if reg > 10 {
        return Err(VerifyError::InvalidRegister(reg));
    }
    if reg == 10 {
        return Err(VerifyError::WriteToFramePointer);
    }
    Ok(())
}

/// Statically verifies safety invariants of a toy XDP eBPF program.
///
/// Tracks initialized registers and proven minimum packet length along straight-line
/// fallthroughs after `JmpIfPktTooShort` guards.
pub fn verify(program: &[Insn]) -> Result<(), VerifyError> {
    if program.is_empty() {
        return Err(VerifyError::EmptyProgram);
    }
    // R1 (ctx/data) and R2 (data_end) and R10 (frame ptr) start initialized.
    let mut init_mask: u16 = (1 << 1) | (1 << 2) | (1 << 10);
    let mut proven_len: usize = 0;

    // Conservative join state per pc for forward jumps.
    let mut joined_init: Vec<Option<u16>> = vec![None; program.len()];
    let mut joined_len: Vec<Option<usize>> = vec![None; program.len()];
    let mut reachable_exit = false;

    for (pc, &insn) in program.iter().enumerate() {
        if let Some(m) = joined_init[pc] {
            init_mask &= m;
        }
        if let Some(l) = joined_len[pc] {
            proven_len = proven_len.min(l);
        }
        match insn {
            Insn::MovImm { dst, .. } => {
                check_dst(dst)?;
                init_mask |= 1 << dst;
            }
            Insn::AddImm { dst, .. } => {
                check_dst(dst)?;
                if init_mask & (1 << dst) == 0 {
                    return Err(VerifyError::UninitializedRegister(dst));
                }
            }
            Insn::DivImm { dst, imm } => {
                check_dst(dst)?;
                if init_mask & (1 << dst) == 0 {
                    return Err(VerifyError::UninitializedRegister(dst));
                }
                if imm == 0 {
                    return Err(VerifyError::DivisionByZero);
                }
            }
            Insn::LoadPktByte { dst, offset } => {
                check_dst(dst)?;
                if offset >= proven_len {
                    return Err(VerifyError::UncheckedPacketLoad {
                        pc,
                        offset,
                        proven_len,
                    });
                }
                init_mask |= 1 << dst;
            }
            Insn::JmpIfPktTooShort { min_len, target } => {
                if target <= pc || target >= program.len() {
                    return Err(VerifyError::InvalidJumpTarget(target));
                }
                joined_init[target] = Some(joined_init[target].map_or(init_mask, |m| m & init_mask));
                joined_len[target] = Some(joined_len[target].map_or(proven_len, |l| l.min(proven_len)));
                // Fallthrough guarantees packet.len() >= min_len.
                proven_len = proven_len.max(min_len);
            }
            Insn::JmpEqImm { reg, target, .. } => {
                if reg > 10 {
                    return Err(VerifyError::InvalidRegister(reg));
                }
                if init_mask & (1 << reg) == 0 {
                    return Err(VerifyError::UninitializedRegister(reg));
                }
                if target <= pc || target >= program.len() {
                    return Err(VerifyError::InvalidJumpTarget(target));
                }
                joined_init[target] = Some(joined_init[target].map_or(init_mask, |m| m & init_mask));
                joined_len[target] = Some(joined_len[target].map_or(proven_len, |l| l.min(proven_len)));
            }
            Insn::Exit => {
                if init_mask & 1 == 0 {
                    return Err(VerifyError::UninitializedRegister(0));
                }
                reachable_exit = true;
            }
        }
    }

    if !reachable_exit || !matches!(program.last(), Some(Insn::Exit)) {
        return Err(VerifyError::MissingExit);
    }
    Ok(())
}

/// Executes a verified XDP program against a raw packet slice.
pub fn run_xdp(program: &[Insn], packet: &[u8]) -> Result<XdpAction, VerifyError> {
    verify(program)?;
    let mut regs = [0i64; 11];
    regs[2] = packet.len() as i64;
    let mut pc = 0usize;

    loop {
        match program[pc] {
            Insn::MovImm { dst, imm } => {
                regs[dst as usize] = imm;
                pc += 1;
            }
            Insn::AddImm { dst, imm } => {
                regs[dst as usize] = regs[dst as usize].wrapping_add(imm);
                pc += 1;
            }
            Insn::DivImm { dst, imm } => {
                regs[dst as usize] /= imm;
                pc += 1;
            }
            Insn::LoadPktByte { dst, offset } => {
                regs[dst as usize] = packet[offset] as i64;
                pc += 1;
            }
            Insn::JmpIfPktTooShort { min_len, target } => {
                if packet.len() < min_len {
                    pc = target;
                } else {
                    pc += 1;
                }
            }
            Insn::JmpEqImm { reg, imm, target } => {
                if regs[reg as usize] == imm {
                    pc = target;
                } else {
                    pc += 1;
                }
            }
            Insn::Exit => {
                return Ok(match regs[0] {
                    1 => XdpAction::Drop,
                    2 => XdpAction::Pass,
                    3 => XdpAction::Tx,
                    _ => XdpAction::Aborted,
                });
            }
        }
    }
}
