#[test]
fn parses_plain_text_and_c0_controls() {
    let mut p = AnsiParser::new();
    let actions = p.parse_slice(b"Hi\r\n");
    assert_eq!(
        actions,
        vec![
            Action::Print('H'),
            Action::Print('i'),
            Action::Execute(b'\r'),
            Action::Execute(b'\n'),
        ]
    );
    assert_eq!(p.state(), State::Ground);
}

#[test]
fn parses_csi_sgr_and_cursor_commands() {
    let mut p = AnsiParser::new();
    let actions = p.parse_slice(b"\x1b[1;31mOK\x1b[0m\x1b[H");
    assert_eq!(
        actions,
        vec![
            Action::CsiDispatch { params: vec![1, 31], final_byte: b'm' },
            Action::Print('O'),
            Action::Print('K'),
            Action::CsiDispatch { params: vec![0], final_byte: b'm' },
            Action::CsiDispatch { params: vec![], final_byte: b'H' },
        ]
    );
}

#[test]
fn skips_osc_terminated_by_bel_or_st() {
    let mut p = AnsiParser::new();
    let actions = p.parse_slice(b"\x1b]0;Window Title\x07A\x1b]2;Next\x1b\\B");
    assert_eq!(actions, vec![Action::Print('A'), Action::Print('B')]);
    assert_eq!(p.state(), State::Ground);
}
