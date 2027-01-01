use super::*;

#[test]
fn store_buffering_allows_both_reads_zero_under_tso_not_sc() {
    let tso = store_buffering_tso();
    let sc = store_buffering_sc();
    let both_zero = vec![vec![0], vec![0]];
    assert!(tso.contains(&both_zero), "TSO allows store buffering outcome");
    assert!(!sc.contains(&both_zero), "SC forbids store buffering outcome");
    assert_eq!(tso.len(), 4);
    assert_eq!(sc.len(), 3);
}

#[test]
fn tso_preserves_store_store_order_message_passing() {
    let outcomes = message_passing_tso();
    assert!(!outcomes.contains(&vec![vec![], vec![1, 0]]), "flag=1 must imply data=1 under TSO store-store order");
    assert!(outcomes.contains(&vec![vec![], vec![0, 0]]));
    assert!(outcomes.contains(&vec![vec![], vec![1, 1]]));
    assert!(outcomes.contains(&vec![vec![], vec![0, 1]]));
}

#[test]
fn fences_force_draining_and_sc_matches_tso_on_fenced_programs() {
    let fenced = vec![
        vec![Op::Write(1, 1), Op::Fence, Op::Read(2)],
        vec![Op::Write(2, 1), Op::Fence, Op::Read(1)],
    ];
    let tso = explore_outcomes(&fenced, false);
    let sc = explore_outcomes(&fenced, true);
    assert_eq!(tso, sc, "local fences remove the TSO store-load reordering outcome");
    assert!(!tso.contains(&vec![vec![0], vec![0]]));
    let empty: Vec<Vec<Op>> = vec![vec![], vec![]];
    assert_eq!(explore_outcomes(&empty, false).len(), 1);
}
