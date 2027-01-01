//! Starter for Fitch parsimony and bootstrap.

#[derive(Debug, Clone, PartialEq)]
pub enum Clade { Leaf(usize), Internal(Box<Clade>, Box<Clade>) }
pub fn fitch_score(tree: &Clade, site_states: &[u8]) -> usize { todo!() }
pub fn fitch_root_set(tree: &Clade, site_states: &[u8]) -> std::collections::BTreeSet<u8> { todo!() }
pub fn parsimony_score(tree: &Clade, alignment: &[Vec<u8>]) -> usize { todo!() }
pub fn fitch_split_sets(tree: &Clade) -> Vec<std::collections::BTreeSet<usize>> { todo!() }
pub fn bootstrap_parsimony_scores(tree: &Clade, alignment: &[Vec<u8>], replicates: usize, seed: u64) -> Vec<usize> { todo!() }
