#[test]
fn two_variable_production_mix() {
    // Maximize 3x + 2y subject to:
    //   2x +  y <= 18
    //   2x + 3y <= 42
    //   3x +  y <= 24
    // Optimal: x = 3, y = 12, value = 33
    let c = [3.0, 2.0];
    let a = vec![vec![2.0, 1.0], vec![2.0, 3.0], vec![3.0, 1.0]];
    let b = [18.0, 42.0, 24.0];

    match simplex_max(&c, &a, &b) {
        LpStatus::Optimal { value, solution } => {
            assert!((value - 33.0).abs() < 1e-7);
            assert!((solution[0] - 3.0).abs() < 1e-7);
            assert!((solution[1] - 12.0).abs() < 1e-7);
        }
        other => panic!("expected Optimal, got {other:?}"),
    }
}

#[test]
fn three_variable_resource_allocation() {
    // Maximize 5x + 4y + 3z subject to:
    //   2x + 3y +  z <= 5
    //   4x +  y + 2z <= 11
    //   3x + 4y + 2z <= 8
    // Optimal: x = 2, y = 0, z = 1, value = 13
    let c = [5.0, 4.0, 3.0];
    let a = vec![
        vec![2.0, 3.0, 1.0],
        vec![4.0, 1.0, 2.0],
        vec![3.0, 4.0, 2.0],
    ];
    let b = [5.0, 11.0, 8.0];

    match simplex_max(&c, &a, &b) {
        LpStatus::Optimal { value, solution } => {
            assert!((value - 13.0).abs() < 1e-7);
            assert!((solution[0] - 2.0).abs() < 1e-7);
            assert!(solution[1].abs() < 1e-7);
            assert!((solution[2] - 1.0).abs() < 1e-7);
        }
        other => panic!("expected Optimal, got {other:?}"),
    }
}

#[test]
fn detects_unbounded_lp() {
    // Maximize x + y subject to x - y <= 1, x >= 0, y >= 0 -> unbounded
    let status = simplex_max(&[1.0, 1.0], &[vec![1.0, -1.0]], &[1.0]);
    assert_eq!(status, LpStatus::Unbounded);
}
