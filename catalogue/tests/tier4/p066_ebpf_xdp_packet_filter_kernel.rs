#[test]
fn valid_xdp_filter_passes_and_drops() {
    // Drop packets shorter than 4 bytes or whose byte[0] == 0xFF; otherwise pass.
    let prog = [
        Insn::MovImm { dst: 0, imm: 1 }, // R0 = DROP
        Insn::JmpIfPktTooShort { min_len: 4, target: 5 },
        Insn::LoadPktByte { dst: 3, offset: 0 },
        Insn::JmpEqImm { reg: 3, imm: 0xFF, target: 5 },
        Insn::MovImm { dst: 0, imm: 2 }, // R0 = PASS
        Insn::Exit,
    ];
    assert_eq!(run_xdp(&prog, &[0x01, 0x02]), Ok(XdpAction::Drop));
    assert_eq!(run_xdp(&prog, &[0xFF, 0x02, 0x03, 0x04]), Ok(XdpAction::Drop));
    assert_eq!(run_xdp(&prog, &[0x45, 0x00, 0x00, 0x28]), Ok(XdpAction::Pass));
}

#[test]
fn rejects_unchecked_packet_load() {
    let prog = [
        Insn::LoadPktByte { dst: 0, offset: 2 },
        Insn::Exit,
    ];
    assert_eq!(
        verify(&prog),
        Err(VerifyError::UncheckedPacketLoad {
            pc: 0,
            offset: 2,
            proven_len: 0,
        })
    );
}

#[test]
fn rejects_backward_jump_and_frame_pointer_write() {
    let loop_prog = [
        Insn::MovImm { dst: 0, imm: 2 },
        Insn::JmpEqImm { reg: 0, imm: 2, target: 0 },
        Insn::Exit,
    ];
    assert_eq!(verify(&loop_prog), Err(VerifyError::InvalidJumpTarget(0)));

    let fp_prog = [Insn::MovImm { dst: 10, imm: 0 }, Insn::Exit];
    assert_eq!(verify(&fp_prog), Err(VerifyError::WriteToFramePointer));
}

#[test]
fn rejects_uninit_reg_and_div_by_zero() {
    let uninit = [Insn::AddImm { dst: 4, imm: 1 }, Insn::Exit];
    assert_eq!(verify(&uninit), Err(VerifyError::UninitializedRegister(4)));

    let div0 = [
        Insn::MovImm { dst: 0, imm: 10 },
        Insn::DivImm { dst: 0, imm: 0 },
        Insn::Exit,
    ];
    assert_eq!(verify(&div0), Err(VerifyError::DivisionByZero));
}
