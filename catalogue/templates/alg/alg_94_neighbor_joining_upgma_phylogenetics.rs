//! Starter for UPGMA and neighbor-joining phylogenetics.

#[derive(Debug, Clone, PartialEq)]
pub enum PhyloTree {
    Leaf(String),
    Internal { children: Vec<(f64, PhyloTree)> },
}
impl PhyloTree {
    pub fn leaf(name: &str) -> Self { todo!() }
    pub fn internal(children: Vec<(f64, PhyloTree)>) -> Self { todo!() }
    pub fn newick(&self) -> String { todo!() }
    pub fn total_branch_length(&self) -> f64 { todo!() }
    pub fn leaf_names(&self) -> Vec<String> { todo!() }
}
pub fn upgma(names: &[String], dist: &[Vec<f64>]) -> PhyloTree { todo!() }
pub fn neighbor_joining(names: &[String], dist: &[Vec<f64>]) -> PhyloTree { todo!() }
