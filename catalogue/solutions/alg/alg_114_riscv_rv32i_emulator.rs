//! RV32I instruction-set emulator: arithmetic, branches, jumps, loads/stores.

#[derive(Debug, Clone)]
pub struct Rv32i {
    pub regs: [u32; 32],
    pub pc: u32,
    pub mem: Vec<u8>,
    pub halted: bool,
    pub retired: u64,
}

fn sext(value: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((value << shift) as i32) >> shift
}

impl Rv32i {
    pub fn new(mem_size: usize) -> Self {
        assert!(mem_size.is_power_of_two() && mem_size >= 1024);
        Self { regs: [0; 32], pc: 0, mem: vec![0; mem_size], halted: false, retired: 0 }
    }
    pub fn load_program(&mut self, addr: u32, code: &[u32]) {
        for (i, &insn) in code.iter().enumerate() {
            let a = addr as usize + i * 4;
            self.mem[a..a + 4].copy_from_slice(&insn.to_le_bytes());
        }
    }
    fn fetch(&self) -> u32 {
        let a = (self.pc as usize) & (self.mem.len() - 1);
        let b = &self.mem[a..a + 4];
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn load(&self, addr: u32, size: usize) -> u32 {
        let a = (addr as usize) & (self.mem.len() - 1);
        let mut v = 0u32;
        for i in 0..size { v |= (self.mem[(a + i) & (self.mem.len() - 1)] as u32) << (8 * i); }
        v
    }
    fn store(&mut self, addr: u32, size: usize, value: u32) {
        let len = self.mem.len();
        let a = (addr as usize) & (len - 1);
        for i in 0..size {
            let idx = (a + i) & (len - 1);
            self.mem[idx] = ((value >> (8 * i)) & 0xff) as u8;
        }
    }
    fn write_reg(&mut self, rd: usize, value: u32) {
        if rd != 0 { self.regs[rd] = value; }
    }
    pub fn step(&mut self) -> Result<(), String> {
        if self.halted { return Ok(()); }
        let insn = self.fetch();
        let opcode = insn & 0x7f;
        let rd = ((insn >> 7) & 0x1f) as usize;
        let f3 = (insn >> 12) & 7;
        let rs1 = ((insn >> 15) & 0x1f) as usize;
        let rs2 = ((insn >> 20) & 0x1f) as usize;
        let f7 = (insn >> 25) & 0x7f;
        let a = self.regs[rs1];
        let b = self.regs[rs2];
        let imm_i = sext(insn >> 20, 12);
        let mut next_pc = self.pc.wrapping_add(4);
        if insn == 0x0000_0073 {
            self.halted = true;
            return Ok(());
        }
        match opcode {
            0x37 => { let imm = insn & 0xffff_f000; self.write_reg(rd, imm); }
            0x17 => { let imm = insn & 0xffff_f000; self.write_reg(rd, self.pc.wrapping_add(imm)); }
            0x6f => {
                let raw = ((insn >> 31) << 20) | (((insn >> 12) & 0xff) << 12)
                    | (((insn >> 20) & 1) << 11) | (((insn >> 21) & 0x3ff) << 1);
                let off = sext(raw, 21);
                self.write_reg(rd, next_pc);
                next_pc = self.pc.wrapping_add(off as u32);
            }
            0x67 => {
                let target = a.wrapping_add(imm_i as u32) & !1;
                self.write_reg(rd, next_pc);
                next_pc = target;
            }
            0x63 => {
                let raw = (((insn >> 31) & 1) << 12) | (((insn >> 7) & 1) << 11)
                    | (((insn >> 25) & 0x3f) << 5) | (((insn >> 8) & 0xf) << 1);
                let off = sext(raw, 13);
                let take = match f3 {
                    0 => a == b,
                    1 => a != b,
                    4 => (a as i32) < (b as i32),
                    5 => (a as i32) >= (b as i32),
                    6 => a < b,
                    7 => a >= b,
                    _ => return Err(format!("illegal branch funct3 {f3}")),
                };
                if take { next_pc = self.pc.wrapping_add(off as u32); }
            }
            0x03 => {
                let addr = a.wrapping_add(imm_i as u32);
                let val = match f3 {
                    0 => (self.load(addr, 1) as u8 as i8) as i32 as u32,
                    1 => sext(self.load(addr, 2), 16) as u32,
                    2 => self.load(addr, 4),
                    4 => self.load(addr, 1),
                    5 => self.load(addr, 2),
                    _ => return Err(format!("illegal load funct3 {f3}")),
                };
                self.write_reg(rd, val);
            }
            0x23 => {
                let raw = (((insn >> 25) & 0x7f) << 5) | ((insn >> 7) & 0x1f);
                let off = sext(raw, 12);
                let addr = a.wrapping_add(off as u32);
                match f3 {
                    0 => self.store(addr, 1, b),
                    1 => self.store(addr, 2, b),
                    2 => self.store(addr, 4, b),
                    _ => return Err(format!("illegal store funct3 {f3}")),
                }
            }
            0x13 => {
                let shamt = (insn >> 20) & 0x1f;
                let val = match f3 {
                    0 => a.wrapping_add(imm_i as u32),
                    2 => (((a as i32) < imm_i) as u32),
                    3 => ((a < imm_i as u32) as u32),
                    4 => a ^ imm_i as u32,
                    6 => a | imm_i as u32,
                    7 => a & imm_i as u32,
                    1 => a << shamt,
                    5 => if f7 == 0x20 { ((a as i32) >> shamt) as u32 } else { a >> shamt },
                    _ => return Err(format!("illegal op-imm funct3 {f3}")),
                };
                self.write_reg(rd, val);
            }
            0x33 => {
                let val = match (f3, f7) {
                    (0, 0x00) => a.wrapping_add(b),
                    (0, 0x20) => a.wrapping_sub(b),
                    (1, 0x00) => a << (b & 31),
                    (2, 0x00) => (((a as i32) < (b as i32)) as u32),
                    (3, 0x00) => ((a < b) as u32),
                    (4, 0x00) => a ^ b,
                    (5, 0x00) => a >> (b & 31),
                    (5, 0x20) => ((a as i32) >> (b & 31)) as u32,
                    (6, 0x00) => a | b,
                    (7, 0x00) => a & b,
                    _ => return Err(format!("illegal op funct3={f3} f7={f7:#x}")),
                };
                self.write_reg(rd, val);
            }
            _ => return Err(format!("illegal opcode {opcode:#x} at pc {:#x}", self.pc)),
        }
        self.regs[0] = 0;
        self.pc = next_pc;
        self.retired += 1;
        Ok(())
    }
    pub fn run(&mut self, max_steps: usize) -> Result<usize, String> {
        let start = self.retired;
        while !self.halted && (self.retired - start) < max_steps as u64 { self.step()?; }
        Ok((self.retired - start) as usize)
    }
}
