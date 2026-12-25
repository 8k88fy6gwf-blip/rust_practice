#[test]
fn vm_arithmetic_and_loop() {
    // Compute 5! = 120 using locals[0] = n, locals[1] = acc
    let program = [
        Op::PushInt(5),
        Op::StoreLocal(0),
        Op::PushInt(1),
        Op::StoreLocal(1),
        // loop @ 4: if n == 0 jump 19
        Op::LoadLocal(0),
        Op::PushInt(0),
        Op::Eq,
        Op::JumpIfFalse(9),
        Op::Jump(19),
        // acc = acc * n
        Op::LoadLocal(1),
        Op::LoadLocal(0),
        Op::Mul,
        Op::StoreLocal(1),
        // n = n - 1
        Op::LoadLocal(0),
        Op::PushInt(1),
        Op::Sub,
        Op::StoreLocal(0),
        Op::Jump(4),
        Op::Halt,
        Op::LoadLocal(1),
        Op::Halt,
    ];
    let mut vm = Vm::new();
    assert_eq!(vm.exec(&program), Ok(Value::Int(120)));
}

#[test]
fn gc_collects_cyclic_unreachable_pairs() {
    let mut vm = Vm::new();
    // Create a reachable pair rooted in local 0
    let keep = vm.alloc_pair(Value::Int(1), Value::Int(2));
    vm.set_local(0, Value::Obj(keep));

    // Create an unreachable cycle a <-> b
    let a = vm.alloc_pair(Value::Null, Value::Null);
    let b = vm.alloc_pair(Value::Obj(a), Value::Null);
    vm.push_root(Value::Obj(a));
    vm.push_root(Value::Obj(b));
    vm.exec(&[Op::SetCdr, Op::Halt]).unwrap();
    assert_eq!(vm.get_pair(a).unwrap().cdr, Value::Obj(b));
    assert_eq!(vm.get_pair(b).unwrap().car, Value::Obj(a));
    assert_eq!(vm.live_objects(), 3);

    let freed = vm.gc_collect();
    assert_eq!(freed, 2);
    assert_eq!(vm.live_objects(), 1);
    assert_eq!(vm.get_pair(keep).unwrap().car, Value::Int(1));
}

#[test]
fn vm_errors_on_underflow_and_type_mismatch() {
    let mut vm = Vm::new();
    assert_eq!(vm.exec(&[Op::Add]), Err(VmError::StackUnderflow));
    assert_eq!(
        vm.exec(&[Op::PushBool(true), Op::PushInt(1), Op::Add]),
        Err(VmError::TypeMismatch)
    );
}
