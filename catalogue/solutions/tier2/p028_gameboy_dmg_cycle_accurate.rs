//! Project 28: GameBoy (DMG) Cycle-Accurate Emulator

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

fn reg_from_code(code: u8) -> Option<Reg8> {
    match code & 0x07 {
        0 => Some(Reg8::B),
        1 => Some(Reg8::C),
        2 => Some(Reg8::D),
        3 => Some(Reg8::E),
        4 => Some(Reg8::H),
        5 => Some(Reg8::L),
        7 => Some(Reg8::A),
        _ => None, // 6 is (HL)
    }
}

fn read_u8(mem: &[u8], addr: u16) -> u8 {
    mem.get(addr as usize).copied().unwrap_or(0)
}

fn read_u16(mem: &[u8], addr: u16) -> u16 {
    let lo = read_u8(mem, addr) as u16;
    let hi = read_u8(mem, addr.wrapping_add(1)) as u16;
    (hi << 8) | lo
}

pub fn decode(mem: &[u8], pc: u16) -> Decoded {
    let op = read_u8(mem, pc);
    match op {
        0x00 => Decoded { instr: Instruction::Nop, len: 1, cycles: 4 },
        0x76 => Decoded { instr: Instruction::Halt, len: 1, cycles: 4 },
        0xC3 => Decoded {
            instr: Instruction::Jp(read_u16(mem, pc.wrapping_add(1))),
            len: 3,
            cycles: 16,
        },
        0xC2 => Decoded {
            instr: Instruction::JpNz(read_u16(mem, pc.wrapping_add(1))),
            len: 3,
            cycles: 12,
        },
        0xCB => {
            let sub = read_u8(mem, pc.wrapping_add(1));
            if (0x40..=0x7F).contains(&sub) {
                if let Some(reg) = reg_from_code(sub) {
                    return Decoded {
                        instr: Instruction::CbBit { bit: (sub >> 3) & 7, reg },
                        len: 2,
                        cycles: 8,
                    };
                }
            }
            Decoded { instr: Instruction::Unknown(op), len: 2, cycles: 8 }
        }
        0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x3E => {
            let dst = reg_from_code(op >> 3).unwrap();
            Decoded {
                instr: Instruction::LdImm8 { dst, val: read_u8(mem, pc.wrapping_add(1)) },
                len: 2,
                cycles: 8,
            }
        }
        0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x3C => {
            let reg = reg_from_code(op >> 3).unwrap();
            Decoded { instr: Instruction::Inc(reg), len: 1, cycles: 4 }
        }
        0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x3D => {
            let reg = reg_from_code(op >> 3).unwrap();
            Decoded { instr: Instruction::Dec(reg), len: 1, cycles: 4 }
        }
        0x40..=0x7F => {
            if let (Some(dst), Some(src)) = (reg_from_code(op >> 3), reg_from_code(op)) {
                Decoded { instr: Instruction::LdRR { dst, src }, len: 1, cycles: 4 }
            } else {
                Decoded { instr: Instruction::Unknown(op), len: 1, cycles: 4 }
            }
        }
        0x80..=0x87 => {
            if let Some(reg) = reg_from_code(op) {
                Decoded { instr: Instruction::AddA(reg), len: 1, cycles: 4 }
            } else {
                Decoded { instr: Instruction::Unknown(op), len: 1, cycles: 4 }
            }
        }
        0x90..=0x97 => {
            if let Some(reg) = reg_from_code(op) {
                Decoded { instr: Instruction::SubA(reg), len: 1, cycles: 4 }
            } else {
                Decoded { instr: Instruction::Unknown(op), len: 1, cycles: 4 }
            }
        }
        _ => Decoded { instr: Instruction::Unknown(op), len: 1, cycles: 4 },
    }
}

const FLAG_Z: u8 = 0x80;
const FLAG_N: u8 = 0x40;
const FLAG_H: u8 = 0x20;
const FLAG_C: u8 = 0x10;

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
        Self {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0xFFFE,
            pc: 0,
            halted: false,
            cycles: 0,
        }
    }

    pub fn flag_z(&self) -> bool { self.f & FLAG_Z != 0 }
    pub fn flag_n(&self) -> bool { self.f & FLAG_N != 0 }
    pub fn flag_h(&self) -> bool { self.f & FLAG_H != 0 }
    pub fn flag_c(&self) -> bool { self.f & FLAG_C != 0 }

    fn set_flags(&mut self, z: bool, n: bool, h: bool, c: bool) {
        self.f = (if z { FLAG_Z } else { 0 })
            | (if n { FLAG_N } else { 0 })
            | (if h { FLAG_H } else { 0 })
            | (if c { FLAG_C } else { 0 });
    }

    fn get_reg(&self, r: Reg8) -> u8 {
        match r {
            Reg8::B => self.b,
            Reg8::C => self.c,
            Reg8::D => self.d,
            Reg8::E => self.e,
            Reg8::H => self.h,
            Reg8::L => self.l,
            Reg8::A => self.a,
        }
    }

    fn set_reg(&mut self, r: Reg8, val: u8) {
        match r {
            Reg8::B => self.b = val,
            Reg8::C => self.c = val,
            Reg8::D => self.d = val,
            Reg8::E => self.e = val,
            Reg8::H => self.h = val,
            Reg8::L => self.l = val,
            Reg8::A => self.a = val,
        }
    }

    pub fn step(&mut self, mem: &[u8]) -> Decoded {
        let mut decoded = decode(mem, self.pc);
        self.pc = self.pc.wrapping_add(decoded.len);
        match decoded.instr {
            Instruction::Nop | Instruction::Unknown(_) => {}
            Instruction::LdImm8 { dst, val } => self.set_reg(dst, val),
            Instruction::LdRR { dst, src } => {
                let v = self.get_reg(src);
                self.set_reg(dst, v);
            }
            Instruction::AddA(reg) => {
                let b = self.get_reg(reg);
                let a = self.a;
                let (res, carry) = a.overflowing_add(b);
                let half = ((a & 0x0F) + (b & 0x0F)) > 0x0F;
                self.a = res;
                self.set_flags(res == 0, false, half, carry);
            }
            Instruction::SubA(reg) => {
                let b = self.get_reg(reg);
                let a = self.a;
                let (res, borrow) = a.overflowing_sub(b);
                let half = (a & 0x0F) < (b & 0x0F);
                self.a = res;
                self.set_flags(res == 0, true, half, borrow);
            }
            Instruction::Inc(reg) => {
                let v = self.get_reg(reg);
                let res = v.wrapping_add(1);
                let c = self.flag_c();
                self.set_reg(reg, res);
                self.set_flags(res == 0, false, (v & 0x0F) == 0x0F, c);
            }
            Instruction::Dec(reg) => {
                let v = self.get_reg(reg);
                let res = v.wrapping_sub(1);
                let c = self.flag_c();
                self.set_reg(reg, res);
                self.set_flags(res == 0, true, (v & 0x0F) == 0x00, c);
            }
            Instruction::Jp(addr) => self.pc = addr,
            Instruction::JpNz(addr) => {
                if !self.flag_z() {
                    self.pc = addr;
                    decoded.cycles = 16;
                }
            }
            Instruction::Halt => self.halted = true,
            Instruction::CbBit { bit, reg } => {
                let set = (self.get_reg(reg) & (1 << bit)) != 0;
                let c = self.flag_c();
                self.set_flags(!set, false, true, c);
            }
        }
        self.cycles += decoded.cycles as u64;
        decoded
    }
}
