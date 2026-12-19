#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let nums = vec![1, 2, 1, 2, 6, 7, 5, 1];
        assert_eq!(Solution::max_sum_of_three_subarrays(nums, 2), vec![0, 3, 5]);
        let nums = vec![1, 2, 1, 2, 1, 2, 1, 2, 1];
        assert_eq!(Solution::max_sum_of_three_subarrays(nums, 2), vec![0, 2, 4]);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::max_sum_of_three_subarrays(vec![1, 2, 3], 1), vec![0, 1, 2]
        );
        assert_eq!(
            Solution::max_sum_of_three_subarrays(vec![- 1, - 2, - 3, - 4], 1), vec![0, 1,
            2]
        );
        assert_eq!(
            Solution::max_sum_of_three_subarrays(vec![1, 1, 1, 1, 1, 1], 2), vec![0, 2,
            4]
        );
        let nums = vec![4, 3, 2, 1, 5, 6, 1, 2, 3, 4];
        let k = 3usize;
        let n = nums.len();
        let mut best_sum = i64::MIN;
        let mut best_idx = vec![0usize; 3];
        for a in 0..=n - 3 * k {
            for b in a + k..=n - 2 * k {
                for c in b + k..=n - k {
                    let s1: i64 = nums[a..a + k].iter().map(|&x| x as i64).sum();
                    let s2: i64 = nums[b..b + k].iter().map(|&x| x as i64).sum();
                    let s3: i64 = nums[c..c + k].iter().map(|&x| x as i64).sum();
                    let total = s1 + s2 + s3;
                    if total > best_sum {
                        best_sum = total;
                        best_idx = vec![a, b, c];
                    }
                }
            }
        }
        let got = Solution::max_sum_of_three_subarrays(nums, k as i32);
        let got_idx: Vec<usize> = got.into_iter().map(|x| x as usize).collect();
        assert_eq!(got_idx, best_idx);
    }
}
