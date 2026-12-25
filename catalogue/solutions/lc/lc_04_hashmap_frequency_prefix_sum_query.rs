//! LC-04: HashMap Frequency & Prefix-Sum Query Engine.

use std::collections::{HashMap, HashSet};

pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut map: HashMap<Vec<char>, Vec<String>> = HashMap::new();
    for &w in words {
        let mut key: Vec<char> = w.chars().collect();
        key.sort_unstable();
        map.entry(key).or_default().push(w.to_string());
    }
    let mut groups: Vec<Vec<String>> = map
        .into_values()
        .map(|mut g| {
            g.sort_unstable();
            g
        })
        .collect();
    groups.sort_unstable();
    groups
}

pub fn subarray_sum_equals_k(nums: &[i64], k: i64) -> usize {
    let mut seen: HashMap<i64, usize> = HashMap::new();
    seen.insert(0, 1);
    let mut prefix = 0i64;
    let mut count = 0usize;
    for &x in nums {
        prefix += x;
        if let Some(&freq) = seen.get(&(prefix - k)) {
            count += freq;
        }
        *seen.entry(prefix).or_insert(0) += 1;
    }
    count
}

pub fn longest_consecutive_sequence(nums: &[i64]) -> usize {
    let set: HashSet<i64> = nums.iter().copied().collect();
    let mut best = 0usize;
    for &x in &set {
        if x.checked_sub(1).is_none_or(|prev| !set.contains(&prev)) {
            let mut cur = x;
            let mut len = 1usize;
            while let Some(next) = cur.checked_add(1) {
                if set.contains(&next) {
                    cur = next;
                    len += 1;
                } else {
                    break;
                }
            }
            best = best.max(len);
        }
    }
    best
}

pub struct NumMatrix2D {
    prefix: Vec<Vec<i64>>,
}

impl NumMatrix2D {
    pub fn new(matrix: &[Vec<i64>]) -> Self {
        let rows = matrix.len();
        let cols = matrix.first().map_or(0, Vec::len);
        let mut prefix = vec![vec![0i64; cols + 1]; rows + 1];
        for r in 0..rows {
            for c in 0..cols {
                prefix[r + 1][c + 1] =
                    matrix[r][c] + prefix[r][c + 1] + prefix[r + 1][c] - prefix[r][c];
            }
        }
        Self { prefix }
    }

    pub fn sum_region(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> i64 {
        self.prefix[r2 + 1][c2 + 1] - self.prefix[r1][c2 + 1] - self.prefix[r2 + 1][c1]
            + self.prefix[r1][c1]
    }
}
