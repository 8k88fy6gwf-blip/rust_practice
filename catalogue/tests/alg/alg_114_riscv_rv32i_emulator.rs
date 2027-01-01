fn r_type(op: u32, rd: u32, f3: u32, rs1: u32, rs2: u32, f7: u32) -> u32 {
    op | (rd << 7) | (f3 << 12) | (rs1 << 15) | (rs2 << 20) | (f7 << 25)
}
fn i_type(op: u32, rd: u32, f3: u32, rs1: u32, imm: i32) -> u32 {
    op | (rd << 7) | (f3 << 12) | (rs1 << 15) | (((imm as u32) & 0xfff) << 20)
}
fn s_type(op: u32, f3: u32, rs1: u32, rs2: u32, imm: i32) -> u32 {
    let im = (imm as u32) & 0xfff;
    op | ((im & 0x1f) << 7) | (f3 << 12) | (rs1 << 15) | (rs2 << 20) | ((im >> 5) << 25)
}
fn b_type(f3: u32, rs1: u32, rs2: u32, imm: i32) -> u32 {
    let im = imm as u32;
    (((im >> 12) & 1) << 31) | (((im >> 5) & 0x3f) << 25) | (rs2 << 20) | (rs1 << 15)
        | (f3 << 12) | (((im >> 1) & 0xf) << 8) | (((im >> 11) & 1) << 7) | 0x63
}
fn u_type(op: u32, rd: u32, imm: u32) -> u32 { op | (rd << 7) | (imm & 0xffff_f000) }

#[test]
fn arithmetic_instructions_and_x0_invariant() {
    let mut cpu = Rv32i::new(4096);
    let prog = [
        i_type(0x13, 1, 0, 0, 5),
        i_type(0x13, 2, 0, 0, 7),
        r_type(0x33, 3, 0, 1, 2, 0x00),
        r_type(0x33, 4, 0, 2, 1, 0x20),
        i_type(0x13, 0, 0, 0, 123),
        0x73,
    ];
    cpu.load_program(0, &prog);
    assert_eq!(cpu.run(20), Ok(5));
    assert_eq!(cpu.regs[3], 12);
    assert_eq!(cpu.regs[4], 2);
    assert_eq!(cpu.regs[0], 0);
    assert!(cpu.halted);
}

#[test]
fn loops_with_branches_sum_one_to_ten() {
    let mut cpu = Rv32i::new(4096);
    let prog = [
        i_type(0x13, 1, 0, 0, 0),   // x1 = 0 sum
        i_type(0x13, 2, 0, 0, 10),  // x2 = 10
        r_type(0x33, 1, 0, 1, 2, 0), // x1 += x2
        i_type(0x13, 2, 0, 2, -1),   // x2 -= 1
        b_type(1, 2, 0, -8),          // bne x2, x0, loop
        0x73,
    ];
    cpu.load_program(0, &prog);
    cpu.run(100).unwrap();
    assert_eq!(cpu.regs[1], 55);
    assert_eq!(cpu.regs[2], 0);
}

#[test]
fn loads_stores_and_lui() {
    let mut cpu = Rv32i::new(8192);
    let prog = [
        u_type(0x37, 10, 0x1000),         // x10 = 0x1000
        i_type(0x13, 5, 0, 0, 42),        // x5 = 42
        s_type(0x23, 2, 10, 5, 4),        // sw x5, 4(x10)
        i_type(0x03, 6, 2, 10, 4),        // lw x6, 4(x10)
        i_type(0x03, 7, 0, 10, 0),        // lb x7, 0(x10) = 0
        0x73,
    ];
    cpu.load_program(0, &prog);
    cpu.run(50).unwrap();
    assert_eq!(cpu.regs[6], 42);
    assert_eq!(cpu.regs[7], 0);
    let bad = [0xffff_ffffu32];
    cpu.load_program(0, &bad);
    cpu.pc = 0; cpu.halted = false;
    assert!(cpu.step().is_err());
}
