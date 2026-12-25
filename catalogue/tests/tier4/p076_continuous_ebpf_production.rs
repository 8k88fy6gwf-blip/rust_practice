#[test]
fn records_aggregates_and_renders_folded() {
    let mut fg = FlamegraphFolder::new();
    fg.record_stack(&["main", "work", "hash"], 5);
    fg.record_stack(&["main", "work", "hash"], 7);
    fg.record_stack(&["main", "io"], 3);
    fg.record_stack(&[], 99);

    assert_eq!(fg.to_folded(), "main;io 3\nmain;work;hash 12");
}

#[test]
fn top_self_and_inclusive_counts() {
    let mut fg = FlamegraphFolder::new();
    fg.record_stack(&["main", "a", "a", "leaf"], 10);
    fg.record_stack(&["main", "b", "leaf"], 5);
    fg.record_stack(&["main", "c"], 2);

    assert_eq!(
        fg.top_self(2),
        vec![("leaf".into(), 15), ("c".into(), 2)]
    );
    assert_eq!(
        fg.top_inclusive(2),
        vec![("main".into(), 17), ("leaf".into(), 15)]
    );
}

#[test]
fn merge_and_parse_roundtrip() {
    let a = FlamegraphFolder::from_folded("main;foo 4\n\nbadline\nmain;bar 1\n");
    let b = FlamegraphFolder::from_folded("main;foo 6\nmain;baz 2\n");
    let mut merged = a;
    merged.merge(&b);
    assert_eq!(merged.to_folded(), "main;bar 1\nmain;baz 2\nmain;foo 10");
}
