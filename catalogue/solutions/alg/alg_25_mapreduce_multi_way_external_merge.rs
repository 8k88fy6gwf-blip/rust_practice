//! ALG-25: MapReduce & Multi-Way External Merge Sort.
//!
//! Pure-`std` K-way min-heap merge (external sort core) plus deterministic
//! run splitting and merge-sort orchestration.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Internal min-heap entry ordered by `value`, breaking ties by `run_idx`.
struct HeapItem<T> {
    value: T,
    run_idx: usize,
}

impl<T: Eq> PartialEq for HeapItem<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.run_idx == other.run_idx
    }
}

impl<T: Eq> Eq for HeapItem<T> {}

impl<T: Ord> PartialOrd for HeapItem<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> Ord for HeapItem<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.value
            .cmp(&other.value)
            .then_with(|| self.run_idx.cmp(&other.run_idx))
    }
}

/// Merge `runs` (each assumed to be sorted ascending) into a single sorted `Vec<T>`
/// in `O(N log K)` time using a binary min-heap.
pub fn k_way_merge<T: Ord>(runs: Vec<Vec<T>>) -> Vec<T> {
    let total: usize = runs.iter().map(Vec::len).sum();
    let mut iters: Vec<std::vec::IntoIter<T>> = runs.into_iter().map(IntoIterator::into_iter).collect();
    let mut heap: BinaryHeap<Reverse<HeapItem<T>>> = BinaryHeap::with_capacity(iters.len());

    for (idx, it) in iters.iter_mut().enumerate() {
        if let Some(value) = it.next() {
            heap.push(Reverse(HeapItem { value, run_idx: idx }));
        }
    }

    let mut out = Vec::with_capacity(total);
    while let Some(Reverse(item)) = heap.pop() {
        let idx = item.run_idx;
        out.push(item.value);
        if let Some(next_val) = iters[idx].next() {
            heap.push(Reverse(HeapItem {
                value: next_val,
                run_idx: idx,
            }));
        }
    }
    out
}

/// External-sort simulation: split `data` into sorted runs of size at most
/// `run_size`, then merge all runs via `k_way_merge`.
pub fn external_merge_sort<T: Ord>(mut data: Vec<T>, run_size: usize) -> Vec<T> {
    let cap = run_size.max(1);
    let mut runs = Vec::new();
    while !data.is_empty() {
        let take = cap.min(data.len());
        let mut run = data.split_off(data.len() - take);
        run.sort();
        runs.push(run);
    }
    k_way_merge(runs)
}

/// Merge sorted `(key, value)` runs and aggregate values sharing the same key
/// (the combine/reduce phase of MapReduce).
pub fn merge_and_reduce<K, V, F>(runs: Vec<Vec<(K, V)>>, mut reducer: F) -> Vec<(K, V)>
where
    K: Ord,
    F: FnMut(V, V) -> V,
{
    struct KvItem<K, V> {
        key: K,
        val: V,
        run_idx: usize,
    }
    impl<K: Eq, V> PartialEq for KvItem<K, V> {
        fn eq(&self, other: &Self) -> bool {
            self.key == other.key && self.run_idx == other.run_idx
        }
    }
    impl<K: Eq, V> Eq for KvItem<K, V> {}
    impl<K: Ord, V> PartialOrd for KvItem<K, V> {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl<K: Ord, V> Ord for KvItem<K, V> {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.key
                .cmp(&other.key)
                .then_with(|| self.run_idx.cmp(&other.run_idx))
        }
    }

    let mut iters: Vec<std::vec::IntoIter<(K, V)>> =
        runs.into_iter().map(IntoIterator::into_iter).collect();
    let mut heap: BinaryHeap<Reverse<KvItem<K, V>>> = BinaryHeap::with_capacity(iters.len());
    for (idx, it) in iters.iter_mut().enumerate() {
        if let Some((key, val)) = it.next() {
            heap.push(Reverse(KvItem {
                key,
                val,
                run_idx: idx,
            }));
        }
    }

    let mut out: Vec<(K, V)> = Vec::new();
    let mut current: Option<(K, V)> = None;
    while let Some(Reverse(item)) = heap.pop() {
        let idx = item.run_idx;
        if let Some((next_k, next_v)) = iters[idx].next() {
            heap.push(Reverse(KvItem {
                key: next_k,
                val: next_v,
                run_idx: idx,
            }));
        }
        match current.take() {
            Some((ck, cv)) if ck == item.key => {
                current = Some((ck, reducer(cv, item.val)));
            }
            Some(prev) => {
                out.push(prev);
                current = Some((item.key, item.val));
            }
            None => {
                current = Some((item.key, item.val));
            }
        }
    }
    if let Some(last) = current {
        out.push(last);
    }
    out
}
