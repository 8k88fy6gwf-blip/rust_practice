#[test]
fn running_median_cases() {
    let mut rm = RunningMedian::new();
    assert_eq!(rm.median(), None);
    rm.push(5);
    assert!((rm.median().unwrap() - 5.0).abs() < 1e-9);
    rm.push(15);
    assert!((rm.median().unwrap() - 10.0).abs() < 1e-9);
    rm.push(1);
    assert!((rm.median().unwrap() - 5.0).abs() < 1e-9);
    rm.push(3);
    assert!((rm.median().unwrap() - 4.0).abs() < 1e-9);
}

#[test]
fn sliding_window_median_odd_and_even() {
    let m1 = sliding_window_median(&[1, 3, -1, -3, 5, 3, 6, 7], 3);
    assert_eq!(m1, vec![1.0, -1.0, -1.0, 3.0, 5.0, 6.0]);

    let m2 = sliding_window_median(&[1, 4, 2, 3], 4);
    assert_eq!(m2, vec![2.5]);

    assert!(sliding_window_median(&[1, 2], 0).is_empty());
    assert!(sliding_window_median(&[1, 2], 5).is_empty());
}

#[test]
fn persistent_array_branching_versions() {
    let mut pa = PersistentArray::from_slice(&[10, 20, 30, 40]);
    let v1 = pa.update(0, 1, 99);
    let v2 = pa.update(0, 3, -5);
    let v3 = pa.update(v1, 2, 77);
    assert_eq!(pa.versions(), 4);

    assert_eq!((0..4).map(|i| pa.get(0, i)).collect::<Vec<_>>(), vec![10, 20, 30, 40]);
    assert_eq!((0..4).map(|i| pa.get(v1, i)).collect::<Vec<_>>(), vec![10, 99, 30, 40]);
    assert_eq!((0..4).map(|i| pa.get(v2, i)).collect::<Vec<_>>(), vec![10, 20, 30, -5]);
    assert_eq!((0..4).map(|i| pa.get(v3, i)).collect::<Vec<_>>(), vec![10, 99, 77, 40]);
}
