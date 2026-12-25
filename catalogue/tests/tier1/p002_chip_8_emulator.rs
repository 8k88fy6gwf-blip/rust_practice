#[test]
fn load_add_and_carry_flag() {
    let mut vm = Chip8::new();
    // LD V0, 0xF0; LD V1, 0x20; ADD V0, V1 (8014); ADD V0, 0x05 (7005)
    let rom = [0x60, 0xF0, 0x61, 0x20, 0x80, 0x14, 0x70, 0x05];
    vm.load_rom(&rom);
    for _ in 0..4 {
        vm.step().unwrap();
    }
    assert_eq!(vm.v[0], 0x15);
    assert_eq!(vm.v[0xF], 1);
}

#[test]
fn call_and_ret_round_trip() {
    let mut vm = Chip8::new();
    // 0x200: CALL 0x206; 0x202: LD V2, 0x42; 0x204: JP 0x204
    // 0x206: LD V1, 0x99; 0x208: RET
    let rom = [
        0x22, 0x06,
        0x62, 0x42,
        0x12, 0x04,
        0x61, 0x99,
        0x00, 0xEE,
    ];
    vm.load_rom(&rom);
    vm.step().unwrap(); // CALL 0x206
    assert_eq!(vm.pc, 0x206);
    assert_eq!(vm.sp, 1);
    vm.step().unwrap(); // LD V1, 0x99
    vm.step().unwrap(); // RET
    assert_eq!(vm.pc, 0x202);
    vm.step().unwrap(); // LD V2, 0x42
    assert_eq!(vm.v[1], 0x99);
    assert_eq!(vm.v[2], 0x42);
}

#[test]
fn draw_xor_collision_and_clear() {
    let mut vm = Chip8::new();
    // Sprite at 0x300: 0b1010_0000
    vm.memory[0x300] = 0b1010_0000;
    // LD I, 0x300; LD V0, 2; LD V1, 1; DRW V0, V1, 1; DRW V0, V1, 1; CLS
    let rom = [
        0xA3, 0x00,
        0x60, 0x02,
        0x61, 0x01,
        0xD0, 0x11,
        0xD0, 0x11,
        0x00, 0xE0,
    ];
    vm.load_rom(&rom);
    for _ in 0..4 {
        vm.step().unwrap();
    }
    assert!(vm.display[DISPLAY_W + 2]);
    assert!(vm.display[DISPLAY_W + 4]);
    assert_eq!(vm.v[0xF], 0);

    vm.step().unwrap(); // second DRW toggles off and sets VF=1
    assert!(!vm.display[DISPLAY_W + 2]);
    assert_eq!(vm.v[0xF], 1);

    vm.display[0] = true;
    vm.step().unwrap(); // CLS
    assert!(!vm.display[0]);
}

#[test]
fn skip_if_equal_and_timers() {
    let mut vm = Chip8::new();
    vm.delay_timer = 1;
    vm.tick_timers();
    vm.tick_timers();
    assert_eq!(vm.delay_timer, 0);

    // LD V0, 7; SE V0, 7; LD V1, 1 (skipped); LD V2, 9
    let rom = [0x60, 0x07, 0x30, 0x07, 0x61, 0x01, 0x62, 0x09];
    vm.load_rom(&rom);
    vm.step().unwrap();
    vm.step().unwrap();
    vm.step().unwrap();
    assert_eq!(vm.v[1], 0);
    assert_eq!(vm.v[2], 9);
}

#[test]
fn ret_underflow_errors() {
    let mut vm = Chip8::new();
    vm.load_rom(&[0x00, 0xEE]);
    assert!(vm.step().is_err());
}
