//! Backtracking, bit manipulation, and math ladder problems.

use std::collections::HashMap;

pub fn letter_combinations(digits: String) -> Vec<String> {
    if digits.is_empty() {
        return Vec::new();
    }
    const MAP: [&str; 8] = ["abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz"];
    let mut out = vec![String::new()];
    for b in digits.bytes() {
        let letters = MAP[(b - b'2') as usize];
        let mut next = Vec::new();
        for prefix in &out {
            for ch in letters.chars() {
                let mut s = prefix.clone();
                s.push(ch);
                next.push(s);
            }
        }
        out = next;
    }
    out
}

pub fn generate_parenthesis(n: i32) -> Vec<String> {
    fn go(open: i32, close: i32, n: i32, cur: &mut String, out: &mut Vec<String>) {
        if cur.len() == 2 * n as usize {
            out.push(cur.clone());
            return;
        }
        if open < n {
            cur.push('(');
            go(open + 1, close, n, cur, out);
            cur.pop();
        }
        if close < open {
            cur.push(')');
            go(open, close + 1, n, cur, out);
            cur.pop();
        }
    }
    let mut out = Vec::new();
    go(0, 0, n, &mut String::new(), &mut out);
    out
}

pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
    fn go(c: &[i32], start: usize, rem: i32, cur: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        if rem == 0 {
            out.push(cur.clone());
            return;
        }
        for i in start..c.len() {
            if c[i] <= rem {
                cur.push(c[i]);
                go(c, i, rem - c[i], cur, out);
                cur.pop();
            }
        }
    }
    let mut c = candidates;
    c.sort_unstable();
    let mut out = Vec::new();
    go(&c, 0, target, &mut Vec::new(), &mut out);
    out
}

pub fn combination_sum2(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
    fn go(c: &[i32], start: usize, rem: i32, cur: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        if rem == 0 {
            out.push(cur.clone());
            return;
        }
        for i in start..c.len() {
            if i > start && c[i] == c[i - 1] {
                continue;
            }
            if c[i] > rem {
                break;
            }
            cur.push(c[i]);
            go(c, i + 1, rem - c[i], cur, out);
            cur.pop();
        }
    }
    let mut c = candidates;
    c.sort_unstable();
    let mut out = Vec::new();
    go(&c, 0, target, &mut Vec::new(), &mut out);
    out
}

pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
    fn go(used: &mut [bool], nums: &[i32], cur: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        if cur.len() == nums.len() {
            out.push(cur.clone());
            return;
        }
        for i in 0..nums.len() {
            if !used[i] {
                used[i] = true;
                cur.push(nums[i]);
                go(used, nums, cur, out);
                cur.pop();
                used[i] = false;
            }
        }
    }
    let mut out = Vec::new();
    let mut used = vec![false; nums.len()];
    go(&mut used, &nums, &mut Vec::new(), &mut out);
    out
}

pub fn permute_unique(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut nums = nums;
    nums.sort_unstable();
    fn go(nums: &[i32], used: &mut [bool], cur: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        if cur.len() == nums.len() {
            out.push(cur.clone());
            return;
        }
        for i in 0..nums.len() {
            if used[i] || (i > 0 && nums[i] == nums[i - 1] && !used[i - 1]) {
                continue;
            }
            used[i] = true;
            cur.push(nums[i]);
            go(nums, used, cur, out);
            cur.pop();
            used[i] = false;
        }
    }
    let mut out = Vec::new();
    let mut used = vec![false; nums.len()];
    go(&nums, &mut used, &mut Vec::new(), &mut out);
    out
}

pub fn my_pow(x: f64, n: i32) -> f64 {
    let mut exp = n as i64;
    let mut base = if exp < 0 { 1.0 / x } else { x };
    if exp < 0 {
        exp = -exp;
    }
    let mut res = 1.0;
    while exp > 0 {
        if exp & 1 == 1 {
            res *= base;
        }
        base *= base;
        exp >>= 1;
    }
    res
}

pub fn my_sqrt(x: i32) -> i32 {
    let (mut lo, mut hi) = (0i64, x as i64);
    while lo <= hi {
        let mid = (lo + hi) / 2;
        if mid * mid == x as i64 {
            return mid as i32;
        }
        if mid * mid < x as i64 {
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    hi as i32
}

pub fn combine(n: i32, k: i32) -> Vec<Vec<i32>> {
    fn go(start: i32, n: i32, k: usize, cur: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        if cur.len() == k {
            out.push(cur.clone());
            return;
        }
        for i in start..=n {
            cur.push(i);
            go(i + 1, n, k, cur, out);
            cur.pop();
        }
    }
    let mut out = Vec::new();
    go(1, n, k as usize, &mut Vec::new(), &mut out);
    out
}

pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut out = vec![vec![]];
    for &x in &nums {
        let mut next = Vec::new();
        for s in &out {
            let mut ns = s.clone();
            ns.push(x);
            next.push(ns);
        }
        out.extend(next);
    }
    out
}

pub fn subsets_with_dup(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut nums = nums;
    nums.sort_unstable();
    let mut out: Vec<Vec<i32>> = vec![vec![]];
    let mut prev_len = 0;
    for i in 0..nums.len() {
        let start = if i > 0 && nums[i] == nums[i - 1] {
            prev_len
        } else {
            0
        };
        let cur_len = out.len();
        for j in start..cur_len {
            let mut s = out[j].clone();
            s.push(nums[i]);
            out.push(s);
        }
        prev_len = cur_len;
    }
    out
}

pub fn restore_ip_addresses(s: String) -> Vec<String> {
    fn valid(part: &str) -> bool {
        !part.is_empty()
            && part.len() <= 3
            && !(part.len() > 1 && part.starts_with('0'))
            && part.parse::<u8>().is_ok()
    }
    fn go(s: &str, start: usize, parts: &mut Vec<String>, out: &mut Vec<String>) {
        if parts.len() == 4 {
            if start == s.len() {
                out.push(parts.join("."));
            }
            return;
        }
        for len in 1..=3 {
            if start + len > s.len() {
                break;
            }
            let part = &s[start..start + len];
            if valid(part) {
                parts.push(part.to_string());
                go(s, start + len, parts, out);
                parts.pop();
            }
        }
    }
    let mut out = Vec::new();
    go(&s, 0, &mut Vec::new(), &mut out);
    out
}

pub fn partition_palindrome(s: String) -> Vec<Vec<String>> {
    fn is_pal(b: &[u8], mut l: usize, mut r: usize) -> bool {
        while l < r {
            if b[l] != b[r] {
                return false;
            }
            l += 1;
            r -= 1;
        }
        true
    }
    fn go(s: &str, b: &[u8], start: usize, cur: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
        if start == s.len() {
            out.push(cur.clone());
            return;
        }
        for end in start..s.len() {
            if is_pal(b, start, end) {
                cur.push(s[start..=end].to_string());
                go(s, b, end + 1, cur, out);
                cur.pop();
            }
        }
    }
    let mut out = Vec::new();
    go(&s, s.as_bytes(), 0, &mut Vec::new(), &mut out);
    out
}

pub fn single_number_ii(nums: Vec<i32>) -> i32 {
    let (mut ones, mut twos) = (0i32, 0i32);
    for x in nums {
        ones = (ones ^ x) & !twos;
        twos = (twos ^ x) & !ones;
    }
    ones
}

pub fn trailing_zeroes(n: i32) -> i32 {
    let mut n = n;
    let mut count = 0;
    while n > 0 {
        n /= 5;
        count += n;
    }
    count
}

pub fn reverse_bits(x: u32) -> u32 {
    x.reverse_bits()
}

pub fn hamming_weight(mut n: u32) -> i32 {
    let mut count = 0;
    while n != 0 {
        n &= n - 1;
        count += 1;
    }
    count
}

pub fn count_primes(n: i32) -> i32 {
    if n <= 2 {
        return 0;
    }
    let n = n as usize;
    let mut prime = vec![true; n];
    prime[0] = false;
    prime[1] = false;
    let mut i = 2;
    while i * i < n {
        if prime[i] {
            let mut j = i * i;
            while j < n {
                prime[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    prime.iter().filter(|&&b| b).count() as i32
}

pub fn missing_number(nums: Vec<i32>) -> i32 {
    let n = nums.len() as i32;
    let sum: i32 = nums.iter().sum();
    n * (n + 1) / 2 - sum
}

pub fn count_bits(n: i32) -> Vec<i32> {
    let mut dp = vec![0i32; n as usize + 1];
    for i in 1..=n as usize {
        dp[i] = dp[i >> 1] + (i & 1) as i32;
    }
    dp
}

pub fn get_sum(a: i32, b: i32) -> i32 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let carry = (a & b) << 1;
        a ^= b;
        b = carry;
    }
    a
}

pub fn exist(mut board: Vec<Vec<char>>, word: String) -> bool {
    fn dfs(
        board: &mut [Vec<char>],
        w: &[u8],
        r: usize,
        c: usize,
        idx: usize,
        rows: usize,
        cols: usize,
    ) -> bool {
        if idx == w.len() {
            return true;
        }
        if r >= rows || c >= cols || board[r][c] != w[idx] as char {
            return false;
        }
        let ch = board[r][c];
        board[r][c] = '#';
        let found = (r > 0 && dfs(board, w, r - 1, c, idx + 1, rows, cols))
            || (r + 1 < rows && dfs(board, w, r + 1, c, idx + 1, rows, cols))
            || (c > 0 && dfs(board, w, r, c - 1, idx + 1, rows, cols))
            || (c + 1 < cols && dfs(board, w, r, c + 1, idx + 1, rows, cols));
        board[r][c] = ch;
        found
    }
    let (rows, cols) = (
        board.len(),
        if board.is_empty() { 0 } else { board[0].len() },
    );
    let w = word.as_bytes();
    for r in 0..rows {
        for c in 0..cols {
            if dfs(&mut board, w, r, c, 0, rows, cols) {
                return true;
            }
        }
    }
    false
}

#[allow(dead_code)]
fn _unused_map() {
    let _: HashMap<i32, i32> = HashMap::new();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backtracking_and_math() {
        assert_eq!(
            letter_combinations("23".into()),
            vec!["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"]
        );
        assert_eq!(
            generate_parenthesis(3),
            vec!["((()))", "(()())", "(())()", "()(())", "()()()"]
        );
        assert_eq!(
            combination_sum(vec![2, 3, 6, 7], 7),
            vec![vec![2, 2, 3], vec![7]]
        );
        assert_eq!(
            combination_sum2(vec![10, 1, 2, 7, 6, 1, 5], 8),
            vec![vec![1, 1, 6], vec![1, 2, 5], vec![1, 7], vec![2, 6]]
        );
        assert_eq!(permute(vec![1, 2, 3]).len(), 6);
        assert_eq!(permute_unique(vec![1, 1, 2]).len(), 3);
        assert!((my_pow(2.0, 10) - 1024.0).abs() < 1e-9);
        assert_eq!(my_sqrt(8), 2);
        assert_eq!(
            combine(4, 2),
            vec![
                vec![1, 2],
                vec![1, 3],
                vec![1, 4],
                vec![2, 3],
                vec![2, 4],
                vec![3, 4]
            ]
        );
        assert_eq!(subsets(vec![1, 2, 3]).len(), 8);
        assert_eq!(subsets_with_dup(vec![1, 2, 2]).len(), 6);
        assert_eq!(
            restore_ip_addresses("25525511135".into()),
            vec!["255.255.11.135", "255.255.111.35"]
        );
        assert_eq!(
            partition_palindrome("aab".into()),
            vec![vec!["a", "a", "b"], vec!["aa", "b"]]
        );
        assert_eq!(single_number_ii(vec![2, 2, 3, 2]), 3);
        assert_eq!(trailing_zeroes(25), 6);
        assert_eq!(reverse_bits(43261596), 964176192);
        assert_eq!(hamming_weight(0b1011), 3);
        assert_eq!(count_primes(10), 4);
        assert_eq!(missing_number(vec![3, 0, 1]), 2);
        assert_eq!(count_bits(5), vec![0, 1, 1, 2, 1, 2]);
        assert_eq!(get_sum(1, 2), 3);
        let board = vec![
            vec!['A', 'B', 'C', 'E'],
            vec!['S', 'F', 'C', 'S'],
            vec!['A', 'D', 'E', 'E'],
        ];
        assert!(exist(board.clone(), "ABCCED".into()));
        assert!(exist(board.clone(), "SEE".into()));
        assert!(!exist(board, "ABCB".into()));
    }
}
