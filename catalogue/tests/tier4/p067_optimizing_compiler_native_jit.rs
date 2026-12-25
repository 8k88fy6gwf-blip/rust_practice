#[test]
fn folds_constant_chain_and_dce() {
    let prog = vec![
        Inst::Const(ValueId(0), 6),
        Inst::Const(ValueId(1), 7),
        Inst::BinOp(ValueId(2), BinOp::Mul, ValueId(0), ValueId(1)),
        Inst::Const(ValueId(3), 10),
        Inst::BinOp(ValueId(4), BinOp::Add, ValueId(2), ValueId(3)),
        Inst::Ret(ValueId(4)),
    ];
    let folded = dead_code_elim(&constant_fold(&prog));
    assert_eq!(folded, vec![Inst::Const(ValueId(4), 52), Inst::Ret(ValueId(4))]);
    assert_eq!(eval_ssa(&prog, &[]), Ok(52));
    assert_eq!(eval_ssa(&folded, &[]), Ok(52));
}

#[test]
fn algebraic_identities_and_copy_prop() {
    let x = ValueId(0);
    let prog = vec![
        Inst::Const(ValueId(1), 0),
        Inst::Const(ValueId(2), 1),
        Inst::BinOp(ValueId(3), BinOp::Add, x, ValueId(1)),
        Inst::BinOp(ValueId(4), BinOp::Mul, ValueId(3), ValueId(2)),
        Inst::Ret(ValueId(4)),
    ];
    let opt = dead_code_elim(&constant_fold(&prog));
    assert_eq!(opt, vec![Inst::Ret(x)]);
    assert_eq!(eval_ssa(&opt, &[(x, 99)]), Ok(99));
}

#[test]
fn preserves_div_by_zero_trap() {
    let prog = vec![
        Inst::Const(ValueId(0), 10),
        Inst::Const(ValueId(1), 0),
        Inst::BinOp(ValueId(2), BinOp::Div, ValueId(0), ValueId(1)),
        Inst::Const(ValueId(3), 7),
        Inst::Ret(ValueId(3)),
    ];
    let opt = dead_code_elim(&constant_fold(&prog));
    assert_eq!(eval_ssa(&prog, &[]), Err(SsaError::DivisionByZero));
    assert_eq!(eval_ssa(&opt, &[]), Err(SsaError::DivisionByZero));
}

#[test]
fn sub_self_and_mul_zero_fold() {
    let x = ValueId(0);
    let prog = vec![
        Inst::BinOp(ValueId(1), BinOp::Sub, x, x),
        Inst::Ret(ValueId(1)),
    ];
    let opt = dead_code_elim(&constant_fold(&prog));
    assert_eq!(opt, vec![Inst::Const(ValueId(1), 0), Inst::Ret(ValueId(1))]);
    assert_eq!(eval_ssa(&opt, &[(x, 12345)]), Ok(0));
}
