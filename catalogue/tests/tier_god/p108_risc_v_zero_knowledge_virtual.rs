#[test]
fn executes_and_verifies_loop_sum() {
    // Sum 1..=4 into x2 using x1 as counter.
    let prog = [
        Instr::Addi { rd: 1, rs1: 0, imm: 4 },
        Instr::Addi { rd: 2, rs1: 0, imm: 0 },
        Instr::Beq { rs1: 1, rs2: 0, offset: 4 },
        Instr::Add { rd: 2, rs1: 2, rs2: 1 },
        Instr::Addi { rd: 1, rs1: 1, imm: -1 },
        Instr::Beq { rs1: 0, rs2: 0, offset: -3 },
        Instr::Halt,
    ];
    let trace = execute(&prog, [0; 8], 64).unwrap();
    assert_eq!(trace.last().unwrap().regs[2], 10);
    assert_eq!(verify_trace(&prog, &trace), Ok(()));
}

#[test]
fn verifier_detects_tampered_register_row() {
    let prog = [
        Instr::Addi { rd: 1, rs1: 0, imm: 7 },
        Instr::Mul { rd: 2, rs1: 1, rs2: 1 },
        Instr::Halt,
    ];
    let mut trace = execute(&prog, [0; 8], 10).unwrap();
    assert_eq!(trace.last().unwrap().regs[2], 49);
    trace[2].regs[2] = 50;
    assert!(verify_trace(&prog, &trace).is_err());
}

#[test]
fn x0_remains_hardwired_to_zero() {
    let prog = [
        Instr::Addi { rd: 0, rs1: 0, imm: 99 },
        Instr::Addi { rd: 1, rs1: 0, imm: 5 },
        Instr::Halt,
    ];
    let trace = execute(&prog, [42, 0, 0, 0, 0, 0, 0, 0], 10).unwrap();
    assert_eq!(trace.last().unwrap().regs[0], 0);
    assert_eq!(trace.last().unwrap().regs[1], 5);
    assert_eq!(verify_trace(&prog, &trace), Ok(()));
}
