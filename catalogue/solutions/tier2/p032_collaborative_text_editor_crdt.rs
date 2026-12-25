//! Project 32: Collaborative Text Editor (CRDT & Rope)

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
        Self {
            site,
            clock: 0,
            nodes: BTreeMap::new(),
            tombstones: BTreeSet::new(),
        }
    }

    fn next_stamp(&mut self) -> Stamp {
        self.clock += 1;
        Stamp {
            lamport: self.clock,
            site: self.site,
        }
    }

    fn ordered_nodes(&self) -> Vec<(Stamp, char)> {
        let mut children: BTreeMap<Option<Stamp>, Vec<Stamp>> = BTreeMap::new();
        for (&id, &(after, _)) in &self.nodes {
            children.entry(after).or_default().push(id);
        }
        // Order siblings descending by Stamp for deterministic RGA tie-breaking.
        for list in children.values_mut() {
            list.sort_by(|a, b| b.cmp(a));
        }
        let mut out = Vec::with_capacity(self.nodes.len());
        let mut stack: Vec<Stamp> = Vec::new();
        if let Some(roots) = children.get(&None) {
            for &id in roots.iter().rev() {
                stack.push(id);
            }
        }
        while let Some(id) = stack.pop() {
            let ch = self.nodes[&id].1;
            out.push((id, ch));
            if let Some(kids) = children.get(&Some(id)) {
                for &kid in kids.iter().rev() {
                    stack.push(kid);
                }
            }
        }
        out
    }

    fn visible_stamps(&self) -> Vec<(Stamp, char)> {
        self.ordered_nodes()
            .into_iter()
            .filter(|(id, _)| !self.tombstones.contains(id))
            .collect()
    }

    pub fn local_insert(&mut self, pos: usize, ch: char) -> CrdtOp {
        let vis = self.visible_stamps();
        let after = if pos == 0 {
            None
        } else {
            let idx = pos.min(vis.len()) - 1;
            Some(vis[idx].0)
        };
        let id = self.next_stamp();
        let op = CrdtOp::Insert { id, after, ch };
        self.apply(op);
        op
    }

    pub fn local_delete(&mut self, pos: usize) -> Option<CrdtOp> {
        let vis = self.visible_stamps();
        let &(target, _) = vis.get(pos)?;
        let op = CrdtOp::Delete { target };
        self.apply(op);
        Some(op)
    }

    pub fn apply(&mut self, op: CrdtOp) {
        match op {
            CrdtOp::Insert { id, after, ch } => {
                self.clock = self.clock.max(id.lamport);
                self.nodes.entry(id).or_insert((after, ch));
            }
            CrdtOp::Delete { target } => {
                self.tombstones.insert(target);
            }
        }
    }

    pub fn merge(&mut self, other: &RgaDoc) {
        self.clock = self.clock.max(other.clock);
        for (&id, &val) in &other.nodes {
            self.nodes.entry(id).or_insert(val);
        }
        for &t in &other.tombstones {
            self.tombstones.insert(t);
        }
    }

    pub fn text(&self) -> String {
        self.visible_stamps().into_iter().map(|(_, c)| c).collect()
    }
}
