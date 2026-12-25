#[test]
fn k_way_merge_combines_sorted_runs_and_empty_runs() {
    let runs = vec![
        vec![1, 5, 9],
        vec![],
        vec![2, 3, 10],
        vec![0, 5, 8, 12],
    ];
    assert_eq!(k_way_merge(runs), vec![0, 1, 2, 3, 5, 5, 8, 9, 10, 12]);
}

#[test]
fn k_way_merge_handles_no_runs() {
    let empty: Vec<Vec<i32>> = vec![];
    assert_eq!(k_way_merge(empty), Vec::<i32>::new());
}

#[test]
fn external_merge_sort_matches_std_sort() {
    let input = vec![42, 7, 19, 3, 42, 0, -5, 11, 23, 8, 1, 99, 13];
    let mut expected = input.clone();
    expected.sort();
    assert_eq!(external_merge_sort(input, 3), expected);
}

#[test]
fn merge_and_reduce_aggregates_duplicate_keys() {
    let runs = vec![
        vec![("apple", 2), ("pear", 1)],
        vec![("apple", 3), ("banana", 4)],
        vec![("banana", 1), ("pear", 5)],
    ];
    let reduced = merge_and_reduce(runs, |a, b| a + b);
    assert_eq!(reduced, vec![("apple", 5), ("banana", 5), ("pear", 6)]);
}
