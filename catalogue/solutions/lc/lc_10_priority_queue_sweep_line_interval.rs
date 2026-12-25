//! LC-10: Priority Queue, Sweep-Line & Interval Scheduler.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn merge_k_sorted(lists: &[Vec<i64>]) -> Vec<i64> {
    let total: usize = lists.iter().map(Vec::len).sum();
    let mut heap: BinaryHeap<Reverse<(i64, usize, usize)>> = BinaryHeap::with_capacity(lists.len());
    for (li, list) in lists.iter().enumerate() {
        if let Some(&first) = list.first() {
            heap.push(Reverse((first, li, 0)));
        }
    }
    let mut out = Vec::with_capacity(total);
    while let Some(Reverse((val, li, idx))) = heap.pop() {
        out.push(val);
        let next_idx = idx + 1;
        if let Some(&next_val) = lists[li].get(next_idx) {
            heap.push(Reverse((next_val, li, next_idx)));
        }
    }
    out
}

pub fn min_meeting_rooms(intervals: &[(i64, i64)]) -> usize {
    if intervals.is_empty() {
        return 0;
    }
    let mut sorted = intervals.to_vec();
    sorted.sort_unstable_by_key(|&(s, _)| s);
    let mut end_heap: BinaryHeap<Reverse<i64>> = BinaryHeap::new();
    let mut max_rooms = 0usize;
    for (start, end) in sorted {
        while let Some(&Reverse(earliest_end)) = end_heap.peek() {
            if earliest_end <= start {
                end_heap.pop();
            } else {
                break;
            }
        }
        end_heap.push(Reverse(end));
        max_rooms = max_rooms.max(end_heap.len());
    }
    max_rooms
}

pub fn merge_intervals(intervals: &[(i64, i64)]) -> Vec<(i64, i64)> {
    if intervals.is_empty() {
        return Vec::new();
    }
    let mut sorted = intervals.to_vec();
    sorted.sort_unstable_by_key(|&(s, e)| (s, e));
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(sorted.len());
    let (mut cur_s, mut cur_e) = sorted[0];
    for &(s, e) in &sorted[1..] {
        if s <= cur_e {
            cur_e = cur_e.max(e);
        } else {
            merged.push((cur_s, cur_e));
            cur_s = s;
            cur_e = e;
        }
    }
    merged.push((cur_s, cur_e));
    merged
}

pub fn least_interval_cooldown(tasks: &[u8], cooldown: usize) -> usize {
    if tasks.is_empty() {
        return 0;
    }
    let mut counts: HashMap<u8, usize> = HashMap::new();
    let mut max_freq = 0usize;
    for &t in tasks {
        let c = counts.entry(t).or_insert(0);
        *c += 1;
        max_freq = max_freq.max(*c);
    }
    let num_max = counts.values().filter(|&&c| c == max_freq).count();
    let frame_len = (max_freq - 1) * (cooldown + 1) + num_max;
    tasks.len().max(frame_len)
}
