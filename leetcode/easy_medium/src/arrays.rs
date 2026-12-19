//! Arrays, hashing, two pointers, sorting, prefix sums.

use std::collections::{HashMap, HashSet};

pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (i, &x) in nums.iter().enumerate() {
        if let Some(&j) = seen.get(&(target - x)) {
            return vec![j as i32, i as i32];
        }
        seen.insert(x, i);
    }
    vec![]
}

pub fn max_area(height: Vec<i32>) -> i32 {
    let (mut l, mut r) = (0usize, height.len() - 1);
    let mut best = 0;
    while l < r {
        let h = height[l].min(height[r]);
        best = best.max(h * (r - l) as i32);
        if height[l] < height[r] {
            l += 1;
        } else {
            r -= 1;
        }
    }
    best
}

pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut a = nums;
    a.sort_unstable();
    let mut out = Vec::new();
    let n = a.len();
    for i in 0..n {
        if i > 0 && a[i] == a[i - 1] {
            continue;
        }
        let (mut l, mut r) = (i + 1, n as i32 - 1);
        while (l as i32) < r {
            let sum = a[i] + a[l] + a[r as usize];
            if sum == 0 {
                out.push(vec![a[i], a[l], a[r as usize]]);
                while (l as i32) < r && a[l] == a[l + 1] {
                    l += 1;
                }
                while (l as i32) < r && a[r as usize] == a[r as usize - 1] {
                    r -= 1;
                }
                l += 1;
                r -= 1;
            } else if sum < 0 {
                l += 1;
            } else {
                r -= 1;
            }
        }
    }
    out
}

pub fn three_sum_closest(nums: Vec<i32>, target: i32) -> i32 {
    let mut a = nums;
    a.sort_unstable();
    let n = a.len();
    let mut best = a[0] + a[1] + a[2];
    for i in 0..n - 2 {
        let (mut l, mut r) = (i + 1, n - 1);
        while l < r {
            let s = a[i] + a[l] + a[r];
            if (s - target).abs() < (best - target).abs() {
                best = s;
            }
            if s < target {
                l += 1;
            } else if s > target {
                r -= 1;
            } else {
                return target;
            }
        }
    }
    best
}

pub fn four_sum(nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
    fn k_sum(
        a: &[i64],
        start: usize,
        k: usize,
        target: i64,
        path: &mut Vec<i64>,
        out: &mut Vec<Vec<i32>>,
    ) {
        if k == 2 {
            let (mut l, mut r) = (start, a.len() as i32 - 1);
            while (l as i32) < r {
                let s = a[l as usize] + a[r as usize];
                if s == target {
                    let mut v = path.clone();
                    v.push(a[l as usize]);
                    v.push(a[r as usize]);
                    out.push(v.into_iter().map(|x| x as i32).collect());
                    while (l as i32) < r && a[l as usize] == a[l as usize + 1] {
                        l += 1;
                    }
                    while (l as i32) < r && a[r as usize] == a[r as usize - 1] {
                        r -= 1;
                    }
                    l += 1;
                    r -= 1;
                } else if s < target {
                    l += 1;
                } else {
                    r -= 1;
                }
            }
            return;
        }
        for i in start..=a.len() - k {
            if i > start && a[i] == a[i - 1] {
                continue;
            }
            let min_rest: i64 = a[i..i + k].iter().sum();
            let max_rest: i64 = a[a.len() - k..].iter().sum();
            if min_rest > target || max_rest < target {
                if min_rest > target {
                    break;
                }
                continue;
            }
            path.push(a[i]);
            k_sum(a, i + 1, k - 1, target - a[i], path, out);
            path.pop();
        }
    }
    let mut a: Vec<i64> = nums.into_iter().map(i64::from).collect();
    a.sort_unstable();
    let mut out = Vec::new();
    k_sum(&a, 0, 4, i64::from(target), &mut Vec::new(), &mut out);
    out
}

pub fn remove_duplicates(nums: &mut [i32]) -> i32 {
    if nums.is_empty() {
        return 0;
    }
    let mut k = 1;
    for i in 1..nums.len() {
        if nums[i] != nums[k - 1] {
            nums[k] = nums[i];
            k += 1;
        }
    }
    k as i32
}

pub fn remove_element(nums: &mut [i32], val: i32) -> i32 {
    let mut k = 0;
    for i in 0..nums.len() {
        if nums[i] != val {
            nums[k] = nums[i];
            k += 1;
        }
    }
    k as i32
}

pub fn next_permutation(nums: &mut [i32]) {
    if nums.len() < 2 {
        return;
    }
    let mut i = nums.len() as i32 - 2;
    while i >= 0 && nums[i as usize] >= nums[i as usize + 1] {
        i -= 1;
    }
    if i >= 0 {
        let mut j = nums.len() - 1;
        while nums[j] <= nums[i as usize] {
            j -= 1;
        }
        nums.swap(i as usize, j);
    }
    let (mut l, mut r) = ((i + 1) as usize, nums.len() - 1);
    while l < r {
        nums.swap(l, r);
        l += 1;
        r -= 1;
    }
}

pub fn search_rotated(nums: Vec<i32>, target: i32) -> i32 {
    let (mut lo, mut hi) = (0i32, nums.len() as i32 - 1);
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let m = mid as usize;
        if nums[m] == target {
            return mid;
        }
        if nums[lo as usize] <= nums[m] {
            if nums[lo as usize] <= target && target < nums[m] {
                hi = mid - 1;
            } else {
                lo = mid + 1;
            }
        } else if nums[m] < target && target <= nums[hi as usize] {
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    -1
}

pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let lower = nums.partition_point(|&x| x < target);
    if lower == nums.len() || nums[lower] != target {
        return vec![-1, -1];
    }
    let upper = nums.partition_point(|&x| x <= target);
    vec![lower as i32, upper as i32 - 1]
}

pub fn rotate(matrix: &mut [Vec<i32>]) {
    let n = matrix.len();
    for i in 0..n {
        for j in i + 1..n {
            let tmp = matrix[i][j];
            matrix[i][j] = matrix[j][i];
            matrix[j][i] = tmp;
        }
    }
    for i in 0..n {
        matrix[i].reverse();
    }
}

pub fn max_sub_array(nums: Vec<i32>) -> i32 {
    let (mut best, mut cur) = (nums[0], nums[0]);
    for &x in &nums[1..] {
        cur = x.max(cur + x);
        best = best.max(cur);
    }
    best
}

pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
    let mut out = Vec::new();
    if matrix.is_empty() {
        return out;
    }
    let (mut top, mut bottom) = (0i32, matrix.len() as i32 - 1);
    let (mut left, mut right) = (0i32, matrix[0].len() as i32 - 1);
    while top <= bottom && left <= right {
        for c in left..=right {
            out.push(matrix[top as usize][c as usize]);
        }
        top += 1;
        for r in top..=bottom {
            out.push(matrix[r as usize][right as usize]);
        }
        right -= 1;
        if top <= bottom {
            for c in (left..=right).rev() {
                out.push(matrix[bottom as usize][c as usize]);
            }
            bottom -= 1;
        }
        if left <= right {
            for r in (top..=bottom).rev() {
                out.push(matrix[r as usize][left as usize]);
            }
            left += 1;
        }
    }
    out
}

pub fn merge_intervals(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    intervals.sort_unstable_by_key(|v| v[0]);
    let mut out: Vec<Vec<i32>> = Vec::new();
    for v in intervals {
        if let Some(last) = out.last_mut() {
            if v[0] <= last[1] {
                last[1] = last[1].max(v[1]);
                continue;
            }
        }
        out.push(v);
    }
    out
}

pub fn insert_interval(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {
    let (mut l, mut r) = (new_interval[0], new_interval[1]);
    let mut out = Vec::new();
    let mut placed = false;
    for v in intervals {
        if v[1] < l {
            out.push(v);
        } else if v[0] > r {
            if !placed {
                out.push(vec![l, r]);
                placed = true;
            }
            out.push(v);
        } else {
            l = l.min(v[0]);
            r = r.max(v[1]);
        }
    }
    if !placed {
        out.push(vec![l, r]);
    }
    out
}

pub fn set_zeroes(matrix: &mut [Vec<i32>]) {
    let rows = matrix.len();
    if rows == 0 {
        return;
    }
    let cols = matrix[0].len();
    let mut zero_rows = vec![false; rows];
    let mut zero_cols = vec![false; cols];
    for (r, row) in matrix.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == 0 {
                zero_rows[r] = true;
                zero_cols[c] = true;
            }
        }
    }
    for (r, row) in matrix.iter_mut().enumerate() {
        for (c, v) in row.iter_mut().enumerate() {
            if zero_rows[r] || zero_cols[c] {
                *v = 0;
            }
        }
    }
}

pub fn sort_colors(nums: &mut [i32]) {
    let (mut low, mut i, mut high) = (0usize, 0usize, nums.len());
    while i < high {
        match nums[i] {
            0 => {
                nums.swap(low, i);
                low += 1;
                i += 1;
            }
            1 => i += 1,
            _ => {
                high -= 1;
                nums.swap(i, high);
            }
        }
    }
}

pub fn merge_sorted_array(nums1: &mut Vec<i32>, m: i32, nums2: &[i32], n: i32) {
    let (m, n) = (m as usize, n as usize);
    let (mut i, mut j, mut k) = (m as i32 - 1, n as i32 - 1, (m + n) as i32 - 1);
    while j >= 0 {
        if i >= 0 && nums1[i as usize] > nums2[j as usize] {
            nums1[k as usize] = nums1[i as usize];
            i -= 1;
        } else {
            nums1[k as usize] = nums2[j as usize];
            j -= 1;
        }
        k -= 1;
    }
}

pub fn max_profit(prices: Vec<i32>) -> i32 {
    let mut min_p = i32::MAX;
    let mut best = 0;
    for p in prices {
        min_p = min_p.min(p);
        best = best.max(p - min_p);
    }
    best
}

pub fn max_profit_ii(prices: Vec<i32>) -> i32 {
    prices
        .windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| w[1] - w[0])
        .sum()
}

pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
    let set: HashSet<i32> = nums.into_iter().collect();
    let mut best = 0;
    for &x in &set {
        if set.contains(&(x - 1)) {
            continue;
        }
        let mut len = 1;
        let mut y = x + 1;
        while set.contains(&y) {
            len += 1;
            y += 1;
        }
        best = best.max(len);
    }
    best
}

pub fn single_number(nums: Vec<i32>) -> i32 {
    nums.into_iter().fold(0, |a, b| a ^ b)
}

pub fn max_product(nums: Vec<i32>) -> i32 {
    let (mut best, mut cur_max, mut cur_min) = (nums[0], nums[0], nums[0]);
    for &x in &nums[1..] {
        let a = x * cur_max;
        let b = x * cur_min;
        cur_max = x.max(a).max(b);
        cur_min = x.min(a).min(b);
        best = best.max(cur_max);
    }
    best
}

pub fn find_min(nums: Vec<i32>) -> i32 {
    let (mut lo, mut hi) = (0usize, nums.len() - 1);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if nums[mid] > nums[hi] {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    nums[lo]
}

pub fn find_peak_element(nums: Vec<i32>) -> i32 {
    let (mut lo, mut hi) = (0usize, nums.len() - 1);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if nums[mid] < nums[mid + 1] {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo as i32
}

pub fn two_sum_sorted(numbers: Vec<i32>, target: i32) -> Vec<i32> {
    let (mut l, mut r) = (0usize, numbers.len() - 1);
    while l < r {
        let s = numbers[l] + numbers[r];
        if s == target {
            return vec![l as i32 + 1, r as i32 + 1];
        }
        if s < target {
            l += 1;
        } else {
            r -= 1;
        }
    }
    vec![]
}

pub fn majority_element(nums: Vec<i32>) -> i32 {
    let (mut cand, mut count) = (0, 0);
    for x in nums {
        if count == 0 {
            cand = x;
            count = 1;
        } else if x == cand {
            count += 1;
        } else {
            count -= 1;
        }
    }
    cand
}

pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
    let (mut l, mut sum, mut best) = (0usize, 0i64, usize::MAX);
    for (r, &x) in nums.iter().enumerate() {
        sum += i64::from(x);
        while sum >= i64::from(target) {
            best = best.min(r - l + 1);
            sum -= i64::from(nums[l]);
            l += 1;
        }
    }
    if best == usize::MAX {
        0
    } else {
        best as i32
    }
}

pub fn contains_duplicate(nums: Vec<i32>) -> bool {
    let mut seen = HashSet::new();
    !nums.into_iter().all(|x| seen.insert(x))
}

pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
    let mut last: HashMap<i32, usize> = HashMap::new();
    for (i, &x) in nums.iter().enumerate() {
        if let Some(&j) = last.get(&x) {
            if i - j <= k as usize {
                return true;
            }
        }
        last.insert(x, i);
    }
    false
}

pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut out = vec![1; n];
    let mut prefix = 1;
    for i in 0..n {
        out[i] = prefix;
        prefix *= nums[i];
    }
    let mut suffix = 1;
    for i in (0..n).rev() {
        out[i] *= suffix;
        suffix *= nums[i];
    }
    out
}

pub fn is_anagram(s: String, t: String) -> bool {
    let mut counts = [0i32; 256];
    for b in s.bytes() {
        counts[b as usize] += 1;
    }
    for b in t.bytes() {
        counts[b as usize] -= 1;
    }
    counts.iter().all(|&x| x == 0)
}

pub fn move_zeroes(nums: &mut [i32]) {
    let mut pos = 0;
    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums.swap(i, pos);
            pos += 1;
        }
    }
}

pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
    let mut count: HashMap<i64, i32> = HashMap::new();
    count.insert(0, 1);
    let (mut prefix, mut ans) = (0i64, 0i32);
    for x in nums {
        prefix += i64::from(x);
        let need = prefix - i64::from(k);
        ans += count.get(&need).copied().unwrap_or(0);
        *count.entry(prefix).or_insert(0) += 1;
    }
    ans
}

pub fn num_subarray_product_less_than_k(nums: Vec<i32>, k: i32) -> i32 {
    if k <= 1 {
        return 0;
    }
    let (mut l, mut prod, mut ans) = (0usize, 1i64, 0i32);
    for r in 0..nums.len() {
        prod *= i64::from(nums[r]);
        while prod >= i64::from(k) {
            prod /= i64::from(nums[l]);
            l += 1;
        }
        ans += (r - l + 1) as i32;
    }
    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_two_pointers() {
        assert_eq!(two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
        assert_eq!(max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
        assert_eq!(
            three_sum(vec![-1, 0, 1, 2, -1, -4]),
            vec![vec![-1, -1, 2], vec![-1, 0, 1]]
        );
        assert_eq!(three_sum_closest(vec![-1, 2, 1, -4], 1), 2);
        assert_eq!(
            four_sum(vec![1, 0, -1, 0, -2, 2], 0),
            vec![vec![-2, -1, 1, 2], vec![-2, 0, 0, 2], vec![-1, 0, 0, 1]]
        );
        assert_eq!(two_sum_sorted(vec![2, 7, 11, 15], 9), vec![1, 2]);
        assert_eq!(majority_element(vec![2, 2, 1, 1, 1, 2, 2]), 2);
        assert_eq!(product_except_self(vec![1, 2, 3, 4]), vec![24, 12, 8, 6]);
        assert_eq!(subarray_sum(vec![1, 1, 1], 2), 2);
        assert_eq!(num_subarray_product_less_than_k(vec![10, 5, 2, 6], 100), 8);
        assert!(contains_duplicate(vec![1, 2, 3, 1]));
        assert!(contains_nearby_duplicate(vec![1, 2, 3, 1], 3));
        assert!(is_anagram("anagram".into(), "nagaram".into()));
        assert_eq!(longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
    }

    #[test]
    fn arrays_sorting_scan() {
        let mut v = vec![1, 1, 2];
        assert_eq!(remove_duplicates(&mut v), 2);
        assert_eq!(&v[..2], &[1, 2]);
        let mut v = vec![3, 2, 2, 3];
        assert_eq!(remove_element(&mut v, 3), 2);
        let mut p = vec![1, 2, 3];
        next_permutation(&mut p);
        assert_eq!(p, vec![1, 3, 2]);
        assert_eq!(search_rotated(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
        assert_eq!(search_range(vec![5, 7, 7, 8, 8, 10], 8), vec![3, 4]);
        let mut m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        rotate(&mut m);
        assert_eq!(m, vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]]);
        assert_eq!(max_sub_array(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(
            spiral_order(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
            vec![1, 2, 3, 6, 9, 8, 7, 4, 5]
        );
        assert_eq!(
            merge_intervals(vec![vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18]]),
            vec![vec![1, 6], vec![8, 10], vec![15, 18]]
        );
        assert_eq!(
            insert_interval(vec![vec![1, 3], vec![6, 9]], vec![2, 5]),
            vec![vec![1, 5], vec![6, 9]]
        );
        let mut z = vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]];
        set_zeroes(&mut z);
        assert_eq!(z, vec![vec![1, 0, 1], vec![0, 0, 0], vec![1, 0, 1]]);
        let mut c = vec![2, 0, 2, 1, 1, 0];
        sort_colors(&mut c);
        assert_eq!(c, vec![0, 0, 1, 1, 2, 2]);
        let mut a = vec![1, 2, 3, 0, 0, 0];
        merge_sorted_array(&mut a, 3, &[2, 5, 6], 3);
        assert_eq!(a, vec![1, 2, 2, 3, 5, 6]);
        assert_eq!(max_profit(vec![7, 1, 5, 3, 6, 4]), 5);
        assert_eq!(max_profit_ii(vec![7, 1, 5, 3, 6, 4]), 7);
        assert_eq!(single_number(vec![4, 1, 2, 1, 2]), 4);
        assert_eq!(max_product(vec![2, 3, -2, 4]), 6);
        assert_eq!(find_min(vec![3, 4, 5, 1, 2]), 1);
        assert_eq!(find_peak_element(vec![1, 2, 3, 1]), 2);
        assert_eq!(min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
        let mut z = vec![0, 1, 0, 3, 12];
        move_zeroes(&mut z);
        assert_eq!(z, vec![1, 3, 12, 0, 0]);
    }
}
