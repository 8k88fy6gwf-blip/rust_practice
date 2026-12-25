//! Project 32: Collaborative Text Editor (CRDT & Rope)
//!
//! Implement a sequence CRDT (RGA-style with Lamport timestamps and site-ID
//! tie-breaking) that converges to the exact same text regardless of operation
//! delivery order or duplicate delivery.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp {
    pub lamport: u64,
    pub site: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrdtOp {
    Insert {
        id: Stamp,
        after: Option<Stamp>,
        ch: char,
    },
    Delete {
        target: Stamp,
    },
}

#[derive(Debug, Clone)]
pub struct RgaDoc {
    site: u32,
    clock: u64,
    nodes: BTreeMap<Stamp, (Option<Stamp>, char)>,
    tombstones: BTreeSet<Stamp>,
}

impl RgaDoc {
    pub fn new(site: u32) -> Self {
        todo!()
    }

    /// Insert `ch` locally at visible character index `pos` and return the broadcast op.
    pub fn local_insert(&mut self, pos: usize, ch: char) -> CrdtOp {
        todo!()
    }

    /// Delete the character locally at visible index `pos`, returning the broadcast op if in bounds.
    pub fn local_delete(&mut self, pos: usize) -> Option<CrdtOp> {
        todo!()
    }

    /// Apply a remote or local operation idempotently (safe under reordering and duplication).
    pub fn apply(&mut self, op: CrdtOp) {
        todo!()
    }

    /// Merge all state from `other` into `self` (commutative, associative, idempotent).
    pub fn merge(&mut self, other: &RgaDoc) {
        todo!()
    }

    /// Render the current visible document text.
    pub fn text(&self) -> String {
        todo!()
    }
}
