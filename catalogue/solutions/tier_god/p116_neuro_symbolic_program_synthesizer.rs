//! Project 116: Neuro-Symbolic Program Synthesizer & E-Graph Equality Prover
//!
//! Pure-`std` e-graph with union-find canonicalization, hashconsing,
//! congruence-closure rebuild, and minimum-cost term extraction.

use std::collections::{HashMap, HashSet};

/// E-class identifier inside an `EGraph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub usize);

/// Expression node stored inside e-classes (children are canonical `Id`s).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ENode {
    Num(i64),
    Var(String),
    Add(Id, Id),
    Mul(Id, Id),
    Shl(Id, Id),
}

/// Compact equivalence graph supporting congruence closure and cost extraction.
pub struct EGraph {
    parents: Vec<usize>,
    classes: Vec<HashSet<ENode>>,
    memo: HashMap<ENode, Id>,
}

impl Default for EGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl EGraph {
    pub fn new() -> Self {
        Self {
            parents: Vec::new(),
            classes: Vec::new(),
            memo: HashMap::new(),
        }
    }

    /// Returns the canonical representative `Id` for `id` with path compression.
    pub fn find(&mut self, id: Id) -> Id {
        let mut x = id.0;
        while self.parents[x] != x {
            let p = self.parents[x];
            self.parents[x] = self.parents[p];
            x = p;
        }
        Id(x)
    }

    fn canonicalize(&mut self, node: ENode) -> ENode {
        match node {
            ENode::Num(n) => ENode::Num(n),
            ENode::Var(s) => ENode::Var(s),
            ENode::Add(a, b) => ENode::Add(self.find(a), self.find(b)),
            ENode::Mul(a, b) => ENode::Mul(self.find(a), self.find(b)),
            ENode::Shl(a, b) => ENode::Shl(self.find(a), self.find(b)),
        }
    }

    /// Inserts `node` (canonicalizing child `Id`s first) and returns its e-class `Id`.
    pub fn add(&mut self, node: ENode) -> Id {
        let canon = self.canonicalize(node);
        if let Some(&id) = self.memo.get(&canon) {
            return self.find(id);
        }
        let id = Id(self.parents.len());
        self.parents.push(id.0);
        let mut set = HashSet::new();
        set.insert(canon.clone());
        self.classes.push(set);
        self.memo.insert(canon, id);
        id
    }

    /// Merges the e-classes containing `a` and `b`, returning the canonical root.
    pub fn union(&mut self, a: Id, b: Id) -> Id {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return ra;
        }
        let (keep, drop_id) = if ra.0 < rb.0 { (ra, rb) } else { (rb, ra) };
        self.parents[drop_id.0] = keep.0;
        let moved = std::mem::take(&mut self.classes[drop_id.0]);
        self.classes[keep.0].extend(moved);
        keep
    }

    /// Restores hashconsing and congruence invariants after unions until fixed point.
    pub fn rebuild(&mut self) {
        loop {
            let mut new_memo: HashMap<ENode, Id> = HashMap::new();
            let mut merges: Vec<(Id, Id)> = Vec::new();
            let mut rebuilt_classes: Vec<HashSet<ENode>> = vec![HashSet::new(); self.classes.len()];

            for i in 0..self.classes.len() {
                let root = self.find(Id(i));
                let nodes: Vec<ENode> = self.classes[i].iter().cloned().collect();
                for node in nodes {
                    let cn = self.canonicalize(node);
                    rebuilt_classes[root.0].insert(cn.clone());
                    if let Some(&existing) = new_memo.get(&cn) {
                        let er = self.find(existing);
                        if er != root {
                            merges.push((er, root));
                        }
                    } else {
                        new_memo.insert(cn, root);
                    }
                }
            }

            self.classes = rebuilt_classes;
            self.memo = new_memo;

            if merges.is_empty() {
                break;
            }
            for (a, b) in merges {
                self.union(a, b);
            }
        }
    }

    /// Returns `true` if `a` and `b` belong to the same e-class.
    pub fn equiv(&mut self, a: Id, b: Id) -> bool {
        self.find(a) == self.find(b)
    }

    /// Returns the number of distinct active e-classes.
    pub fn class_count(&mut self) -> usize {
        let mut roots = HashSet::new();
        for i in 0..self.parents.len() {
            roots.insert(self.find(Id(i)));
        }
        roots.len()
    }

    /// Extracts the lowest-cost `(cost, formatted_expr)` reachable from `id`
    /// using operator costs: `Num=1, Var=1, Shl=2, Add=3, Mul=10`.
    pub fn extract_min_cost(&mut self, id: Id) -> Option<(usize, String)> {
        self.rebuild();
        let mut best: HashMap<Id, (usize, String)> = HashMap::new();

        loop {
            let mut changed = false;
            for i in 0..self.classes.len() {
                let root = self.find(Id(i));
                if root.0 != i {
                    continue;
                }
                for node in &self.classes[i] {
                    let candidate = match node {
                        ENode::Num(n) => Some((1, n.to_string())),
                        ENode::Var(s) => Some((1, s.clone())),
                        ENode::Add(a, b) => match (best.get(a), best.get(b)) {
                            (Some((ca, sa)), Some((cb, sb))) => {
                                Some((3 + ca + cb, format!("(+ {sa} {sb})")))
                            }
                            _ => None,
                        },
                        ENode::Shl(a, b) => match (best.get(a), best.get(b)) {
                            (Some((ca, sa)), Some((cb, sb))) => {
                                Some((2 + ca + cb, format!("(<< {sa} {sb})")))
                            }
                            _ => None,
                        },
                        ENode::Mul(a, b) => match (best.get(a), best.get(b)) {
                            (Some((ca, sa)), Some((cb, sb))) => {
                                Some((10 + ca + cb, format!("(* {sa} {sb})")))
                            }
                            _ => None,
                        },
                    };
                    if let Some((cost, text)) = candidate {
                        let better = best
                            .get(&root)
                            .map_or(true, |(cur_cost, _)| cost < *cur_cost);
                        if better {
                            best.insert(root, (cost, text));
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let target = self.find(id);
        best.remove(&target)
    }
}
