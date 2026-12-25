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
    /// Jumps forward by `target` instruction index if `packet_len <= min_len`.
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

/// Statically verifies safety invariants of a toy XDP eBPF program.
///
/// Tracks initialized registers and proven minimum packet length along straight-line
/// fallthroughs after `JmpIfPktTooShort` guards.
pub fn verify(program: &[Insn]) -> Result<(), VerifyError> {
    let _ = program;
    todo!("verify registers, forward jumps, div-by-zero, packet bounds, and Exit")
}

/// Executes a verified XDP program against a raw packet slice.
pub fn run_xdp(program: &[Insn], packet: &[u8]) -> Result<XdpAction, VerifyError> {
    let _ = (program, packet);
    todo!("verify program then execute and map R0 to XdpAction")
}
