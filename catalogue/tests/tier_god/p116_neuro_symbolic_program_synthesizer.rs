#[test]
fn hashcons_deduplicates_identical_nodes() {
    let mut eg = EGraph::new();
    let x1 = eg.add(ENode::Var("x".into()));
    let x2 = eg.add(ENode::Var("x".into()));
    let a1 = eg.add(ENode::Add(x1, x2));
    let a2 = eg.add(ENode::Add(x2, x1));
    assert_eq!(x1, x2);
    assert_eq!(a1, a2);
    assert_eq!(eg.class_count(), 2);
}

#[test]
fn congruence_closure_merges_parent_expressions() {
    let mut eg = EGraph::new();
    let x = eg.add(ENode::Var("x".into()));
    let y = eg.add(ENode::Var("y".into()));
    let one = eg.add(ENode::Num(1));
    let fx = eg.add(ENode::Add(x, one));
    let fy = eg.add(ENode::Add(y, one));
    assert!(!eg.equiv(fx, fy));
    eg.union(x, y);
    eg.rebuild();
    assert!(eg.equiv(fx, fy));
}

#[test]
fn extracts_strength_reduced_shift_over_mul() {
    let mut eg = EGraph::new();
    let x = eg.add(ENode::Var("x".into()));
    let two = eg.add(ENode::Num(2));
    let one = eg.add(ENode::Num(1));
    let mul = eg.add(ENode::Mul(x, two));
    let shl = eg.add(ENode::Shl(x, one));
    eg.union(mul, shl);
    let (cost, expr) = eg.extract_min_cost(mul).unwrap();
    assert_eq!(cost, 4);
    assert_eq!(expr, "(<< x 1)");
}
