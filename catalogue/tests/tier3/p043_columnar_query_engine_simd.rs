#[test]
fn filter_gt_mask_selects_strictly_greater() {
    let mask = filter_gt_mask(&[1, 5, 3, 5, 9, -2], 3);
    assert_eq!(mask, vec![false, true, false, true, true, false]);
}

#[test]
fn masked_sum_handles_multiple_lanes_and_remainder() {
    let vals: Vec<f64> = (1..=19).map(|x| x as f64).collect();
    let mask: Vec<bool> = (1..=19).map(|x| x % 2 == 0).collect();
    let expected: f64 = (1..=19).filter(|x| x % 2 == 0).sum::<i32>() as f64;
    assert!((masked_sum(&vals, &mask) - expected).abs() < 1e-12);
}

#[test]
fn filter_and_sum_returns_count_and_total() {
    let batch = ColumnBatch::new(vec![10, 20, 5, 30, 15], vec![1.5, 2.0, 100.0, 3.5, 4.0]);
    let (count, sum) = filter_and_sum(&batch, 12);
    assert_eq!(count, 3);
    assert!((sum - 9.5).abs() < 1e-12);
}

#[test]
fn group_sum_bounded_aggregates_buckets() {
    let sums = group_sum_bounded(&[0, 2, 0, 1, 2], &[1.0, 2.5, 3.0, 4.0, 5.5], 3);
    assert_eq!(sums, vec![4.0, 4.0, 8.0]);
}
