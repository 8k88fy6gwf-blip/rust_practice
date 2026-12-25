//! Project 02 — CHIP-8 Emulator
//!
//! Core virtual machine with 4 KB memory, 16 `V` registers, call stack,
//! timers, 64x32 monochrome framebuffer, and essential opcode execution.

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
        todo!("zero-initialize memory/registers/display and set pc = 0x200")
    }

    /// Loads ROM bytes into memory starting at `0x200`.
    pub fn load_rom(&mut self, rom: &[u8]) {
        todo!("copy rom bytes into self.memory[PROGRAM_START..]")
    }

    /// Decrements non-zero delay and sound timers by 1.
    pub fn tick_timers(&mut self) {
        todo!("saturating_sub(1) on delay_timer and sound_timer")
    }

    /// Fetches, decodes, and executes a single 16-bit big-endian opcode.
    ///
    /// Support at least: `00E0` (CLS), `00EE` (RET), `1NNN` (JP), `2NNN` (CALL),
    /// `3XKK` (SE), `4XKK` (SNE), `6XKK` (LD), `7XKK` (ADD wrapping),
    /// `8XY0` (LD), `8XY2` (AND), `8XY4` (ADD w/ carry VF), `ANNN` (LD I),
    /// and `DXYN` (DRW XOR sprite w/ collision VF).
    pub fn step(&mut self) -> Result<u16, String> {
        todo!("fetch opcode at pc, advance pc by 2, and match on nibbles")
    }
}
