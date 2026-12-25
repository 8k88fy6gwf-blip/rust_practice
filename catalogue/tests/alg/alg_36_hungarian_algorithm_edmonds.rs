#[test]
fn hungarian_solves_classic_3x3_matrix() {
    let costs = vec![
        vec![9, 2, 7],
        vec![6, 4, 3],
        vec![5, 8, 1],
    ];
    let (total, assign) = hungarian(&costs);
    // Optimal: (0,1)=2 + (1,0)=6 + (2,2)=1 = 9
    assert_eq!(total, 9);
    assert_eq!(assign, vec![1, 0, 2]);
}

#[test]
fn hungarian_handles_rectangular_and_negative_costs() {
    let costs = vec![
        vec![-1, 4, 2, 8],
        vec![3, -5, 6, 1],
        vec![2, 0, -3, 5],
    ];
    let (total, assign) = hungarian(&costs);
    assert_eq!(total, -9); // -1 + -5 + -3
    assert_eq!(assign, vec![0, 1, 2]);
}

#[test]
fn hungarian_matches_brute_force_on_4x4() {
    let costs = vec![
        vec![10, 19, 8, 15],
        vec![10, 18, 7, 17],
        vec![13, 16, 9, 14],
        vec![12, 19, 8, 18],
    ];
    let (total, assign) = hungarian(&costs);
    let mut best = i64::MAX;
    for a in 0..4 {
        for b in 0..4 {
            if b == a { continue; }
            for c in 0..4 {
                if c == a || c == b { continue; }
                let d = 6 - a - b - c;
                best = best.min(costs[0][a] + costs[1][b] + costs[2][c] + costs[3][d]);
            }
        }
    }
    assert_eq!(total, best);
    let computed: i64 = (0..4).map(|r| costs[r][assign[r]]).sum();
    assert_eq!(computed, best);
}
