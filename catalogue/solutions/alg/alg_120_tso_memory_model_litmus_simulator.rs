//! Operational TSO store-buffer model and exhaustive litmus outcome explorer
//! with comparison to sequential consistency.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op { Write(u32, i32), Read(u32), Fence }

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ThreadState { pc: usize, buffer: Vec<(u32, i32)>, reads: Vec<i32> }

fn step(op: Op, mem: &mut BTreeMap<u32, i32>, buffer: &mut Vec<(u32, i32)>, reads: &mut Vec<i32>, sc: bool) {
    match op {
        Op::Write(addr, val) => {
            if sc { mem.insert(addr, val); }
            else { buffer.push((addr, val)); }
        }
        Op::Fence => {
            if !sc {
                for (addr, val) in buffer.drain(..) { mem.insert(addr, val); }
            }
        }
        Op::Read(addr) => {
            let value = if sc {
                mem.get(&addr).copied().unwrap_or(0)
            } else {
                buffer.iter().rev().find(|(a, _)| *a == addr).map(|&(_, v)| v)
                    .unwrap_or_else(|| mem.get(&addr).copied().unwrap_or(0))
            };
            reads.push(value);
        }
    }
}

pub fn explore_outcomes(programs: &[Vec<Op>], sequential_consistency: bool) -> BTreeSet<Vec<Vec<i32>>> {
    let n = programs.len();
    let init = vec![ThreadState { pc: 0, buffer: Vec::new(), reads: Vec::new() }; n];
    let mut queue = VecDeque::new();
    queue.push_back((BTreeMap::new(), init));
    let mut visited = HashSet::new();
    let mut outcomes = BTreeSet::new();
    let mut initial_key = BTreeMap::new();
    initial_key.insert(0u8, BTreeSet::<u8>::new());
    // Use explicit visited tuple via custom state serialization to avoid custom Hash on BTreeMap tuple.
    let _ = initial_key;
    visited.insert((BTreeMap::<u32, i32>::new(), vec![(0usize, Vec::<(u32, i32)>::new(), Vec::<i32>::new()); n]));
    while let Some((mem, threads)) = queue.pop_front() {
        if threads.iter().enumerate().all(|(i, t)| t.pc >= programs[i].len()) {
            outcomes.insert(threads.iter().map(|t| t.reads.clone()).collect());
            continue;
        }
        for t in 0..n {
            if threads[t].pc >= programs[t].len() { continue; }
            let mut next = threads.clone();
            let mut next_mem = mem.clone();
            let op = programs[t][next[t].pc];
            let ThreadState { pc, buffer, reads } = &mut next[t];
            step(op, &mut next_mem, buffer, reads, sequential_consistency);
            *pc += 1;
            let key = (
                next_mem.clone(),
                next.iter().map(|x| (x.pc, x.buffer.clone(), x.reads.clone())).collect::<Vec<_>>(),
            );
            if visited.insert(key) {
                queue.push_back((next_mem, next));
            }
        }
        if !sequential_consistency {
            for t in 0..n {
                if threads[t].buffer.is_empty() { continue; }
                let mut next = threads.clone();
                let mut next_mem = mem.clone();
                let (addr, val) = next[t].buffer.remove(0);
                next_mem.insert(addr, val);
                let key = (
                    next_mem.clone(),
                    next.iter().map(|x| (x.pc, x.buffer.clone(), x.reads.clone())).collect::<Vec<_>>(),
                );
                if visited.insert(key) {
                    queue.push_back((next_mem, next));
                }
            }
        }
    }
    outcomes
}

fn sb_program() -> Vec<Vec<Op>> {
    vec![
        vec![Op::Write(1, 1), Op::Read(2)],
        vec![Op::Write(2, 1), Op::Read(1)],
    ]
}

pub fn store_buffering_tso() -> BTreeSet<Vec<Vec<i32>>> { explore_outcomes(&sb_program(), false) }
pub fn store_buffering_sc() -> BTreeSet<Vec<Vec<i32>>> { explore_outcomes(&sb_program(), true) }

pub fn message_passing_tso() -> BTreeSet<Vec<Vec<i32>>> {
    explore_outcomes(&[
        vec![Op::Write(1, 1), Op::Write(2, 1)],
        vec![Op::Read(2), Op::Read(1)],
    ], false)
}
