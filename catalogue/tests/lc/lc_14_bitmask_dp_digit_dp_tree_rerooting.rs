#[test]
fn tsp_min_cost_cases() {
    let dist = vec![
        vec![0, 10, 15, 20],
        vec![10, 0, 35, 25],
        vec![15, 35, 0, 30],
        vec![20, 25, 30, 0],
    ];
    assert_eq!(tsp_min_cost(&dist), Some(80));

    let inf = u64::MAX;
    let disconnected = vec![
        vec![0, 5, inf],
        vec![inf, 0, 5],
        vec![inf, inf, 0],
    ];
    assert_eq!(tsp_min_cost(&disconnected), None);
    assert_eq!(tsp_min_cost(&[vec![0]]), Some(0));
}

#[test]
fn tree_rerooting_example() {
    let edges = [(0, 1), (0, 2), (2, 3), (2, 4), (2, 5)];
    assert_eq!(sum_of_distances_in_tree(6, &edges), vec![8, 12, 6, 10, 10, 10]);
}

#[test]
fn tree_rerooting_path_and_single() {
    assert_eq!(sum_of_distances_in_tree(1, &[]), vec![0]);
    let path = [(0, 1), (1, 2), (2, 3), (3, 4)];
    assert_eq!(sum_of_distances_in_tree(5, &path), vec![10, 7, 6, 7, 10]);
}
