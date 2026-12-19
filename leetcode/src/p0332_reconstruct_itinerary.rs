//! LeetCode 332. Reconstruct Itinerary (Hard)
//!
//! The itinerary is an Eulerian path starting at "JFK". Run iterative
//! Hierholzer's algorithm, always taking the lexicographically smallest unused
//! outgoing edge (a min-heap per airport), and reverse the post-order result.
//! Time O(E log E), space O(E).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

pub struct Solution;

impl Solution {
    pub fn find_itinerary(tickets: Vec<Vec<String>>) -> Vec<String> {
        let mut graph: BTreeMap<String, BinaryHeap<Reverse<String>>> = BTreeMap::new();
        for ticket in &tickets {
            let (from, to) = (ticket[0].clone(), ticket[1].clone());
            graph
                .entry(from)
                .or_default()
                .push(Reverse(to));
        }

        let mut stack: Vec<String> = vec!["JFK".to_string()];
        let mut route: Vec<String> = Vec::with_capacity(tickets.len() + 1);

        while !stack.is_empty() {
            let city = stack.last().unwrap().clone();
            if let Some(Reverse(next)) = graph.get_mut(&city).and_then(|heap| heap.pop()) {
                stack.push(next);
            } else {
                route.push(stack.pop().unwrap());
            }
        }

        route.reverse();
        route
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tickets(pairs: &[(&str, &str)]) -> Vec<Vec<String>> {
        pairs
            .iter()
            .map(|(a, b)| vec![a.to_string(), b.to_string()])
            .collect()
    }

    #[test]
    fn example_1() {
        let input = tickets(&[("MUC", "LHR"), ("JFK", "MUC"), ("SFO", "SJC"), ("LHR", "SFO")]);
        assert_eq!(
            Solution::find_itinerary(input),
            vec!["JFK", "MUC", "LHR", "SFO", "SJC"]
        );
    }

    #[test]
    fn example_2() {
        let input = tickets(&[
            ("JFK", "SFO"),
            ("JFK", "ATL"),
            ("SFO", "ATL"),
            ("ATL", "JFK"),
            ("ATL", "SFO"),
        ]);
        assert_eq!(
            Solution::find_itinerary(input),
            vec!["JFK", "ATL", "JFK", "SFO", "ATL", "SFO"]
        );
    }

    #[test]
    fn edge_cases() {
        let single = tickets(&[("JFK", "KUL")]);
        assert_eq!(Solution::find_itinerary(single), vec!["JFK", "KUL"]);

        // Duplicate tickets and cycles must both be consumed.
        let dup = tickets(&[("JFK", "A"), ("JFK", "A"), ("A", "JFK")]);
        assert_eq!(
            Solution::find_itinerary(dup),
            vec!["JFK", "A", "JFK", "A"]
        );

        let dead_end = tickets(&[("JFK", "KUL"), ("JFK", "NRT"), ("NRT", "JFK")]);
        assert_eq!(
            Solution::find_itinerary(dead_end),
            vec!["JFK", "NRT", "JFK", "KUL"]
        );
    }
}
