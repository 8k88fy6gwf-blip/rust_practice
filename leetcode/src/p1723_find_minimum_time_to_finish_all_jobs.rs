//! LeetCode 1723. Find Minimum Time to Finish All Jobs (Hard)
//!
//! Binary search on the makespan; feasibility is checked by assigning jobs
//! (sorted descending) to workers via backtracking with symmetry pruning.
//! Time: O(log(sum(jobs)) * k^n) worst-case, very fast for n <= 12.
//! Space: O(n + k).

pub struct Solution;

impl Solution {
    pub fn minimum_time_required(jobs: Vec<i32>, k: i32) -> i32 {
        let mut jobs = jobs;
        jobs.sort_unstable_by(|a, b| b.cmp(a));
        let n = jobs.len();
        let k = (k.max(1) as usize).min(n.max(1));
        let total: i32 = jobs.iter().sum();
        let mut low = jobs.first().copied().unwrap_or(0);
        let mut high = total;

        let mut work = vec![0i32; k];
        while low < high {
            let mid = low + (high - low) / 2;
            if (total as i64) > mid as i64 * k as i64 {
                low = mid + 1;
                continue;
            }
            work.fill(0);
            if Self::can_finish(0, mid, &jobs, &mut work) {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        low
    }

    fn can_finish(idx: usize, limit: i32, jobs: &[i32], work: &mut [i32]) -> bool {
        if idx == jobs.len() {
            return true;
        }
        let job = jobs[idx];
        for i in 0..work.len() {
            if work[i] + job > limit {
                continue;
            }
            // Workers with equal current loads are interchangeable.
            if work[..i].contains(&work[i]) {
                continue;
            }
            work[i] += job;
            if Self::can_finish(idx + 1, limit, jobs, work) {
                return true;
            }
            work[i] -= job;
            // If an empty worker cannot take this job, no other empty worker can either.
            if work[i] == 0 {
                break;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::minimum_time_required(vec![3, 2, 3], 3), 3);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::minimum_time_required(vec![1, 2, 4, 7, 8], 2), 11);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::minimum_time_required(vec![5], 1), 5);
        assert_eq!(Solution::minimum_time_required(vec![1, 2, 3], 1), 6);
        assert_eq!(Solution::minimum_time_required(vec![4, 1, 2], 5), 4);
        assert_eq!(Solution::minimum_time_required(vec![8, 8, 8, 8], 4), 8);
    }
}
