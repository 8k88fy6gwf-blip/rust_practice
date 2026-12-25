//! Project 35: Incremental Computation Engine (Salsa-Style)
//!
//! Implement a demand-driven memoization engine with revision tracking,
//! fine-grained input/query dependencies, and early cutoff when a recomputed
//! query returns the same value as before.

use std::collections::HashMap;
use std::rc::Rc;

pub type QueryFn = Rc<dyn Fn(&mut QueryCtx<'_>) -> i64>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Dep {
    Input(String),
    Query(String),
}

struct MemoEntry {
    value: i64,
    verified_at: u64,
    changed_at: u64,
    deps: Vec<Dep>,
}

#[derive(Default)]
pub struct Engine {
    revision: u64,
    inputs: HashMap<String, (i64, u64)>, // (value, changed_at)
    queries: HashMap<String, QueryFn>,
    memos: HashMap<String, MemoEntry>,
    recomputes: HashMap<String, usize>,
}

pub struct QueryCtx<'a> {
    engine: &'a mut Engine,
    deps: Vec<Dep>,
}

impl<'a> QueryCtx<'a> {
    pub fn input(&mut self, name: &str) -> i64 {
        todo!()
    }

    pub fn query(&mut self, name: &str) -> i64 {
        todo!()
    }
}

impl Engine {
    pub fn new() -> Self {
        todo!()
    }

    pub fn revision(&self) -> u64 {
        todo!()
    }

    /// Update an input value; bumps the revision counter only when the value changes.
    pub fn set_input(&mut self, name: &str, value: i64) {
        todo!()
    }

    pub fn get_input(&self, name: &str) -> Option<i64> {
        todo!()
    }

    pub fn define_query(&mut self, name: &str, f: impl Fn(&mut QueryCtx<'_>) -> i64 + 'static) {
        todo!()
    }

    /// Evaluate a memoized query, recomputing only if a dependency changed since last check.
    pub fn query(&mut self, name: &str) -> i64 {
        todo!()
    }

    pub fn recompute_count(&self, name: &str) -> usize {
        todo!()
    }
}
