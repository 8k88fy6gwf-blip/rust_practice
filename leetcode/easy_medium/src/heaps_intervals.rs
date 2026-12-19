//! Heaps, greedy intervals, scheduling.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
    let mut meetings = intervals;
    meetings.sort_unstable_by_key(|m| m[0]);
    let mut ends: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    let mut best = 0;
    for m in meetings {
        while let Some(&Reverse(end)) = ends.peek() {
            if end <= m[0] {
                ends.pop();
            } else {
                break;
            }
        }
        ends.push(Reverse(m[1]));
        best = best.max(ends.len() as i32);
    }
    best
}

pub fn k_smallest_pairs(nums1: Vec<i32>, nums2: Vec<i32>, k: i32) -> Vec<Vec<i32>> {
    let mut heap = BinaryHeap::new();
    for (i, &x) in nums1.iter().enumerate().take(k as usize) {
        heap.push(Reverse((x + nums2[0], i, 0usize)));
    }
    let mut out = Vec::new();
    while out.len() < k as usize {
        let Some(Reverse((sum, i, j))) = heap.pop() else {
            break;
        };
        out.push(vec![nums1[i], nums2[j]]);
        if j + 1 < nums2.len() {
            heap.push(Reverse((nums1[i] + nums2[j + 1], i, j + 1)));
        }
        let _ = sum;
    }
    out
}

pub fn kth_smallest_matrix(matrix: Vec<Vec<i32>>, k: i32) -> i32 {
    let n = matrix.len();
    let (mut lo, mut hi) = (matrix[0][0], matrix[n - 1][n - 1]);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let mut count = 0;
        for row in &matrix {
            count += row.partition_point(|&x| x <= mid) as i32;
        }
        if count >= k {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

pub fn erase_overlap_intervals(mut intervals: Vec<Vec<i32>>) -> i32 {
    if intervals.is_empty() {
        return 0;
    }
    intervals.sort_unstable_by_key(|v| v[1]);
    let mut removed = 0;
    let mut end = intervals[0][1];
    for v in &intervals[1..] {
        if v[0] < end {
            removed += 1;
        } else {
            end = v[1];
        }
    }
    removed
}

pub fn find_min_arrow_shots(mut points: Vec<Vec<i32>>) -> i32 {
    if points.is_empty() {
        return 0;
    }
    points.sort_unstable_by_key(|p| p[1]);
    let mut arrows = 1;
    let mut end = points[0][1];
    for p in &points[1..] {
        if p[0] > end {
            arrows += 1;
            end = p[1];
        }
    }
    arrows
}

pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
    let mut counts = HashMap::new();
    for t in tasks {
        *counts.entry(t).or_insert(0i32) += 1;
    }
    let mut heap: BinaryHeap<i32> = counts.into_values().collect();
    let mut cooldown: VecDeque<(i32, i32)> = VecDeque::new();
    let mut time = 0;
    while !heap.is_empty() || !cooldown.is_empty() {
        time += 1;
        if let Some(c) = heap.pop() {
            if c > 1 {
                cooldown.push_back((c - 1, time + n));
            }
        }
        if let Some(&(c, ready)) = cooldown.front() {
            if ready == time {
                cooldown.pop_front();
                heap.push(c);
            }
        }
    }
    time
}

pub fn reorganize_string(s: String) -> String {
    let mut counts = HashMap::new();
    for b in s.bytes() {
        *counts.entry(b).or_insert(0i32) += 1;
    }
    let mut heap: BinaryHeap<(i32, u8)> = counts.into_iter().map(|(b, c)| (c, b)).collect();
    let mut out = Vec::with_capacity(s.len());
    let mut prev: Option<(i32, u8)> = None;
    while let Some((cnt, b)) = heap.pop() {
        out.push(b);
        if let Some((pc, pb)) = prev.take() {
            heap.push((pc, pb));
        }
        if cnt > 1 {
            prev = Some((cnt - 1, b));
        }
    }
    if out.len() != s.len() {
        String::new()
    } else {
        String::from_utf8(out).unwrap()
    }
}

pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
    let mut heap: BinaryHeap<i32> = stones.into_iter().collect();
    while heap.len() > 1 {
        let a = heap.pop().unwrap();
        let b = heap.pop().unwrap();
        if a != b {
            heap.push(a - b);
        }
    }
    heap.pop().unwrap_or(0)
}

pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
    let mut v = nums;
    v.sort_unstable_by(|a, b| b.cmp(a));
    v[k as usize - 1]
}

pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
    let mut counts = HashMap::new();
    for x in nums {
        *counts.entry(x).or_insert(0) += 1;
    }
    let mut pairs: Vec<(i32, i32)> = counts.into_iter().map(|(v, c)| (c, v)).collect();
    pairs.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    pairs.into_iter().take(k as usize).map(|(_, v)| v).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heaps_and_intervals() {
        assert_eq!(
            min_meeting_rooms(vec![vec![0, 30], vec![5, 10], vec![15, 20]]),
            2
        );
        assert_eq!(
            k_smallest_pairs(vec![1, 7, 11], vec![2, 4, 6], 3),
            vec![vec![1, 2], vec![1, 4], vec![1, 6]]
        );
        let m = vec![vec![1, 5, 9], vec![10, 11, 13], vec![12, 13, 15]];
        assert_eq!(kth_smallest_matrix(m, 8), 13);
        assert_eq!(
            erase_overlap_intervals(vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![1, 3]]),
            1
        );
        assert_eq!(
            find_min_arrow_shots(vec![vec![10, 16], vec![2, 8], vec![1, 6], vec![7, 12]]),
            2
        );
        assert_eq!(least_interval(vec!['A', 'A', 'A', 'B', 'B', 'B'], 2), 8);
        let r = reorganize_string("aab".into());
        assert!(r == "aba" || r == "bab" || r == "aba");
        assert_eq!(reorganize_string("aaab".into()), "");
        assert_eq!(last_stone_weight(vec![2, 7, 4, 1, 8, 1]), 1);
        assert_eq!(find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
        assert_eq!(top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2), vec![1, 2]);
    }
}
