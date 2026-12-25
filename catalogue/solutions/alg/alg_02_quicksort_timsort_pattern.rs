//! ALG-02: Quicksort (3-Way) & Natural-Run Merge Sort (Timsort Core) — Reference Solution.

const INSERTION_THRESHOLD: usize = 16;

fn insertion_sort<T: Ord>(slice: &mut [T]) {
    for i in 1..slice.len() {
        let mut j = i;
        while j > 0 && slice[j] < slice[j - 1] {
            slice.swap(j, j - 1);
            j -= 1;
        }
    }
}

fn median_of_three_index<T: Ord>(slice: &[T]) -> usize {
    let lo = 0;
    let hi = slice.len() - 1;
    let mid = slice.len() / 2;
    if slice[lo] <= slice[mid] {
        if slice[mid] <= slice[hi] {
            mid
        } else if slice[lo] <= slice[hi] {
            hi
        } else {
            lo
        }
    } else if slice[lo] <= slice[hi] {
        lo
    } else if slice[mid] <= slice[hi] {
        hi
    } else {
        mid
    }
}

pub fn quicksort_3way<T: Ord>(slice: &mut [T]) {
    if slice.len() <= 1 {
        return;
    }
    if slice.len() <= INSERTION_THRESHOLD {
        insertion_sort(slice);
        return;
    }

    let pivot_idx = median_of_three_index(slice);
    slice.swap(0, pivot_idx);

    // Dutch National Flag partition around slice[lt]:
    // [0..lt) < pivot, [lt..i) == pivot, [i..=gt] unknown, (gt..len) > pivot.
    let mut lt = 0usize;
    let mut i = 1usize;
    let mut gt = slice.len() - 1;

    while i <= gt {
        match slice[i].cmp(&slice[lt]) {
            std::cmp::Ordering::Less => {
                slice.swap(lt, i);
                lt += 1;
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                slice.swap(i, gt);
                if gt == 0 {
                    break;
                }
                gt -= 1;
            }
            std::cmp::Ordering::Equal => {
                i += 1;
            }
        }
    }

    quicksort_3way(&mut slice[..lt]);
    if gt + 1 < slice.len() {
        quicksort_3way(&mut slice[gt + 1..]);
    }
}

fn find_runs<T: Ord>(slice: &mut [T]) -> Vec<(usize, usize)> {
    let n = slice.len();
    let mut runs = Vec::new();
    let mut start = 0;

    while start < n {
        let mut end = start + 1;
        if end < n {
            if slice[end] < slice[start] {
                // Strictly descending run: reverse to make it ascending stably.
                while end < n && slice[end] < slice[end - 1] {
                    end += 1;
                }
                slice[start..end].reverse();
            } else {
                // Non-decreasing run.
                while end < n && slice[end] >= slice[end - 1] {
                    end += 1;
                }
            }
        }
        runs.push((start, end));
        start = end;
    }
    runs
}

fn merge<T: Ord + Clone>(slice: &mut [T], left: usize, mid: usize, right: usize, scratch: &mut Vec<T>) {
    scratch.clear();
    scratch.extend_from_slice(&slice[left..mid]);

    let mut i = 0usize;
    let mut j = mid;
    let mut k = left;

    while i < scratch.len() && j < right {
        if scratch[i] <= slice[j] {
            slice[k] = scratch[i].clone();
            i += 1;
        } else {
            slice[k] = slice[j].clone();
            j += 1;
        }
        k += 1;
    }
    while i < scratch.len() {
        slice[k] = scratch[i].clone();
        i += 1;
        k += 1;
    }
}

pub fn natural_mergesort<T: Ord + Clone>(slice: &mut [T]) {
    if slice.len() <= 1 {
        return;
    }

    let mut runs = find_runs(slice);
    let mut scratch = Vec::with_capacity(slice.len() / 2 + 1);

    // Pairwise bottom-up merge of discovered natural runs.
    while runs.len() > 1 {
        let mut next_runs = Vec::with_capacity((runs.len() + 1) / 2);
        let mut idx = 0;
        while idx < runs.len() {
            if idx + 1 < runs.len() {
                let (l, m) = runs[idx];
                let (_, r) = runs[idx + 1];
                merge(slice, l, m, r, &mut scratch);
                next_runs.push((l, r));
                idx += 2;
            } else {
                next_runs.push(runs[idx]);
                idx += 1;
            }
        }
        runs = next_runs;
    }
}
