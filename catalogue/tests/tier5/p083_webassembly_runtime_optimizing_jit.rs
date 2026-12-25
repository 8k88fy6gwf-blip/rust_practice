#[test]
fn valid_arithmetic_and_select() {
    let spec = FuncSpec {
        params: vec![ValType::I32, ValType::I32],
        locals: vec![],
        results: vec![ValType::I32],
    };
    let body = [
        Instr::LocalGet(0),
        Instr::LocalGet(1),
        Instr::LocalGet(0),
        Instr::LocalGet(1),
        Instr::Eq(ValType::I32),
        Instr::Select,
    ];
    assert_eq!(validate_function(&spec, &body), Ok(()));
}

#[test]
fn rejects_type_mismatch_and_underflow() {
    let spec = FuncSpec {
        params: vec![ValType::I32, ValType::I64],
        locals: vec![],
        results: vec![ValType::I32],
    };
    let mismatch = [Instr::LocalGet(0), Instr::LocalGet(1), Instr::Add(ValType::I32)];
    assert_eq!(
        validate_function(&spec, &mismatch),
        Err(ValidationError::TypeMismatch {
            expected: ValType::I32,
            found: ValType::I64,
        })
    );
    assert_eq!(
        validate_function(&spec, &[Instr::Drop]),
        Err(ValidationError::StackUnderflow)
    );
}

#[test]
fn rejects_bad_local_and_wrong_result_stack() {
    let spec = FuncSpec {
        params: vec![ValType::F64],
        locals: vec![],
        results: vec![ValType::I32],
    };
    assert_eq!(
        validate_function(&spec, &[Instr::LocalGet(5)]),
        Err(ValidationError::InvalidLocal(5))
    );
    assert_eq!(
        validate_function(&spec, &[Instr::LocalGet(0)]),
        Err(ValidationError::ResultMismatch {
            expected: vec![ValType::I32],
            found: vec![ValType::F64],
        })
    );
}
