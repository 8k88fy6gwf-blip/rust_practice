//! UPGMA (average linkage) and Saitou-Nei neighbor-joining tree construction
//! with branch lengths and Newick serialization.

#[derive(Debug, Clone, PartialEq)]
pub enum PhyloTree {
    Leaf(String),
    Internal { children: Vec<(f64, PhyloTree)> },
}

impl PhyloTree {
    pub fn leaf(name: &str) -> Self { PhyloTree::Leaf(name.to_string()) }
    pub fn internal(children: Vec<(f64, PhyloTree)>) -> Self { PhyloTree::Internal { children } }
    pub fn newick(&self) -> String {
        let mut s = self.newick_body();
        s.push(';');
        s
    }
    fn newick_body(&self) -> String {
        match self {
            PhyloTree::Leaf(name) => name.clone(),
            PhyloTree::Internal { children } => {
                let inner: Vec<String> = children.iter()
                    .map(|(len, tree)| format!("{}:{:.6}", tree.newick_body(), len))
                    .collect();
                format!("({})", inner.join(","))
            }
        }
    }
    pub fn total_branch_length(&self) -> f64 {
        match self {
            PhyloTree::Leaf(_) => 0.0,
            PhyloTree::Internal { children } => children.iter()
                .map(|(len, tree)| len + tree.total_branch_length()).sum(),
        }
    }
    pub fn leaf_names(&self) -> Vec<String> {
        let mut out = Vec::new();
        fn rec(t: &PhyloTree, out: &mut Vec<String>) {
            match t {
                PhyloTree::Leaf(name) => out.push(name.clone()),
                PhyloTree::Internal { children } => for (_, c) in children { rec(c, out); },
            }
        }
        rec(self, &mut out);
        out
    }
}

fn validate(names: &[String], dist: &[Vec<f64>]) {
    assert_eq!(names.len(), dist.len());
    assert!(dist.iter().all(|r| r.len() == names.len()));
    assert!(!names.is_empty());
}

pub fn upgma(names: &[String], dist: &[Vec<f64>]) -> PhyloTree {
    validate(names, dist);
    let n = names.len();
    if n == 1 { return PhyloTree::leaf(&names[0]); }
    let mut trees: Vec<PhyloTree> = names.iter().map(|s| PhyloTree::leaf(s)).collect();
    let mut sizes: Vec<usize> = vec![1; n];
    let mut d: Vec<Vec<f64>> = dist.to_vec();
    while trees.len() > 1 {
        let m = trees.len();
        let mut bi = 0;
        let mut bj = 1;
        let mut best = f64::INFINITY;
        for i in 0..m {
            for j in i + 1..m {
                let dij = d[i][j];
                if dij < best { best = dij; bi = i; bj = j; }
            }
        }
        let si = sizes[bi];
        let sj = sizes[bj];
        let branch = d[bi][bj] / 2.0;
        let node = PhyloTree::internal(vec![
            (branch, trees[bi].clone()),
            (branch, trees[bj].clone()),
        ]);
        let mut new_trees = Vec::with_capacity(m - 1);
        let mut new_sizes = Vec::with_capacity(m - 1);
        let mut new_d = vec![vec![0.0; m - 1]; m - 1];
        let mut new_dist_pairs: Vec<(usize, usize, f64)> = Vec::new();
        let new_active: Vec<usize> = (0..m).filter(|&i| i != bj).collect();
        for &orig in &new_active {
            new_trees.push(if orig == bi { node.clone() } else { trees[orig].clone() });
            new_sizes.push(if orig == bi { si + sj } else { sizes[orig] });
        }
        for (a, &oa) in new_active.iter().enumerate() {
            for (b, &ob) in new_active.iter().enumerate().skip(a + 1) {
                let val = if oa == bi {
                    (si as f64 * d[bi][ob] + sj as f64 * d[bj][ob]) / (si + sj) as f64
                } else if ob == bi {
                    (si as f64 * d[oa][bi] + sj as f64 * d[oa][bj]) / (si + sj) as f64
                } else {
                    d[oa][ob]
                };
                new_dist_pairs.push((a, b, val));
            }
        }
        for (a, b, val) in new_dist_pairs {
            new_d[a][b] = val;
            new_d[b][a] = val;
        }
        trees = new_trees;
        sizes = new_sizes;
        d = new_d;
    }
    trees.pop().unwrap()
}

pub fn neighbor_joining(names: &[String], dist: &[Vec<f64>]) -> PhyloTree {
    validate(names, dist);
    let n = names.len();
    if n == 1 { return PhyloTree::leaf(&names[0]); }
    let mut trees: Vec<PhyloTree> = names.iter().map(|s| PhyloTree::leaf(s)).collect();
    let mut d: Vec<Vec<f64>> = dist.to_vec();
    while trees.len() > 2 {
        let m = trees.len();
        let r: Vec<f64> = (0..m).map(|i| (0..m).map(|j| d[i][j]).sum()).collect();
        let mut bi = 0;
        let mut bj = 1;
        let mut best_q = f64::INFINITY;
        for i in 0..m {
            for j in i + 1..m {
                let q = (m as f64 - 2.0) * d[i][j] - r[i] - r[j];
                if q < best_q { best_q = q; bi = i; bj = j; }
            }
        }
        let dij = d[bi][bj];
        let li = 0.5 * dij + (r[bi] - r[bj]) / (2.0 * (m as f64 - 2.0));
        let lj = dij - li;
        let node = PhyloTree::internal(vec![(li, trees[bi].clone()), (lj, trees[bj].clone())]);
        let mut new_trees = Vec::new();
        let mut new_d = vec![vec![0.0; m - 1]; m - 1];
        let new_active: Vec<usize> = (0..m).filter(|&i| i != bj).collect();
        // Place merged node at position corresponding to bi in new_active.
        let mut merged_pos = 0usize;
        for (idx, &orig) in new_active.iter().enumerate() {
            if orig == bi {
                merged_pos = idx;
                new_trees.push(node.clone());
            } else {
                new_trees.push(trees[orig].clone());
            }
        }
        let mut pairs = Vec::new();
        for a in 0..new_active.len() {
            for b in a + 1..new_active.len() {
                let oa = new_active[a];
                let ob = new_active[b];
                let val = if oa == bi || ob == bi {
                    let other = if oa == bi { ob } else { oa };
                    0.5 * (d[bi][other] + d[bj][other] - dij)
                } else {
                    d[oa][ob]
                };
                pairs.push((a, b, val));
            }
        }
        for (a, b, val) in pairs { new_d[a][b] = val; new_d[b][a] = val; }
        let _ = merged_pos;
        trees = new_trees;
        d = new_d;
    }
    if trees.len() == 1 { return trees.pop().unwrap(); }
    let branch = d[0][1] / 2.0;
    PhyloTree::internal(vec![(branch, trees[0].clone()), (branch, trees[1].clone())])
}
