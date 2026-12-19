//! LeetCode 0815. Bus Routes (Hard)
//!
//! BFS over bus stops: index each stop to the routes containing it, and when
//! processing a stop board every not-yet-used route, enqueueing its stops with
//! one extra bus. The first time the target is encountered gives the minimum.
//! Time O(S + R) expected, space O(S + R), where S is total stop entries.

use std::collections::{HashMap, VecDeque};

pub struct Solution;

impl Solution {
    pub fn num_buses_to_destination(routes: Vec<Vec<i32>>, source: i32, target: i32) -> i32 {
        if source == target {
            return 0;
        }

        let mut stop_to_routes: HashMap<i32, Vec<usize>> = HashMap::new();
        for (route_idx, route) in routes.iter().enumerate() {
            for &stop in route {
                stop_to_routes
                    .entry(stop)
                    .or_default()
                    .push(route_idx);
            }
        }

        let mut used_route = vec![false; routes.len()];
        let mut dist: HashMap<i32, i32> = HashMap::new();
        let mut queue = VecDeque::new();
        dist.insert(source, 0);
        queue.push_back(source);

        while let Some(stop) = queue.pop_front() {
            let Some(&buses) = dist.get(&stop) else {
                continue;
            };
            let Some(route_indices) = stop_to_routes.get(&stop) else {
                continue;
            };
            for &route_idx in route_indices {
                if used_route[route_idx] {
                    continue;
                }
                used_route[route_idx] = true;
                for &next_stop in &routes[route_idx] {
                    if next_stop == target {
                        return buses + 1;
                    }
                    if !dist.contains_key(&next_stop) {
                        dist.insert(next_stop, buses + 1);
                        queue.push_back(next_stop);
                    }
                }
            }
        }

        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let routes = vec![vec![1, 2, 7], vec![3, 6, 7]];
        assert_eq!(Solution::num_buses_to_destination(routes, 1, 6), 2);
    }

    #[test]
    fn example_2() {
        let routes = vec![
            vec![7, 12],
            vec![4, 5, 15],
            vec![6],
            vec![15, 19],
            vec![9, 12, 13],
        ];
        assert_eq!(Solution::num_buses_to_destination(routes, 15, 12), -1);
    }

    #[test]
    fn edge_cases() {
        let routes = vec![vec![1, 2, 3], vec![3, 4]];
        assert_eq!(Solution::num_buses_to_destination(routes.clone(), 1, 1), 0);
        assert_eq!(Solution::num_buses_to_destination(routes.clone(), 1, 3), 1);
        assert_eq!(Solution::num_buses_to_destination(routes.clone(), 1, 4), 2);
        assert_eq!(Solution::num_buses_to_destination(routes, 5, 6), -1);
        assert_eq!(
            Solution::num_buses_to_destination(Vec::new(), 1, 2),
            -1
        );
        assert_eq!(
            Solution::num_buses_to_destination(vec![vec![1, 2]], 2, 2),
            0
        );
    }
}
