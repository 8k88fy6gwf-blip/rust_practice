//! Almgren-Chriss optimal liquidation with temporary/permanent market impact,
//! risk-aversion frontier, expected cost and execution variance.

pub fn kappa(sigma: f64, eta: f64, lambda: f64) -> f64 {
    if lambda <= 0.0 || sigma <= 0.0 || eta <= 0.0 { 0.0 } else { (lambda * sigma * sigma / eta).sqrt() }
}

/// Optimal holdings trajectory X_0..X_n for a sell order over normalized T=1.
pub fn optimal_holdings(total: f64, periods: usize, sigma: f64, eta: f64, lambda: f64) -> Vec<f64> {
    assert!(periods >= 1 && eta > 0.0);
    let k = kappa(sigma, eta, lambda);
    let mut x = Vec::with_capacity(periods + 1);
    if k < 1e-5 {
        for j in 0..=periods { x.push(total * (1.0 - j as f64 / periods as f64)); }
    } else {
        let denom = (k).sinh();
        for j in 0..=periods {
            let t = j as f64 / periods as f64;
            let val = total * (k * (1.0 - t)).sinh() / denom;
            x.push(if j == periods { 0.0 } else { val });
        }
    }
    x
}

pub fn optimal_trades(total: f64, periods: usize, sigma: f64, eta: f64, lambda: f64) -> Vec<f64> {
    let x = optimal_holdings(total, periods, sigma, eta, lambda);
    (0..periods).map(|j| x[j] - x[j + 1]).collect()
}

pub fn expected_cost_variance(trades: &[f64], sigma: f64, eta: f64, gamma: f64) -> (f64, f64) {
    assert!(!trades.is_empty());
    let n = trades.len();
    let tau = 1.0 / n as f64;
    let total: f64 = trades.iter().sum();
    let temporary = eta * trades.iter().map(|t| t * t).sum::<f64>() / tau;
    let permanent = 0.5 * gamma * total * total;
    let cost = permanent + temporary;
    let mut remaining = total;
    let mut variance = 0.0;
    for (i, &trade) in trades.iter().enumerate() {
        remaining -= trade;
        if i + 1 < n { variance += remaining * remaining; }
    }
    variance *= sigma * sigma * tau;
    (cost, variance)
}

pub fn optimal_execution(
    total: f64, periods: usize, sigma: f64, eta: f64, gamma: f64, lambda: f64,
) -> (Vec<f64>, f64, f64) {
    let trades = optimal_trades(total, periods, sigma, eta, lambda);
    let (cost, var) = expected_cost_variance(&trades, sigma, eta, gamma);
    (trades, cost, var)
}

/// Returns (lambda, expected_cost, variance) points for risk-aversion levels.
pub fn efficient_frontier(
    total: f64, periods: usize, sigma: f64, eta: f64, gamma: f64, lambdas: &[f64],
) -> Vec<(f64, f64, f64)> {
    lambdas.iter().map(|&lam| {
        let (_, c, v) = optimal_execution(total, periods, sigma, eta, gamma, lam);
        (lam, c, v)
    }).collect()
}
