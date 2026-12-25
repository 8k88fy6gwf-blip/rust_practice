//! LC-01: Two-Pointer & Sliding-Window Pattern Toolkit.

use std::cmp::Ordering;
use std::collections::HashMap;

pub fn two_sum_sorted(nums: &[i64], target: i64) -> Option<(usize, usize)> {
    if nums.len() < 2 {
        return None;
    }
    let (mut left, mut right) = (0usize, nums.len() - 1);
    while left < right {
        match (nums[left] as i128 + nums[right] as i128).cmp(&(target as i128)) {
            Ordering::Equal => return Some((left, right)),
            Ordering::Less => left += 1,
            Ordering::Greater => right -= 1,
        }
    }
    None
}

pub fn longest_unique_substring(s: &str) -> usize {
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let mut start = 0usize;
    let mut best = 0usize;
    for (idx, ch) in s.chars().enumerate() {
        if let Some(&prev) = last_seen.get(&ch) {
            if prev >= start {
                start = prev + 1;
            }
        }
        last_seen.insert(ch, idx);
        best = best.max(idx - start + 1);
    }
    best
}

pub fn min_window_substring<'a>(s: &'a str, t: &str) -> Option<&'a str> {
    if t.is_empty() {
        return Some("");
    }
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    if chars.is_empty() {
        return None;
    }

    let mut need: HashMap<char, usize> = HashMap::new();
    for ch in t.chars() {
        *need.entry(ch).or_insert(0) += 1;
    }
    let required = need.len();
    let mut have: HashMap<char, usize> = HashMap::new();
    let mut formed = 0usize;

    let mut left = 0usize;
    let mut best: Option<(usize, usize)> = None; // (byte_start, byte_end)

    for &(end_pos, ch) in &chars {
        if let Some(&needed) = need.get(&ch) {
            let count = have.entry(ch).or_insert(0);
            *count += 1;
            if *count == needed {
                formed += 1;
            }
        }
        while formed == required {
            let start_pos = chars[left].0;
            let byte_end = end_pos + ch.len_utf8();
            if best.map_or(true, |(bs, be)| byte_end - start_pos < be - bs) {
                best = Some((start_pos, byte_end));
            }
            let lch = chars[left].1;
            if let Some(&needed) = need.get(&lch) {
                let count = have.get_mut(&lch).unwrap();
                *count -= 1;
                if *count < needed {
                    formed -= 1;
                }
            }
            left += 1;
        }
    }

    best.map(|(bs, be)| &s[bs..be])
}

pub fn dedup_sorted_in_place(nums: &mut [i64]) -> usize {
    if nums.is_empty() {
        return 0;
    }
    let mut write = 1usize;
    for read in 1..nums.len() {
        if nums[read] != nums[write - 1] {
            nums[write] = nums[read];
            write += 1;
        }
    }
    write
}
