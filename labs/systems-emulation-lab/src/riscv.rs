//! Mini RV32I execution subset: ADDI, ADD, SUB, BNE, JAL, LW, SW and ECALL halt.

#[derive(Debug, Clone)]
pub struct Cpu { pub regs: [i32; 32], pub pc: u32, pub mem: Vec<u8>, pub halted: bool }

impl Cpu {
    pub fn new(mem_size: usize) -> Self {
        assert!(mem_size.is_power_of_two() && mem_size >= 256);
        Self { regs: [0; 32], pc: 0, mem: vec![0; mem_size], halted: false }
    }
    pub fn load_words(&mut self, addr: usize, words: &[u32]) {
        for (i, &w) in words.iter().enumerate() {
            let a = addr + i * 4;
            self.mem[a..a + 4].copy_from_slice(&w.to_le_bytes());
        }
    }
    fn write(&mut self, rd: usize, value: i32) { if rd != 0 { self.regs[rd] = value; } }
    fn mem_addr(&self, addr: u32) -> usize { (addr as usize) & (self.mem.len() - 1) }
    pub fn step(&mut self) -> Result<(), String> {
        if self.halted { return Ok(()); }
        let pc = self.mem_addr(self.pc);
        let insn = u32::from_le_bytes([self.mem[pc], self.mem[pc + 1], self.mem[pc + 2], self.mem[pc + 3]]);
        if insn == 0x73 { self.halted = true; return Ok(()); }
        let op = insn & 0x7f;
        let rd = ((insn >> 7) & 0x1f) as usize;
        let f3 = (insn >> 12) & 7;
        let rs1 = ((insn >> 15) & 0x1f) as usize;
        let rs2 = ((insn >> 20) & 0x1f) as usize;
        let f7 = (insn >> 25) & 0x7f;
        let imm_i = ((insn as i32) >> 20);
        let mut next_pc = self.pc.wrapping_add(4);
        match op {
            0x13 if f3 == 0 => self.write(rd, self.regs[rs1].wrapping_add(imm_i)),
            0x33 if f3 == 0 && f7 == 0 => self.write(rd, self.regs[rs1].wrapping_add(self.regs[rs2])),
            0x33 if f3 == 0 && f7 == 0x20 => self.write(rd, self.regs[rs1].wrapping_sub(self.regs[rs2])),
            0x03 if f3 == 2 => {
                let addr = self.mem_addr(self.regs[rs1].wrapping_add(imm_i) as u32);
                let v = i32::from_le_bytes([self.mem[addr], self.mem[addr+1], self.mem[addr+2], self.mem[addr+3]]);
                self.write(rd, v);
            }
            0x23 if f3 == 2 => {
                let raw = (((insn >> 25) & 0x7f) << 5) | ((insn >> 7) & 0x1f);
                let off = if raw & 0x800 != 0 { (raw as i32) - 4096 } else { raw as i32 };
                let addr = self.mem_addr(self.regs[rs1].wrapping_add(off) as u32);
                self.mem[addr..addr+4].copy_from_slice(&self.regs[rs2].to_le_bytes());
            }
            0x63 if f3 == 1 => {
                let raw = (((insn >> 31) & 1) << 12) | (((insn >> 7) & 1) << 11)
                    | (((insn >> 25) & 0x3f) << 5) | (((insn >> 8) & 0xf) << 1);
                let off = if raw & 0x1000 != 0 { (raw as i32) - 8192 } else { raw as i32 };
                if self.regs[rs1] != self.regs[rs2] { next_pc = self.pc.wrapping_add(off as u32); }
            }
            0x6f => {
                let raw = (((insn >> 31) & 1) << 20) | (((insn >> 12) & 0xff) << 12)
                    | (((insn >> 20) & 1) << 11) | (((insn >> 21) & 0x3ff) << 1);
                let off = if raw & 0x100000 != 0 { (raw as i32) - (1 << 21) } else { raw as i32 };
                self.write(rd, next_pc as i32);
                next_pc = self.pc.wrapping_add(off as u32);
            }
            _ => return Err(format!("unsupported instruction {insn:#010x}")),
        }
        self.regs[0] = 0;
        self.pc = next_pc;
        Ok(())
    }
    pub fn run(&mut self, max_steps: usize) -> Result<usize, String> {
        let mut steps = 0;
        while !self.halted && steps < max_steps { self.step()?; steps += 1; }
        Ok(steps)
    }
}

pub fn addi(rd: u32, rs1: u32, imm: i32) -> u32 {
    0x13 | (rd << 7) | (rs1 << 15) | (((imm as u32) & 0xfff) << 20)
}
pub fn add(rd: u32, rs1: u32, rs2: u32) -> u32 { 0x33 | (rd << 7) | (rs1 << 15) | (rs2 << 20) }
pub fn bne(rs1: u32, rs2: u32, imm: i32) -> u32 {
    let im = imm as u32;
    (((im >> 12) & 1) << 31) | (((im >> 5) & 0x3f) << 25) | (rs2 << 20) | (rs1 << 15)
        | (1 << 12) | (((im >> 1) & 0xf) << 8) | (((im >> 11) & 1) << 7) | 0x63
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executes_arithmetic_and_halt() {
        let mut cpu = Cpu::new(1024);
        cpu.load_words(0, &[addi(1, 0, 5), addi(2, 0, 7), add(3, 1, 2), 0x73]);
        cpu.run(20).unwrap();
        assert_eq!(cpu.regs[3], 12);
        assert!(cpu.halted && cpu.regs[0] == 0);
    }

    #[test]
    fn executes_branch_loop() {
        let mut cpu = Cpu::new(1024);
        cpu.load_words(0, &[addi(1, 0, 0), addi(2, 0, 4), add(1, 1, 2), addi(2, 2, -1), bne(2, 0, -8), 0x73]);
        cpu.run(100).unwrap();
        assert_eq!(cpu.regs[1], 10);
        assert_eq!(cpu.regs[2], 0);
    }
}
