//! LeetCode 218. The Skyline Problem (Hard)
//!
//! Sweep line: create start/end x-events for each building, sort them by x,
//! and keep active buildings in a max-heap ordered by height. Stale entries
//! (right endpoint already passed) are lazily discarded from the top.
//! Time: O(n log n), Space: O(n).

pub struct Solution;

impl Solution {
    pub fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        use std::collections::BinaryHeap;

        let mut events: Vec<(i32, u8, i32, i32)> = Vec::with_capacity(buildings.len() * 2);
        for b in &buildings {
            let (l, r, h) = (b[0], b[1], b[2]);
            if l < r && h > 0 {
                events.push((l, 0, h, r)); // start
                events.push((r, 1, h, r)); // end
            }
        }
        events.sort_unstable();

        let mut heap: BinaryHeap<(i32, i32)> = BinaryHeap::new(); // (height, right)
        let mut res: Vec<Vec<i32>> = Vec::new();
        let mut prev_height = 0;
        let mut i = 0;
        while i < events.len() {
            let x = events[i].0;
            while i < events.len() && events[i].0 == x {
                if events[i].1 == 0 {
                    heap.push((events[i].2, events[i].3));
                }
                i += 1;
            }
            while let Some(&(_, right)) = heap.peek() {
                if right <= x {
                    heap.pop();
                } else {
                    break;
                }
            }
            let cur_height = heap.peek().map_or(0, |&(h, _)| h);
            if cur_height != prev_height {
                res.push(vec![x, cur_height]);
                prev_height = cur_height;
            }
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn example_1() {
        let buildings = vec![
            vec![2, 9, 10],
            vec![3, 7, 15],
            vec![5, 12, 12],
            vec![15, 20, 10],
            vec![19, 24, 8],
        ];
        let expected = vec![
            vec![2, 10],
            vec![3, 15],
            vec![7, 12],
            vec![12, 0],
            vec![15, 10],
            vec![20, 8],
            vec![24, 0],
        ];
        assert_eq!(Solution::get_skyline(buildings), expected);
    }

    #[test]
    fn same_start_point() {
        let buildings = vec![vec![0, 2, 3], vec![0, 3, 5]];
        let expected = vec![vec![0, 5], vec![3, 0]];
        assert_eq!(Solution::get_skyline(buildings), expected);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::get_skyline(vec![]), Vec::<Vec<i32>>::new());
        assert_eq!(
            Solution::get_skyline(vec![vec![0, 1, 3]]),
            vec![vec![0, 3], vec![1, 0]]
        );
        // Contiguous buildings with same height produce no dip at x = 2.
        assert_eq!(
            Solution::get_skyline(vec![vec![0, 2, 5], vec![2, 4, 5]]),
            vec![vec![0, 5], vec![4, 0]]
        );
    }
}
