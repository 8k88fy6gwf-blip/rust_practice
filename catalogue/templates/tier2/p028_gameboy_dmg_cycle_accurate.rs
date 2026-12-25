//! Project 28: GameBoy (DMG) Cycle-Accurate Emulator
//!
//! Implement a Sharp LR35902 opcode decoder and minimal CPU step engine
//! with register state, Z/N/H/C flags, and cycle accounting.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg8 {
    B,
    C,
    D,
    E,
    H,
    L,
    A,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Nop,
    LdImm8 { dst: Reg8, val: u8 },
    LdRR { dst: Reg8, src: Reg8 },
    AddA(Reg8),
    SubA(Reg8),
    Inc(Reg8),
    Dec(Reg8),
    Jp(u16),
    JpNz(u16),
    Halt,
    CbBit { bit: u8, reg: Reg8 },
    Unknown(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decoded {
    pub instr: Instruction,
    pub len: u16,
    pub cycles: u8,
}

/// Decode a single LR35902 instruction starting at `pc` in `mem`.
pub fn decode(mem: &[u8], pc: u16) -> Decoded {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cpu {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
    pub halted: bool,
    pub cycles: u64,
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    pub fn new() -> Self {
        todo!()
    }

    pub fn flag_z(&self) -> bool {
        todo!()
    }

    pub fn flag_n(&self) -> bool {
        todo!()
    }

    pub fn flag_h(&self) -> bool {
        todo!()
    }

    pub fn flag_c(&self) -> bool {
        todo!()
    }

    /// Fetch, decode, and execute one instruction at `self.pc`.
    pub fn step(&mut self, mem: &[u8]) -> Decoded {
        todo!()
    }
}
