//! LeetCode 871. Minimum Number of Refueling Stops (Hard)
//!
//! Greedy with a max-heap: as the reachable frontier advances, push the fuel
//! of every newly reachable station. Whenever the target is out of reach,
//! refuel at the reachable station with the largest fuel; if none exists the
//! journey is impossible.
//! Time: O(n log n). Space: O(n).

use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn min_refuel_stops(target: i32, start_fuel: i32, stations: Vec<Vec<i32>>) -> i32 {
        let target = target as i64;
        let mut reach = start_fuel as i64;
        let mut stations = stations;
        stations.sort_unstable_by_key(|station| station[0]);

        let mut heap: BinaryHeap<i64> = BinaryHeap::new();
        let mut next_station = 0usize;
        let mut stops = 0i32;

        while reach < target {
            while next_station < stations.len()
                && stations[next_station][0] as i64 <= reach
            {
                heap.push(stations[next_station][1] as i64);
                next_station += 1;
            }

            match heap.pop() {
                Some(fuel) => {
                    reach += fuel;
                    stops += 1;
                }
                None => return -1,
            }
        }

        stops
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::min_refuel_stops(1, 1, vec![]), 0);
        assert_eq!(
            Solution::min_refuel_stops(
                100,
                10,
                vec![
                    vec![10, 60],
                    vec![20, 30],
                    vec![30, 30],
                    vec![60, 40]
                ]
            ),
            2
        );
        assert_eq!(
            Solution::min_refuel_stops(100, 50, vec![vec![25, 25], vec![50, 50]]),
            1
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_refuel_stops(100, 1, vec![vec![10, 100]]), -1);
        assert_eq!(
            Solution::min_refuel_stops(10, 5, vec![vec![5, 0], vec![8, 0]]),
            -1
        );
        assert_eq!(
            Solution::min_refuel_stops(200, 50, vec![vec![25, 25], vec![100, 100]]),
            -1
        );
        assert_eq!(
            Solution::min_refuel_stops(200, 50, vec![vec![50, 150]]),
            1
        );
        assert_eq!(
            Solution::min_refuel_stops(1000, 0, vec![vec![0, 1000]]),
            1
        );
    }
}
