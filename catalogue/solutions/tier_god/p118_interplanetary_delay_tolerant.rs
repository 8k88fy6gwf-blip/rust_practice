//! Project 118: Interplanetary Delay-Tolerant Networking (DTN) Stack
//!
//! Pure-`std` Contact Graph Routing (CGR) earliest-arrival solver over
//! scheduled orbital contact windows with one-way light-time (OWLT) delays.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// A scheduled directional deep-space link open during `[start, end)` with
/// propagation delay `owlt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contact {
    pub from: usize,
    pub to: usize,
    pub start: u64,
    pub end: u64,
    pub owlt: u64,
}

/// Optimal scheduled route delivering a bundle from `src` to `dst`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRoute {
    pub hops: Vec<Contact>,
    pub arrival_time: u64,
}

fn dijkstra_contacts(
    contacts: &[Contact],
    src: usize,
    start_time: u64,
) -> (HashMap<usize, u64>, HashMap<usize, (usize, Contact)>) {
    let mut best: HashMap<usize, u64> = HashMap::new();
    let mut prev: HashMap<usize, (usize, Contact)> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();

    best.insert(src, start_time);
    heap.push(Reverse((start_time, src)));

    while let Some(Reverse((now, node))) = heap.pop() {
        if best.get(&node).is_some_and(|&t| now > t) {
            continue;
        }
        for &c in contacts {
            if c.from != node {
                continue;
            }
            let depart = now.max(c.start);
            if depart >= c.end {
                continue;
            }
            let arrive = depart.saturating_add(c.owlt);
            let improves = best.get(&c.to).map_or(true, |&cur| arrive < cur);
            if improves {
                best.insert(c.to, arrive);
                prev.insert(c.to, (node, c));
                heap.push(Reverse((arrive, c.to)));
            }
        }
    }

    (best, prev)
}

/// Finds the earliest-arrival contact route from `src` to `dst` departing at
/// or after `start_time` using time-dependent Dijkstra.
pub fn earliest_arrival(
    contacts: &[Contact],
    src: usize,
    dst: usize,
    start_time: u64,
) -> Option<BundleRoute> {
    if src == dst {
        return Some(BundleRoute {
            hops: Vec::new(),
            arrival_time: start_time,
        });
    }
    let (best, prev) = dijkstra_contacts(contacts, src, start_time);
    let arrival_time = *best.get(&dst)?;
    let mut hops = Vec::new();
    let mut cur = dst;
    while cur != src {
        let &(parent, contact) = prev.get(&cur)?;
        hops.push(contact);
        cur = parent;
    }
    hops.reverse();
    Some(BundleRoute { hops, arrival_time })
}

/// Computes the earliest arrival time at every node reachable from `src`
/// starting at `start_time`.
pub fn all_reachable(contacts: &[Contact], src: usize, start_time: u64) -> HashMap<usize, u64> {
    dijkstra_contacts(contacts, src, start_time).0
}
