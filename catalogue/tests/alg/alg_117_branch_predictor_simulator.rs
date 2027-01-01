#[test]
fn loop_accuracy_and_initial_state() {
    let mut p = BimodalPredictor::new(64);
    assert!(!p.predict(0));
    assert_eq!(p.accuracy(), 0.0);
    for _ in 0..100 {
        for _ in 0..99 { p.record(0x100, true); }
        p.record(0x100, false);
    }
    assert!(p.accuracy() > 0.97, "accuracy {}", p.accuracy());
    for _ in 0..20 { p.record(0x200, true); }
    assert!(p.predict(0x200));
}

#[test]
fn gshare_learns_correlated_history() {
    let pattern = [true, true, false, true];
    let mut trace = Vec::new();
    for _ in 0..200 {
        for &t in &pattern { trace.push((0x1000u64, t)); }
    }
    let (bim, gsh) = compare_predictors(&trace, 32, 4);
    assert!(gsh > bim, "gshare {gsh} should beat bimodal {bim}");
    assert!(gsh > 0.95, "gshare accuracy {gsh}");
    let mut g = GSharePredictor::new(16, 4);
    for &(pc, t) in &trace { g.record(pc, t); }
    assert!(g.history() < 16);
    assert_eq!(g.total, trace.len() as u64);
}

#[test]
fn hysteresis_and_per_pc_table_entries() {
    let mut p = BimodalPredictor::new(8);
    p.record(0, true);
    p.record(0, true);
    assert!(p.predict(0));
    assert!(!p.predict(4));
    p.record(0, false);
    assert!(p.predict(0));
    p.record(0, false);
    assert!(!p.predict(0));
    let empty_g = GSharePredictor::new(8, 3);
    assert_eq!(empty_g.accuracy(), 0.0);
}
