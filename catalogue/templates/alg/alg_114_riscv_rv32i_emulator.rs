//! Starter for the RV32I emulator.

#[derive(Debug, Clone)]
pub struct Rv32i { pub regs: [u32; 32], pub pc: u32, pub mem: Vec<u8>, pub halted: bool, pub retired: u64 }
impl Rv32i {
    pub fn new(mem_size: usize) -> Self { todo!() }
    pub fn load_program(&mut self, addr: u32, code: &[u32]) { todo!() }
    pub fn step(&mut self) -> Result<(), String> { todo!() }
    pub fn run(&mut self, max_steps: usize) -> Result<usize, String> { todo!() }
}
