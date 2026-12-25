#[test]
fn evaluates_dag_and_sum_ranges() {
    let mut s = Sheet::new();
    s.set("A1", "10");
    s.set("A2", "20");
    s.set("A3", "=A1 + A2 * 2");
    s.set("B1", "=SUM(A1:A3)");
    let vals = s.evaluate_all().unwrap();
    assert_eq!(vals["A3"], 50.0);
    assert_eq!(vals["B1"], 80.0);
}

#[test]
fn detects_circular_dependency() {
    let mut s = Sheet::new();
    s.set("A1", "=B1 + 1");
    s.set("B1", "=A1 + 1");
    assert!(matches!(s.evaluate_all(), Err(SheetError::Cycle(_))));
}

#[test]
fn detects_self_cycle_and_unknown_cell() {
    let mut self_ref = Sheet::new();
    self_ref.set("A1", "=A1");
    assert!(matches!(self_ref.evaluate_all(), Err(SheetError::Cycle(_))));

    let mut missing = Sheet::new();
    missing.set("A1", "=Z9 + 1");
    assert_eq!(
        missing.evaluate_all(),
        Err(SheetError::UnknownCell("Z9".into()))
    );
}

#[test]
fn handles_division_by_zero_and_parens() {
    let mut ok = Sheet::new();
    ok.set("A1", "=(2 + 3) * (10 - 4) / 3");
    assert_eq!(ok.evaluate_all().unwrap()["A1"], 10.0);

    let mut div0 = Sheet::new();
    div0.set("A1", "=5 / (2 - 2)");
    assert_eq!(div0.evaluate_all(), Err(SheetError::DivisionByZero));
}
