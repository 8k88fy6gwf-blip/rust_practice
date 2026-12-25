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

fn sign_extend(val: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val << shift) as i32) >> shift
}

/// Decodes a 32-bit RV32I-subset machine instruction word.
pub fn decode_rv32(word: u32) -> Result<Insn, DecodeError> {
    let opcode = word & 0x7F;
    let rd = ((word >> 7) & 0x1F) as usize;
    let funct3 = (word >> 12) & 0x07;
    let rs1 = ((word >> 15) & 0x1F) as usize;
    let rs2 = ((word >> 20) & 0x1F) as usize;
    let funct7 = (word >> 25) & 0x7F;

    match opcode {
        0x33 => match (funct3, funct7) {
            (0x0, 0x00) => Ok(Insn::Add { rd, rs1, rs2 }),
            (0x0, 0x20) => Ok(Insn::Sub { rd, rs1, rs2 }),
            _ => Err(DecodeError::UnsupportedFunct { opcode, funct3, funct7 }),
        },
        0x13 => match funct3 {
            0x0 => Ok(Insn::Addi {
                rd,
                rs1,
                imm: sign_extend(word >> 20, 12),
            }),
            _ => Err(DecodeError::UnsupportedFunct { opcode, funct3, funct7 }),
        },
        0x03 => match funct3 {
            0x2 => Ok(Insn::Lw {
                rd,
                rs1,
                imm: sign_extend(word >> 20, 12),
            }),
            _ => Err(DecodeError::UnsupportedFunct { opcode, funct3, funct7 }),
        },
        0x23 => match funct3 {
            0x2 => {
                let imm_raw = ((word >> 25) << 5) | ((word >> 7) & 0x1F);
                Ok(Insn::Sw {
                    rs1,
                    rs2,
                    imm: sign_extend(imm_raw, 12),
                })
            }
            _ => Err(DecodeError::UnsupportedFunct { opcode, funct3, funct7 }),
        },
        0x63 => match funct3 {
            0x0 => {
                let imm_raw = (((word >> 31) & 1) << 12)
                    | (((word >> 7) & 1) << 11)
                    | (((word >> 25) & 0x3F) << 5)
                    | (((word >> 8) & 0x0F) << 1);
                Ok(Insn::Beq {
                    rs1,
                    rs2,
                    imm: sign_extend(imm_raw, 13),
                })
            }
            _ => Err(DecodeError::UnsupportedFunct { opcode, funct3, funct7 }),
        },
        0x6F => {
            let imm_raw = (((word >> 31) & 1) << 20)
                | (((word >> 12) & 0xFF) << 12)
                | (((word >> 20) & 1) << 11)
                | (((word >> 21) & 0x3FF) << 1);
            Ok(Insn::Jal {
                rd,
                imm: sign_extend(imm_raw, 21),
            })
        }
        0x73 if word == 0x0000_0073 => Ok(Insn::Ecall),
        _ => Err(DecodeError::UnknownOpcode(opcode)),
    }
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
        if self.halted {
            return Err(CpuError::Halted);
        }
        let insn = decode_rv32(word).map_err(CpuError::Decode)?;
        let mut next_pc = self.pc.wrapping_add(4);
        match insn {
            Insn::Add { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1].wrapping_add(self.regs[rs2]);
            }
            Insn::Sub { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1].wrapping_sub(self.regs[rs2]);
            }
            Insn::Addi { rd, rs1, imm } => {
                self.regs[rd] = self.regs[rs1].wrapping_add(imm as u32);
            }
            Insn::Lw { rd, rs1, imm } => {
                let addr = self.regs[rs1].wrapping_add(imm as u32);
                let idx = addr as usize;
                let bytes: [u8; 4] = self
                    .mem
                    .get(idx..idx + 4)
                    .ok_or(CpuError::MemOutOfBounds(addr))?
                    .try_into()
                    .unwrap();
                self.regs[rd] = u32::from_le_bytes(bytes);
            }
            Insn::Sw { rs1, rs2, imm } => {
                let addr = self.regs[rs1].wrapping_add(imm as u32);
                let idx = addr as usize;
                let slice = self
                    .mem
                    .get_mut(idx..idx + 4)
                    .ok_or(CpuError::MemOutOfBounds(addr))?;
                slice.copy_from_slice(&self.regs[rs2].to_le_bytes());
            }
            Insn::Beq { rs1, rs2, imm } => {
                if self.regs[rs1] == self.regs[rs2] {
                    next_pc = self.pc.wrapping_add(imm as u32);
                }
            }
            Insn::Jal { rd, imm } => {
                self.regs[rd] = next_pc;
                next_pc = self.pc.wrapping_add(imm as u32);
            }
            Insn::Ecall => {
                self.halted = true;
            }
        }
        self.regs[0] = 0;
        self.pc = next_pc;
        Ok(())
    }
}
