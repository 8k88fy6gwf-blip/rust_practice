//! LC-02: Stack & Monotonic Queue Pattern Library.

use std::collections::VecDeque;

pub fn is_balanced_brackets(s: &str) -> bool {
    let mut stack: Vec<char> = Vec::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '(' | '[' | '{' => stack.push(ch),
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }
            }
            _ => return false,
        }
    }
    stack.is_empty()
}

pub fn next_greater_elements(nums: &[i64]) -> Vec<Option<i64>> {
    let mut ans = vec![None; nums.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, &val) in nums.iter().enumerate() {
        while let Some(&top) = stack.last() {
            if nums[top] < val {
                ans[top] = Some(val);
                stack.pop();
            } else {
                break;
            }
        }
        stack.push(i);
    }
    ans
}

pub fn largest_rectangle_histogram(heights: &[u64]) -> u64 {
    let mut stack: Vec<usize> = Vec::new();
    let mut best = 0u64;
    for i in 0..=heights.len() {
        let cur = if i == heights.len() { 0 } else { heights[i] };
        while let Some(&top) = stack.last() {
            if heights[top] > cur {
                stack.pop();
                let width = match stack.last() {
                    Some(&prev) => (i - prev - 1) as u64,
                    None => i as u64,
                };
                best = best.max(heights[top] * width);
            } else {
                break;
            }
        }
        stack.push(i);
    }
    best
}

pub fn sliding_window_max(nums: &[i64], k: usize) -> Vec<i64> {
    if k == 0 || k > nums.len() {
        return Vec::new();
    }
    let mut dq: VecDeque<usize> = VecDeque::with_capacity(k);
    let mut out = Vec::with_capacity(nums.len() - k + 1);
    for (i, &val) in nums.iter().enumerate() {
        while let Some(&front) = dq.front() {
            if front + k <= i {
                dq.pop_front();
            } else {
                break;
            }
        }
        while let Some(&back) = dq.back() {
            if nums[back] <= val {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(i);
        if i + 1 >= k {
            out.push(nums[*dq.front().unwrap()]);
        }
    }
    out
}
