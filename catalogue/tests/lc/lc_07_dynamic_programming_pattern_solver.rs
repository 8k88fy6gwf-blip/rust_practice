#[test]
fn knapsack_01_cases() {
    assert_eq!(knapsack_01(&[1, 3, 4, 5], &[1, 4, 5, 7], 7), 9);
    assert_eq!(knapsack_01(&[10, 20, 30], &[60, 100, 120], 50), 220);
    assert_eq!(knapsack_01(&[10], &[100], 5), 0);
}

#[test]
fn edit_distance_cases() {
    assert_eq!(edit_distance("horse", "ros"), 3);
    assert_eq!(edit_distance("intention", "execution"), 5);
    assert_eq!(edit_distance("", "abc"), 3);
    assert_eq!(edit_distance("same", "same"), 0);
}

#[test]
fn lis_length_cases() {
    assert_eq!(lis_length(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
    assert_eq!(lis_length(&[0, 1, 0, 3, 2, 3]), 4);
    assert_eq!(lis_length(&[7, 7, 7, 7]), 1);
    assert_eq!(lis_length(&[]), 0);
}

#[test]
fn coin_change_min_cases() {
    assert_eq!(coin_change_min(&[1, 2, 5], 11), Some(3));
    assert_eq!(coin_change_min(&[2], 3), None);
    assert_eq!(coin_change_min(&[1, 5, 10], 0), Some(0));
}
