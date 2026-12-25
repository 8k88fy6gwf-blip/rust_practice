//! LC-07: Dynamic Programming Pattern Solver (1D, 2D & Knapsack).

pub fn knapsack_01(weights: &[usize], values: &[u64], capacity: usize) -> u64 {
    assert_eq!(weights.len(), values.len());
    let mut dp = vec![0u64; capacity + 1];
    for (&w, &v) in weights.iter().zip(values.iter()) {
        if w > capacity {
            continue;
        }
        for c in (w..=capacity).rev() {
            dp[c] = dp[c].max(dp[c - w] + v);
        }
    }
    dp[capacity]
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    let mut xs: Vec<char> = a.chars().collect();
    let mut ys: Vec<char> = b.chars().collect();
    if ys.len() > xs.len() {
        std::mem::swap(&mut xs, &mut ys);
    }
    let m = ys.len();
    let mut prev: Vec<usize> = (0..=m).collect();
    let mut cur = vec![0usize; m + 1];
    for (i, &xc) in xs.iter().enumerate() {
        cur[0] = i + 1;
        for (j, &yc) in ys.iter().enumerate() {
            let cost = usize::from(xc != yc);
            cur[j + 1] = (prev[j + 1] + 1)
                .min(cur[j] + 1)
                .min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[m]
}

pub fn lis_length(nums: &[i64]) -> usize {
    let mut tails: Vec<i64> = Vec::new();
    for &x in nums {
        let pos = tails.partition_point(|&t| t < x);
        if pos == tails.len() {
            tails.push(x);
        } else {
            tails[pos] = x;
        }
    }
    tails.len()
}

pub fn coin_change_min(coins: &[usize], amount: usize) -> Option<usize> {
    let inf = amount + 1;
    let mut dp = vec![inf; amount + 1];
    dp[0] = 0;
    for &coin in coins {
        if coin == 0 || coin > amount {
            continue;
        }
        for a in coin..=amount {
            dp[a] = dp[a].min(dp[a - coin] + 1);
        }
    }
    (dp[amount] != inf).then_some(dp[amount])
}
