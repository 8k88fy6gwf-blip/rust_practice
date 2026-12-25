//! Project 118: Interplanetary Delay-Tolerant Networking (DTN) Stack
//!
//! Pure-`std` Contact Graph Routing (CGR) earliest-arrival solver over
//! scheduled orbital contact windows with one-way light-time (OWLT) delays.

use std::collections::HashMap;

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

/// Finds the earliest-arrival contact route from `src` to `dst` departing at
/// or after `start_time` using time-dependent Dijkstra.
pub fn earliest_arrival(
    contacts: &[Contact],
    src: usize,
    dst: usize,
    start_time: u64,
) -> Option<BundleRoute> {
    let _ = (contacts, src, dst, start_time);
    todo!("run time-dependent Dijkstra over contact windows")
}

/// Computes the earliest arrival time at every node reachable from `src`
/// starting at `start_time`.
pub fn all_reachable(contacts: &[Contact], src: usize, start_time: u64) -> HashMap<usize, u64> {
    let _ = (contacts, src, start_time);
    todo!("return earliest arrival map for all reachable nodes")
}
