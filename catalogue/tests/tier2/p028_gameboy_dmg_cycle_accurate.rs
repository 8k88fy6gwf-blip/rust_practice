#[test]
fn decodes_core_opcodes_and_cb_prefix() {
    let mem = [0x00, 0x3E, 0x42, 0x80, 0xC3, 0x34, 0x12, 0xCB, 0x7F];
    assert_eq!(decode(&mem, 0), Decoded { instr: Instruction::Nop, len: 1, cycles: 4 });
    assert_eq!(
        decode(&mem, 1),
        Decoded { instr: Instruction::LdImm8 { dst: Reg8::A, val: 0x42 }, len: 2, cycles: 8 }
    );
    assert_eq!(decode(&mem, 3), Decoded { instr: Instruction::AddA(Reg8::B), len: 1, cycles: 4 });
    assert_eq!(decode(&mem, 4), Decoded { instr: Instruction::Jp(0x1234), len: 3, cycles: 16 });
    assert_eq!(
        decode(&mem, 7),
        Decoded { instr: Instruction::CbBit { bit: 7, reg: Reg8::A }, len: 2, cycles: 8 }
    );
}

#[test]
fn executes_loop_with_flags_and_cycles() {
    // LD B, 3; loop @ 2: INC A; DEC B; JP NZ, 2; HALT
    let rom = [
        0x06, 0x03, // LD B, 3
        0x3C,       // INC A
        0x05,       // DEC B
        0xC2, 0x02, 0x00, // JP NZ, 0x0002
        0x76,       // HALT
    ];
    let mut cpu = Cpu::new();
    while !cpu.halted {
        cpu.step(&rom);
    }
    assert_eq!(cpu.a, 3);
    assert_eq!(cpu.b, 0);
    assert!(cpu.flag_z());
    assert!(cpu.flag_n());
    // 8 + 3*(4+4) + 2*16 + 12 + 4 = 80 cycles
    assert_eq!(cpu.cycles, 80);
}

#[test]
fn add_sets_half_carry_and_carry() {
    let rom = [0x3E, 0xFF, 0x06, 0x01, 0x80];
    let mut cpu = Cpu::new();
    cpu.step(&rom);
    cpu.step(&rom);
    cpu.step(&rom);
    assert_eq!(cpu.a, 0);
    assert!(cpu.flag_z());
    assert!(!cpu.flag_n());
    assert!(cpu.flag_h());
    assert!(cpu.flag_c());
}
