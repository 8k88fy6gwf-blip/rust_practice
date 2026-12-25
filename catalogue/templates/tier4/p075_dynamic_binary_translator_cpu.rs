//! Project 75: Dynamic Binary Translator & CPU Emulator
//!
//! RV32I-subset 32-bit RISC instruction decoder and register/memory step emulator.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Insn {
    Add { rd: usize, rs1: usize, rs2: usize },
    Sub { rd: usize, rs1: usize, rs2: usize },
    Addi { rd: usize, rs1: usize, imm: i32 },
    Lw { rd: usize, rs1: usize, imm: i32 },
    Sw { rs1: usize, rs2: usize, imm: i32 },
    Beq { rs1: usize, rs2: usize, imm: i32 },
    Jal { rd: usize, imm: i32 },
    Ecall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    UnknownOpcode(u32),
    UnsupportedFunct { opcode: u32, funct3: u32, funct7: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuError {
    Decode(DecodeError),
    MemOutOfBounds(u32),
    Halted,
}

/// Decodes a 32-bit RV32I-subset machine instruction word.
pub fn decode_rv32(word: u32) -> Result<Insn, DecodeError> {
    let _ = word;
    todo!("extract RV32I opcode, funct3/7, registers, and sign-extended immediates")
}

/// Minimal 32-bit RISC CPU state (`x0` is hardwired to 0).
pub struct Cpu {
    pub regs: [u32; 32],
    pub pc: u32,
    pub mem: Vec<u8>,
    pub halted: bool,
}

impl Cpu {
    pub fn new(mem_size: usize) -> Self {
        Self {
            regs: [0; 32],
            pc: 0,
            mem: vec![0; mem_size],
            halted: false,
        }
    }

    /// Executes a single decoded instruction word and enforces `x0 == 0`.
    pub fn step(&mut self, word: u32) -> Result<(), CpuError> {
        let _ = word;
        todo!("decode and execute instruction, updating pc and regs")
    }
}
