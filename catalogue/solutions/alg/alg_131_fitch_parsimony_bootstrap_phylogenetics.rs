//! Fitch parsimony scoring on rooted binary trees and bootstrap site resampling.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Clade {
    Leaf(usize),
    Internal(Box<Clade>, Box<Clade>),
}

fn fitch_rec(tree: &Clade, states: &[u8]) -> (BTreeSet<u8>, usize) {
    match tree {
        Clade::Leaf(taxon) => {
            let mut set = BTreeSet::new();
            set.insert(states[*taxon]);
            (set, 0)
        }
        Clade::Internal(left, right) => {
            let (lset, lcost) = fitch_rec(left, states);
            let (rset, rcost) = fitch_rec(right, states);
            let inter: BTreeSet<u8> = lset.intersection(&rset).copied().collect();
            if inter.is_empty() {
                (lset.union(&rset).copied().collect(), lcost + rcost + 1)
            } else {
                (inter, lcost + rcost)
            }
        }
    }
}

pub fn fitch_score(tree: &Clade, site_states: &[u8]) -> usize { fitch_rec(tree, site_states).1 }
pub fn fitch_root_set(tree: &Clade, site_states: &[u8]) -> BTreeSet<u8> { fitch_rec(tree, site_states).0 }

fn site_states(alignment: &[Vec<u8>], site: usize) -> Vec<u8> {
    alignment.iter().map(|row| row[site]).collect()
}

pub fn parsimony_score(tree: &Clade, alignment: &[Vec<u8>]) -> usize {
    if alignment.is_empty() || alignment[0].is_empty() { return 0; }
    let n_sites = alignment[0].len();
    (0..n_sites).map(|s| fitch_score(tree, &site_states(alignment, s))).sum()
}

pub fn fitch_split_sets(tree: &Clade) -> Vec<BTreeSet<usize>> {
    fn rec(t: &Clade, out: &mut Vec<BTreeSet<usize>>) -> BTreeSet<usize> {
        match t {
            Clade::Leaf(i) => { let mut s = BTreeSet::new(); s.insert(*i); s }
            Clade::Internal(a, b) => {
                let sa = rec(a, out);
                let sb = rec(b, out);
                let mut union = sa.clone();
                union.extend(sb);
                if union.len() > 1 { out.push(union.clone()); }
                union
            }
        }
    }
    let mut out = Vec::new();
    rec(tree, &mut out);
    out.sort_by_key(|s| (s.len(), s.iter().copied().collect::<Vec<_>>()));
    out
}

#[derive(Debug, Clone)]
struct Lcg { state: u64 }
impl Lcg {
    fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) } }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
}

/// Resamples alignment columns with replacement and returns parsimony scores.
pub fn bootstrap_parsimony_scores(
    tree: &Clade, alignment: &[Vec<u8>], replicates: usize, seed: u64,
) -> Vec<usize> {
    if alignment.is_empty() || alignment[0].is_empty() { return vec![0; replicates]; }
    let n_sites = alignment[0].len();
    let column_scores: Vec<usize> = (0..n_sites)
        .map(|s| fitch_score(tree, &site_states(alignment, s))).collect();
    let mut rng = Lcg::new(seed);
    let mut out = Vec::with_capacity(replicates);
    for _ in 0..replicates {
        let mut total = 0usize;
        for _ in 0..n_sites {
            let site = (rng.next() as usize) % n_sites;
            total += column_scores[site];
        }
        out.push(total);
    }
    out
}
