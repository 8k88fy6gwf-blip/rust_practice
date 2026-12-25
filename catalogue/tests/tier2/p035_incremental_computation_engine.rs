#[test]
fn memoizes_within_same_revision() {
    let mut eng = Engine::new();
    eng.set_input("x", 10);
    eng.define_query("double", |ctx| ctx.input("x") * 2);

    assert_eq!(eng.query("double"), 20);
    assert_eq!(eng.query("double"), 20);
    assert_eq!(eng.recompute_count("double"), 1);

    // Setting same value must not bump revision
    let rev = eng.revision();
    eng.set_input("x", 10);
    assert_eq!(eng.revision(), rev);
}

#[test]
fn early_cutoff_skips_downstream_recompute() {
    let mut eng = Engine::new();
    eng.set_input("x", 3);
    eng.define_query("is_even", |ctx| ctx.input("x") % 2);
    eng.define_query("label_code", |ctx| ctx.query("is_even") * 100 + 7);

    assert_eq!(eng.query("label_code"), 107);
    assert_eq!(eng.recompute_count("is_even"), 1);
    assert_eq!(eng.recompute_count("label_code"), 1);

    // 3 -> 5 changes input x, but is_even stays 1 (early cutoff!)
    eng.set_input("x", 5);
    assert_eq!(eng.query("label_code"), 107);
    assert_eq!(eng.recompute_count("is_even"), 2);
    assert_eq!(eng.recompute_count("label_code"), 1);

    // 5 -> 6 changes is_even to 0, so label_code recomputes
    eng.set_input("x", 6);
    assert_eq!(eng.query("label_code"), 7);
    assert_eq!(eng.recompute_count("is_even"), 3);
    assert_eq!(eng.recompute_count("label_code"), 2);
}

#[test]
fn unrelated_input_change_does_not_invalidate_query() {
    let mut eng = Engine::new();
    eng.set_input("a", 4);
    eng.set_input("b", 99);
    eng.define_query("sq_a", |ctx| {
        let a = ctx.input("a");
        a * a
    });
    assert_eq!(eng.query("sq_a"), 16);
    eng.set_input("b", 100);
    assert_eq!(eng.query("sq_a"), 16);
    assert_eq!(eng.recompute_count("sq_a"), 1);
}
