//! Starter for CRDTs: G-Counter, PN-Counter, LWW-Register, OR-Set.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GCounter { pub counts: BTreeMap<String, u64> }
impl GCounter {
    pub fn new() -> Self { todo!() }
    pub fn increment(&mut self, replica: &str, delta: u64) { todo!() }
    pub fn value(&self) -> u64 { todo!() }
    pub fn merge(&mut self, other: &GCounter) { todo!() }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PnCounter { pub pos: GCounter, pub neg: GCounter }
impl PnCounter {
    pub fn new() -> Self { todo!() }
    pub fn increment(&mut self, replica: &str, delta: u64) { todo!() }
    pub fn decrement(&mut self, replica: &str, delta: u64) { todo!() }
    pub fn value(&self) -> i64 { todo!() }
    pub fn merge(&mut self, other: &PnCounter) { todo!() }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LwwRegister { pub value: i64, pub ts: u64, pub replica: String }
impl LwwRegister {
    pub fn new(value: i64, ts: u64, replica: &str) -> Self { todo!() }
    pub fn assign(&mut self, value: i64, ts: u64, replica: &str) { todo!() }
    pub fn merge(&mut self, other: &LwwRegister) { todo!() }
    pub fn read(&self) -> i64 { todo!() }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrSet { pub adds: BTreeMap<String, BTreeSet<String>>, pub removes: BTreeMap<String, BTreeSet<String>> }
impl OrSet {
    pub fn new() -> Self { todo!() }
    pub fn add(&mut self, element: &str, tag: &str) { todo!() }
    pub fn remove(&mut self, element: &str) -> usize { todo!() }
    pub fn contains(&self, element: &str) -> bool { todo!() }
    pub fn elements(&self) -> BTreeSet<String> { todo!() }
    pub fn merge(&mut self, other: &OrSet) { todo!() }
}
