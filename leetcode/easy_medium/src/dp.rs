//! Dynamic programming ladder problems.

pub fn unique_paths(m: i32, n: i32) -> i32 {
    let (m, n) = (m as usize, n as usize);
    let mut dp = vec![1i64; n];
    for _ in 1..m {
        for j in 1..n {
            dp[j] += dp[j - 1];
        }
    }
    dp[n - 1] as i32
}

pub fn unique_paths_with_obstacles(obstacle_grid: Vec<Vec<i32>>) -> i32 {
    let n = obstacle_grid[0].len();
    let mut dp = vec![0i64; n];
    dp[0] = 1;
    for row in &obstacle_grid {
        for j in 0..n {
            if row[j] == 1 {
                dp[j] = 0;
            } else if j > 0 {
                dp[j] += dp[j - 1];
            }
        }
    }
    dp[n - 1] as i32
}

pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
    let n = grid[0].len();
    let mut dp = vec![i32::MAX; n];
    dp[0] = 0;
    for row in &grid {
        for j in 0..n {
            if j == 0 {
                dp[j] += row[j];
            } else {
                dp[j] = dp[j].min(dp[j - 1]) + row[j];
            }
        }
    }
    dp[n - 1]
}

pub fn climb_stairs(n: i32) -> i32 {
    let (mut a, mut b) = (1, 1);
    for _ in 0..n {
        let c = a + b;
        a = b;
        b = c;
    }
    a
}

pub fn num_decodings(s: String) -> i32 {
    let b = s.as_bytes();
    let n = b.len();
    let (mut prev2, mut prev1) = (1i32, if n > 0 && b[0] != b'0' { 1 } else { 0 });
    for i in 1..n {
        let mut cur = 0;
        if b[i] != b'0' {
            cur += prev1;
        }
        let two = (b[i - 1] - b'0') * 10 + (b[i] - b'0');
        if (10..=26).contains(&two) {
            cur += prev2;
        }
        prev2 = prev1;
        prev1 = cur;
    }
    prev1
}

pub fn is_interleave(s1: String, s2: String, s3: String) -> bool {
    let (a, b, c) = (s1.as_bytes(), s2.as_bytes(), s3.as_bytes());
    if a.len() + b.len() != c.len() {
        return false;
    }
    let mut dp = vec![vec![false; b.len() + 1]; a.len() + 1];
    dp[0][0] = true;
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            if i > 0 && dp[i - 1][j] && a[i - 1] == c[i + j - 1] {
                dp[i][j] = true;
            }
            if j > 0 && dp[i][j - 1] && b[j - 1] == c[i + j - 1] {
                dp[i][j] = true;
            }
        }
    }
    dp[a.len()][b.len()]
}

pub fn num_distinct(s: String, t: String) -> i32 {
    let (s, t) = (s.as_bytes(), t.as_bytes());
    let mut dp = vec![0i64; t.len() + 1];
    dp[0] = 1;
    for &c in s {
        for j in (1..=t.len()).rev() {
            if c == t[j - 1] {
                dp[j] += dp[j - 1];
            }
        }
    }
    dp[t.len()] as i32
}

pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
    let words: std::collections::HashSet<&str> = word_dict.iter().map(String::as_str).collect();
    let n = s.len();
    let mut dp = vec![false; n + 1];
    dp[0] = true;
    for i in 1..=n {
        for j in 0..i {
            if dp[j] && words.contains(&s[j..i]) {
                dp[i] = true;
                break;
            }
        }
    }
    dp[n]
}

pub fn rob(nums: Vec<i32>) -> i32 {
    let (mut prev, mut cur) = (0, 0);
    for x in nums {
        let next = cur.max(prev + x);
        prev = cur;
        cur = next;
    }
    cur
}

pub fn rob_ii(nums: Vec<i32>) -> i32 {
    if nums.len() == 1 {
        return nums[0];
    }
    fn helper(s: &[i32]) -> i32 {
        let (mut prev, mut cur) = (0, 0);
        for &x in s {
            let next = cur.max(prev + x);
            prev = cur;
            cur = next;
        }
        cur
    }
    helper(&nums[..nums.len() - 1]).max(helper(&nums[1..]))
}

pub fn maximal_square(matrix: Vec<Vec<char>>) -> i32 {
    let (rows, cols) = (
        matrix.len(),
        if matrix.is_empty() {
            0
        } else {
            matrix[0].len()
        },
    );
    let mut dp = vec![0i32; cols + 1];
    let mut best = 0;
    for r in 0..rows {
        let mut diag = 0;
        for c in 0..cols {
            let temp = dp[c + 1];
            if matrix[r][c] == '1' {
                dp[c + 1] = 1 + dp[c].min(dp[c + 1]).min(diag);
                best = best.max(dp[c + 1]);
            } else {
                dp[c + 1] = 0;
            }
            diag = temp;
        }
    }
    best * best
}

pub fn num_squares(n: i32) -> i32 {
    let n = n as usize;
    let mut dp = vec![i32::MAX; n + 1];
    dp[0] = 0;
    for i in 1..=n {
        let mut k = 1;
        while k * k <= i {
            dp[i] = dp[i].min(dp[i - k * k] + 1);
            k += 1;
        }
    }
    dp[n]
}

pub fn length_of_lis(nums: Vec<i32>) -> i32 {
    let mut tails: Vec<i32> = Vec::new();
    for x in nums {
        let pos = tails.partition_point(|&v| v < x);
        if pos == tails.len() {
            tails.push(x);
        } else {
            tails[pos] = x;
        }
    }
    tails.len() as i32
}

pub fn max_profit_cooldown(prices: Vec<i32>) -> i32 {
    let (mut hold, mut sold, mut rest) = (i32::MIN / 2, 0, 0);
    for p in prices {
        let prev_sold = sold;
        sold = hold + p;
        hold = hold.max(rest - p);
        rest = rest.max(prev_sold);
    }
    sold.max(rest)
}

pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
    let amount = amount as usize;
    let mut dp = vec![i32::MAX / 2; amount + 1];
    dp[0] = 0;
    for a in 1..=amount {
        for &c in &coins {
            if c as usize <= a {
                dp[a] = dp[a].min(dp[a - c as usize] + 1);
            }
        }
    }
    if dp[amount] >= i32::MAX / 2 {
        -1
    } else {
        dp[amount]
    }
}

pub fn combination_sum4(nums: Vec<i32>, target: i32) -> i32 {
    let target = target as usize;
    let mut dp = vec![0i64; target + 1];
    dp[0] = 1;
    for t in 1..=target {
        for &x in &nums {
            if x as usize <= t {
                dp[t] += dp[t - x as usize];
            }
        }
    }
    dp[target] as i32
}

pub fn can_partition(nums: Vec<i32>) -> bool {
    let sum: i32 = nums.iter().sum();
    if sum % 2 != 0 {
        return false;
    }
    let target = (sum / 2) as usize;
    let mut dp = vec![false; target + 1];
    dp[0] = true;
    for &x in &nums {
        let x = x as usize;
        if x > target {
            continue;
        }
        for s in (x..=target).rev() {
            if dp[s - x] {
                dp[s] = true;
            }
        }
    }
    dp[target]
}

pub fn find_max_form(strs: Vec<String>, m: i32, n: i32) -> i32 {
    let (m, n) = (m as usize, n as usize);
    let mut dp = vec![vec![0i32; n + 1]; m + 1];
    for s in strs {
        let zeros = s.bytes().filter(|&b| b == b'0').count();
        let ones = s.len() - zeros;
        if zeros > m || ones > n {
            continue;
        }
        for i in (zeros..=m).rev() {
            for j in (ones..=n).rev() {
                dp[i][j] = dp[i][j].max(dp[i - zeros][j - ones] + 1);
            }
        }
    }
    dp[m][n]
}

pub fn find_target_sum_ways(nums: Vec<i32>, target: i32) -> i32 {
    let sum: i32 = nums.iter().sum();
    if sum < target.abs() || (sum + target) % 2 != 0 {
        return 0;
    }
    let need = ((sum + target) / 2) as usize;
    let mut dp = vec![0i32; need + 1];
    dp[0] = 1;
    for x in nums {
        let x = x as usize;
        for s in (x..=need).rev() {
            dp[s] += dp[s - x];
        }
    }
    dp[need]
}

pub fn longest_palindromic_subseq(s: String) -> i32 {
    let b = s.as_bytes();
    let n = b.len();
    let mut dp = vec![vec![0i32; n]; n];
    for i in (0..n).rev() {
        dp[i][i] = 1;
        for j in i + 1..n {
            dp[i][j] = if b[i] == b[j] {
                dp[i + 1][j - 1] + 2
            } else {
                dp[i + 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[0][n - 1]
}

pub fn change(amount: i32, coins: Vec<i32>) -> i32 {
    let amount = amount as usize;
    let mut dp = vec![0i64; amount + 1];
    dp[0] = 1;
    for c in coins {
        let c = c as usize;
        for a in c..=amount {
            dp[a] += dp[a - c];
        }
    }
    dp[amount] as i32
}

pub fn count_substrings(s: String) -> i32 {
    let b = s.as_bytes();
    let n = b.len();
    let mut count = 0;
    for center in 0..n {
        for (mut l, mut r) in [
            (center as i32, center as i32),
            (center as i32, center as i32 + 1),
        ] {
            while l >= 0 && r < n as i32 && b[l as usize] == b[r as usize] {
                count += 1;
                l -= 1;
                r += 1;
            }
        }
    }
    count
}

pub fn max_profit_fee(prices: Vec<i32>, fee: i32) -> i32 {
    let (mut cash, mut hold) = (0i32, i32::MIN / 2);
    for p in prices {
        hold = hold.max(cash - p);
        cash = cash.max(hold + p - fee);
    }
    cash
}

pub fn min_cost_climbing_stairs(cost: Vec<i32>) -> i32 {
    let (mut a, mut b) = (0, 0);
    for c in cost {
        let next = a.min(b) + c;
        a = b;
        b = next;
    }
    a.min(b)
}

pub fn longest_common_subsequence(text1: String, text2: String) -> i32 {
    let (a, b) = (text1.as_bytes(), text2.as_bytes());
    let mut dp = vec![vec![0i32; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dp_basics() {
        assert_eq!(unique_paths(3, 7), 28);
        assert_eq!(
            unique_paths_with_obstacles(vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]]),
            2
        );
        assert_eq!(
            min_path_sum(vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]]),
            7
        );
        assert_eq!(climb_stairs(3), 3);
        assert_eq!(num_decodings("226".into()), 3);
        assert!(is_interleave(
            "aabcc".into(),
            "dbbca".into(),
            "aadbbcbcac".into()
        ));
        assert_eq!(num_distinct("rabbbit".into(), "rabbit".into()), 3);
        assert!(word_break(
            "leetcode".into(),
            vec!["leet".into(), "code".into()]
        ));
        assert_eq!(rob(vec![2, 7, 9, 3, 1]), 12);
        assert_eq!(rob_ii(vec![2, 3, 2]), 3);
        assert_eq!(
            maximal_square(vec![
                vec!['1', '0', '1', '0', '0'],
                vec!['1', '0', '1', '1', '1'],
                vec!['1', '1', '1', '1', '1'],
                vec!['1', '0', '0', '1', '0']
            ]),
            4
        );
        assert_eq!(num_squares(12), 3);
        assert_eq!(length_of_lis(vec![10, 9, 2, 5, 3, 7, 101, 18]), 4);
        assert_eq!(max_profit_cooldown(vec![1, 2, 3, 0, 2]), 3);
        assert_eq!(coin_change(vec![1, 2, 5], 11), 3);
        assert_eq!(combination_sum4(vec![1, 2, 3], 4), 7);
        assert!(can_partition(vec![1, 5, 11, 5]));
        assert_eq!(
            find_max_form(
                vec![
                    "10".into(),
                    "0001".into(),
                    "111001".into(),
                    "1".into(),
                    "0".into()
                ],
                5,
                3
            ),
            4
        );
        assert_eq!(find_target_sum_ways(vec![1, 1, 1, 1, 1], 3), 5);
        assert_eq!(longest_palindromic_subseq("bbbab".into()), 4);
        assert_eq!(change(5, vec![1, 2, 5]), 4);
        assert_eq!(count_substrings("aaa".into()), 6);
        assert_eq!(max_profit_fee(vec![1, 3, 2, 8, 4, 9], 2), 8);
        assert_eq!(min_cost_climbing_stairs(vec![10, 15, 20]), 15);
        assert_eq!(longest_common_subsequence("abcde".into(), "ace".into()), 3);
    }
}
