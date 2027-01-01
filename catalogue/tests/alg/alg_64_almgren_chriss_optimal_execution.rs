#[test]
fn risk_neutral_limit_is_twap() {
    let trades = optimal_trades(1000.0, 10, 0.02, 0.1, 0.0);
    assert_eq!(trades.len(), 10);
    for &t in &trades { assert!((t - 100.0).abs() < 1e-6, "trade {t}"); }
    assert!((trades.iter().sum::<f64>() - 1000.0).abs() < 1e-9);
    let (cost, var) = expected_cost_variance(&trades, 0.02, 0.1, 0.05);
    let expected_temp = 0.1 * 1000.0 * 1000.0;
    assert!((cost - (0.5 * 0.05 * 1_000_000.0 + expected_temp)).abs() < 1e-6);
    assert!(var > 0.0);
}

#[test]
fn risk_aversion_front_loads_and_reduces_variance() {
    let low = optimal_execution(1000.0, 10, 0.02, 0.1, 0.05, 0.1);
    let high = optimal_execution(1000.0, 10, 0.02, 0.1, 0.05, 5.0);
    assert!(high.0.iter().all(|&t| t >= 0.0));
    assert!((high.0.iter().sum::<f64>() - 1000.0).abs() < 1e-8);
    assert!(high.0[0] > low.0[0], "front load {} vs {}", high.0[0], low.0[0]);
    assert!(high.2 < low.2, "high-lambda variance {} vs {}", high.2, low.2);
    assert!(high.1 > low.1, "faster trading raises expected cost");
    // Holdings monotonically decrease to zero.
    let holdings = optimal_holdings(1000.0, 10, 0.02, 0.1, 1.0);
    assert_eq!(holdings.len(), 11);
    assert_eq!(holdings[0], 1000.0);
    assert_eq!(*holdings.last().unwrap(), 0.0);
    for w in holdings.windows(2) { assert!(w[1] < w[0]); }
}

#[test]
fn frontier_points_trace_cost_variance_tradeoff() {
    let frontier = efficient_frontier(500.0, 8, 0.03, 0.2, 0.02, &[0.0, 0.5, 2.0, 8.0]);
    assert_eq!(frontier.len(), 4);
    for w in frontier.windows(2) {
        assert!(w[1].1 >= w[0].1 - 1e-9, "cost should not decrease with lambda");
        assert!(w[1].2 <= w[0].2 + 1e-9, "variance should not increase with lambda");
    }
    assert!(frontier.iter().all(|(_, c, v)| *c > 0.0 && *v >= 0.0));
}
