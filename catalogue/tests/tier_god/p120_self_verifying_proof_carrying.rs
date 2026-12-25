#[test]
fn verifies_and_executes_certified_bytecode() {
    let prog = [Op::Push(10), Op::Dup, Op::Push(3), Op::Sub, Op::Add, Op::Halt];
    let cert = Certificate { max_stack: 3, step_bound: 6 };
    assert_eq!(verify_pcc(&prog, &cert), Ok(3));
    assert_eq!(execute_verified(&prog, &cert), Ok(vec![17]));
}

#[test]
fn rejects_underflow_and_overflow_certificates() {
    let underflow = [Op::Push(1), Op::Add, Op::Halt];
    assert_eq!(
        verify_pcc(&underflow, &Certificate { max_stack: 4, step_bound: 4 }),
        Err(VerifyError::StackUnderflow { pc: 1 })
    );

    let overflow = [Op::Push(1), Op::Push(2), Op::Push(3), Op::Halt];
    assert_eq!(
        verify_pcc(&overflow, &Certificate { max_stack: 2, step_bound: 4 }),
        Err(VerifyError::StackOverflow { pc: 2, depth: 3, limit: 2 })
    );
}

#[test]
fn rejects_step_bound_violation_and_missing_halt() {
    let no_halt = [Op::Push(1), Op::Pop];
    assert_eq!(
        verify_pcc(&no_halt, &Certificate { max_stack: 2, step_bound: 5 }),
        Err(VerifyError::MissingHalt)
    );
    assert_eq!(
        verify_pcc(&no_halt, &Certificate { max_stack: 2, step_bound: 1 }),
        Err(VerifyError::StepBoundExceeded { steps: 2, limit: 1 })
    );
}
