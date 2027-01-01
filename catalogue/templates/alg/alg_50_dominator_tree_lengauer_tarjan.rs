//! Starter for immediate dominators and dominance frontiers.

#[derive(Debug, Clone)]
pub struct DominatorTree {
    n: usize,
    root: usize,
    idom: Vec<Option<usize>>,
    reachable: Vec<bool>,
}

impl DominatorTree {
    pub fn new(n: usize, edges: &[(usize, usize)], root: usize) -> Self { todo!() }
    pub fn immediate_dominator(&self, v: usize) -> Option<usize> { todo!() }
    pub fn is_reachable(&self, v: usize) -> bool { todo!() }
    pub fn idom_vec(&self) -> Vec<Option<usize>> { todo!() }
    pub fn dominates(&self, a: usize, b: usize) -> bool { todo!() }
    pub fn dominators(&self, b: usize) -> Vec<usize> { todo!() }
    pub fn dominance_frontier(&self, edges: &[(usize, usize)]) -> Vec<Vec<usize>> { todo!() }
}
