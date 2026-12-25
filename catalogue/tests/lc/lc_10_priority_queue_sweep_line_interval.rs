#[test]
fn merge_k_sorted_cases() {
    let lists = vec![vec![1, 4, 5], vec![1, 3, 4], vec![2, 6], vec![]];
    assert_eq!(merge_k_sorted(&lists), vec![1, 1, 2, 3, 4, 4, 5, 6]);
    assert_eq!(merge_k_sorted(&[]), vec![]);
}

#[test]
fn min_meeting_rooms_cases() {
    assert_eq!(min_meeting_rooms(&[(0, 30), (5, 10), (15, 20)]), 2);
    assert_eq!(min_meeting_rooms(&[(7, 10), (2, 4)]), 1);
    assert_eq!(min_meeting_rooms(&[(0, 10), (10, 20), (20, 30)]), 1);
    assert_eq!(min_meeting_rooms(&[]), 0);
}

#[test]
fn merge_intervals_cases() {
    assert_eq!(
        merge_intervals(&[(1, 3), (2, 6), (8, 10), (15, 18)]),
        vec![(1, 6), (8, 10), (15, 18)]
    );
    assert_eq!(merge_intervals(&[(1, 4), (4, 5)]), vec![(1, 5)]);
    assert_eq!(merge_intervals(&[]), vec![]);
}

#[test]
fn task_scheduler_cooldown_cases() {
    assert_eq!(least_interval_cooldown(b"AAABBB", 2), 8);
    assert_eq!(least_interval_cooldown(b"AAABBB", 0), 6);
    assert_eq!(least_interval_cooldown(b"AAAAAABCDEFG", 2), 16);
    assert_eq!(least_interval_cooldown(b"", 5), 0);
}
