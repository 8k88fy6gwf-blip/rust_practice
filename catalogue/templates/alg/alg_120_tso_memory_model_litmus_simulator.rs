//! Starter for TSO memory-model litmus simulation.
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op { Write(u32, i32), Read(u32), Fence }

pub fn explore_outcomes(programs: &[Vec<Op>], sequential_consistency: bool) -> BTreeSet<Vec<Vec<i32>>> { todo!() }
pub fn store_buffering_tso() -> BTreeSet<Vec<Vec<i32>>> { todo!() }
pub fn store_buffering_sc() -> BTreeSet<Vec<Vec<i32>>> { todo!() }
pub fn message_passing_tso() -> BTreeSet<Vec<Vec<i32>>> { todo!() }
