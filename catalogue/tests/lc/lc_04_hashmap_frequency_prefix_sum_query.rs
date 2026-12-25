#[test]
fn group_anagrams_cases() {
    let words = ["eat", "tea", "tan", "ate", "nat", "bat"];
    assert_eq!(
        group_anagrams(&words),
        vec![
            vec!["ate", "eat", "tea"],
            vec!["bat"],
            vec!["nat", "tan"],
        ]
    );
    assert!(group_anagrams(&[]).is_empty());
}

#[test]
fn subarray_sum_equals_k_cases() {
    assert_eq!(subarray_sum_equals_k(&[1, 1, 1], 2), 2);
    assert_eq!(subarray_sum_equals_k(&[1, 2, 3], 3), 2);
    assert_eq!(subarray_sum_equals_k(&[3, 4, -7, 1, 3, 3, 1, -4], 7), 4);
    assert_eq!(subarray_sum_equals_k(&[0, 0, 0], 0), 6);
}

#[test]
fn longest_consecutive_cases() {
    assert_eq!(longest_consecutive_sequence(&[100, 4, 200, 1, 3, 2]), 4);
    assert_eq!(longest_consecutive_sequence(&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1]), 9);
    assert_eq!(longest_consecutive_sequence(&[]), 0);
}

#[test]
fn num_matrix_2d_queries() {
    let mat = vec![
        vec![3, 0, 1, 4, 2],
        vec![5, 6, 3, 2, 1],
        vec![1, 2, 0, 1, 5],
        vec![4, 1, 0, 1, 7],
        vec![1, 0, 3, 0, 5],
    ];
    let nm = NumMatrix2D::new(&mat);
    assert_eq!(nm.sum_region(2, 1, 4, 3), 8);
    assert_eq!(nm.sum_region(1, 1, 2, 2), 11);
    assert_eq!(nm.sum_region(1, 2, 2, 4), 12);
    assert_eq!(nm.sum_region(0, 0, 0, 0), 3);
}
