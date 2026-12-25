#[test]
fn decodes_r_and_i_type_instructions() {
    // add x3, x1, x2
    assert_eq!(
        decode_rv32(0x0020_81B3),
        Ok(Insn::Add { rd: 3, rs1: 1, rs2: 2 })
    );
    // sub x5, x4, x3
    assert_eq!(
        decode_rv32(0x4032_02B3),
        Ok(Insn::Sub { rd: 5, rs1: 4, rs2: 3 })
    );
    // addi x1, x0, -5 (imm = 0xFFB)
    assert_eq!(
        decode_rv32(0xFFB0_0093),
        Ok(Insn::Addi { rd: 1, rs1: 0, imm: -5 })
    );
    assert!(matches!(decode_rv32(0x0000_0000), Err(DecodeError::UnknownOpcode(0))));
}

#[test]
fn decodes_store_branch_and_jal() {
    // sw x2, 8(x1)
    assert_eq!(decode_rv32(0x0020_A423), Ok(Insn::Sw { rs1: 1, rs2: 2, imm: 8 }));
    // beq x1, x2, -4
    assert_eq!(decode_rv32(0xFE20_8EE3), Ok(Insn::Beq { rs1: 1, rs2: 2, imm: -4 }));
    // jal x1, 16
    assert_eq!(decode_rv32(0x0100_00EF), Ok(Insn::Jal { rd: 1, imm: 16 }));
    assert_eq!(decode_rv32(0x0000_0073), Ok(Insn::Ecall));
}

#[test]
fn executes_arithmetic_memory_and_enforces_x0() {
    let mut cpu = Cpu::new(64);
    cpu.step(0x00A0_0093).unwrap(); // addi x1, x0, 10
    cpu.step(0x0140_0113).unwrap(); // addi x2, x0, 20
    cpu.step(0x0020_81B3).unwrap(); // add x3, x1, x2 -> 30
    cpu.step(0x0020_8033).unwrap(); // add x0, x1, x2 -> stays 0
    cpu.step(0x0030_2223).unwrap(); // sw x3, 4(x0)
    cpu.step(0x0040_2203).unwrap(); // lw x4, 4(x0)
    cpu.step(0x0000_0073).unwrap(); // ecall

    assert_eq!(cpu.regs[0], 0);
    assert_eq!(cpu.regs[3], 30);
    assert_eq!(cpu.regs[4], 30);
    assert!(cpu.halted);
    assert_eq!(cpu.step(0x0000_0073), Err(CpuError::Halted));
}
