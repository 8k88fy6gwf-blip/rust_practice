//! Project 02 — CHIP-8 Emulator — Reference Solution

pub const DISPLAY_W: usize = 64;
pub const DISPLAY_H: usize = 32;
pub const PROGRAM_START: usize = 0x200;

/// Minimal CHIP-8 virtual machine state.
#[derive(Debug, Clone)]
pub struct Chip8 {
    pub memory: [u8; 4096],
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub stack: [u16; 16],
    pub sp: u8,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub display: [bool; DISPLAY_W * DISPLAY_H],
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}

impl Chip8 {
    /// Creates a reset VM with `pc` initialized to `PROGRAM_START` (`0x200`).
    pub fn new() -> Self {
        Self {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: PROGRAM_START as u16,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            display: [false; DISPLAY_W * DISPLAY_H],
        }
    }

    /// Loads ROM bytes into memory starting at `0x200`.
    pub fn load_rom(&mut self, rom: &[u8]) {
        let end = (PROGRAM_START + rom.len()).min(self.memory.len());
        let len = end - PROGRAM_START;
        self.memory[PROGRAM_START..end].copy_from_slice(&rom[..len]);
    }

    /// Decrements non-zero delay and sound timers by 1.
    pub fn tick_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
    }

    /// Fetches, decodes, and executes a single 16-bit big-endian opcode.
    pub fn step(&mut self) -> Result<u16, String> {
        let pc = self.pc as usize;
        if pc + 1 >= self.memory.len() {
            return Err(format!("program counter out of bounds: {pc:#x}"));
        }
        let opcode = u16::from_be_bytes([self.memory[pc], self.memory[pc + 1]]);
        self.pc = self.pc.wrapping_add(2);

        let nnn = opcode & 0x0FFF;
        let kk = (opcode & 0x00FF) as u8;
        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;
        let n = (opcode & 0x000F) as usize;

        match opcode & 0xF000 {
            0x0000 => match opcode {
                0x00E0 => self.display.fill(false),
                0x00EE => {
                    if self.sp == 0 {
                        return Err("stack underflow on RET".to_string());
                    }
                    self.sp -= 1;
                    self.pc = self.stack[self.sp as usize];
                }
                _ => return Err(format!("unknown opcode: {opcode:#06x}")),
            },
            0x1000 => self.pc = nnn,
            0x2000 => {
                if self.sp as usize >= self.stack.len() {
                    return Err("stack overflow on CALL".to_string());
                }
                self.stack[self.sp as usize] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            0x3000 => {
                if self.v[x] == kk {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0x4000 => {
                if self.v[x] != kk {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0x6000 => self.v[x] = kk,
            0x7000 => self.v[x] = self.v[x].wrapping_add(kk),
            0x8000 => match opcode & 0x000F {
                0x0 => self.v[x] = self.v[y],
                0x2 => self.v[x] &= self.v[y],
                0x4 => {
                    let (sum, carry) = self.v[x].overflowing_add(self.v[y]);
                    self.v[x] = sum;
                    self.v[0xF] = u8::from(carry);
                }
                _ => return Err(format!("unknown 8XYN opcode: {opcode:#06x}")),
            },
            0xA000 => self.i = nnn,
            0xD000 => {
                let x0 = usize::from(self.v[x]) % DISPLAY_W;
                let y0 = usize::from(self.v[y]) % DISPLAY_H;
                self.v[0xF] = 0;
                for row in 0..n {
                    let addr = self.i as usize + row;
                    if addr >= self.memory.len() {
                        break;
                    }
                    let sprite_byte = self.memory[addr];
                    let py = (y0 + row) % DISPLAY_H;
                    for col in 0..8 {
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            let px = (x0 + col) % DISPLAY_W;
                            let idx = py * DISPLAY_W + px;
                            if self.display[idx] {
                                self.v[0xF] = 1;
                            }
                            self.display[idx] ^= true;
                        }
                    }
                }
            }
            _ => return Err(format!("unknown opcode: {opcode:#06x}")),
        }

        Ok(opcode)
    }
}
