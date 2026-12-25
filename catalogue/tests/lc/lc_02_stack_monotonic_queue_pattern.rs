#[test]
fn balanced_brackets_cases() {
    assert!(is_balanced_brackets(""));
    assert!(is_balanced_brackets("({[]})()"));
    assert!(!is_balanced_brackets("([)]"));
    assert!(!is_balanced_brackets("((("));
    assert!(!is_balanced_brackets("]"));
    assert!(!is_balanced_brackets("(a)"));
}

#[test]
fn next_greater_elements_cases() {
    assert_eq!(
        next_greater_elements(&[2, 1, 2, 4, 3]),
        vec![Some(4), Some(2), Some(4), None, None]
    );
    assert_eq!(next_greater_elements(&[5, 4, 3]), vec![None, None, None]);
    assert_eq!(next_greater_elements(&[]), vec![]);
}

#[test]
fn largest_rectangle_histogram_cases() {
    assert_eq!(largest_rectangle_histogram(&[2, 1, 5, 6, 2, 3]), 10);
    assert_eq!(largest_rectangle_histogram(&[2, 4]), 4);
    assert_eq!(largest_rectangle_histogram(&[4, 4, 4, 4]), 16);
    assert_eq!(largest_rectangle_histogram(&[]), 0);
}

#[test]
fn sliding_window_max_cases() {
    assert_eq!(
        sliding_window_max(&[1, 3, -1, -3, 5, 3, 6, 7], 3),
        vec![3, 3, 5, 5, 6, 7]
    );
    assert_eq!(sliding_window_max(&[9, 5, 3], 1), vec![9, 5, 3]);
    assert_eq!(sliding_window_max(&[1, 2], 3), vec![]);
    assert_eq!(sliding_window_max(&[1, 2], 0), vec![]);
}
