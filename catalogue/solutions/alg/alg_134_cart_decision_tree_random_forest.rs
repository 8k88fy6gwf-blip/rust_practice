//! CART classification tree with Gini impurity and a bootstrap/feature-bagged forest.

#[derive(Debug, Clone)]
pub enum TreeNode {
    Leaf { class: usize },
    Split { feature: usize, threshold: f64, left: Box<TreeNode>, right: Box<TreeNode> },
}

#[derive(Debug, Clone)]
pub struct DecisionTree { pub root: TreeNode, pub features: Vec<usize> }

fn majority(y: &[usize], idx: &[usize], classes: usize) -> (usize, f64) {
    let mut counts = vec![0usize; classes];
    for &i in idx { counts[y[i]] += 1; }
    let mut best = 0;
    for c in 1..classes { if counts[c] > counts[best] { best = c; } }
    let n = idx.len() as f64;
    let gini = 1.0 - counts.iter().map(|&c| { let p = c as f64 / n; p * p }).sum::<f64>();
    (best, gini)
}

fn gini_counts(counts: &[usize], n: usize) -> f64 {
    if n == 0 { return 0.0; }
    let nf = n as f64;
    1.0 - counts.iter().map(|&c| { let p = c as f64 / nf; p * p }).sum::<f64>()
}

fn build(x: &[Vec<f64>], y: &[usize], idx: &[usize], depth: usize, max_depth: usize,
         min_leaf: usize, features: &[usize], classes: usize) -> TreeNode {
    let (maj, parent_gini) = majority(y, idx, classes);
    if depth >= max_depth || idx.len() < 2 * min_leaf || parent_gini <= 1e-12 {
        return TreeNode::Leaf { class: maj };
    }
    let mut best_feature = 0usize;
    let mut best_threshold = 0.0f64;
    let mut best_gain = 0.0f64;
    let total = idx.len() as f64;
    for &f in features {
        let mut vals: Vec<f64> = idx.iter().map(|&i| x[i][f]).collect();
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        vals.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        for w in vals.windows(2) {
            let th = 0.5 * (w[0] + w[1]);
            let mut left_counts = vec![0usize; classes];
            let mut right_counts = vec![0usize; classes];
            let mut ln = 0usize;
            for &i in idx {
                if x[i][f] <= th { left_counts[y[i]] += 1; ln += 1; }
                else { right_counts[y[i]] += 1; }
            }
            let rn = idx.len() - ln;
            if ln < min_leaf || rn < min_leaf { continue; }
            let weighted = (ln as f64 / total) * gini_counts(&left_counts, ln)
                + (rn as f64 / total) * gini_counts(&right_counts, rn);
            let gain = parent_gini - weighted;
            if gain > best_gain + 1e-12 {
                best_gain = gain;
                best_feature = f;
                best_threshold = th;
            }
        }
    }
    if best_gain <= 1e-12 {
        return TreeNode::Leaf { class: maj };
    }
    let mut left = Vec::new();
    let mut right = Vec::new();
    for &i in idx {
        if x[i][best_feature] <= best_threshold { left.push(i); } else { right.push(i); }
    }
    TreeNode::Split {
        feature: best_feature,
        threshold: best_threshold,
        left: Box::new(build(x, y, &left, depth + 1, max_depth, min_leaf, features, classes)),
        right: Box::new(build(x, y, &right, depth + 1, max_depth, min_leaf, features, classes)),
    }
}

fn predict_node(node: &TreeNode, point: &[f64]) -> usize {
    match node {
        TreeNode::Leaf { class } => *class,
        TreeNode::Split { feature, threshold, left, right } => {
            if point[*feature] <= *threshold { predict_node(left, point) } else { predict_node(right, point) }
        }
    }
}

impl DecisionTree {
    pub fn fit(x: &[Vec<f64>], y: &[usize], max_depth: usize, min_leaf: usize) -> Self {
        assert!(!x.is_empty() && x.len() == y.len());
        let d = x[0].len();
        let features: Vec<usize> = (0..d).collect();
        let classes = y.iter().copied().max().unwrap_or(0) + 1;
        let idx: Vec<usize> = (0..x.len()).collect();
        let root = build(x, y, &idx, 0, max_depth, min_leaf.max(1), &features, classes);
        Self { root, features }
    }
    pub fn fit_with_features(x: &[Vec<f64>], y: &[usize], max_depth: usize, min_leaf: usize, features: &[usize]) -> Self {
        assert!(!x.is_empty() && x.len() == y.len() && !features.is_empty());
        let classes = y.iter().copied().max().unwrap_or(0) + 1;
        let idx: Vec<usize> = (0..x.len()).collect();
        let root = build(x, y, &idx, 0, max_depth, min_leaf.max(1), features, classes);
        Self { root, features: features.to_vec() }
    }
    pub fn predict(&self, point: &[f64]) -> usize { predict_node(&self.root, point) }
    pub fn depth(&self) -> usize {
        fn rec(n: &TreeNode) -> usize {
            match n { TreeNode::Leaf { .. } => 0, TreeNode::Split { left, right, .. } => 1 + rec(left).max(rec(right)) }
        }
        rec(&self.root)
    }
}

#[derive(Debug, Clone)]
pub struct RandomForest { pub trees: Vec<DecisionTree>, pub classes: usize }

#[derive(Debug, Clone)]
struct Lcg { state: u64 }
impl Lcg {
    fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) | 1 } }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
}

impl RandomForest {
    pub fn fit(x: &[Vec<f64>], y: &[usize], n_trees: usize, max_depth: usize, seed: u64) -> Self {
        assert!(!x.is_empty() && x.len() == y.len() && n_trees > 0);
        let n = x.len();
        let d = x[0].len();
        let classes = y.iter().copied().max().unwrap_or(0) + 1;
        let fcount = ((d as f64).sqrt().ceil() as usize).max(1).min(d);
        let mut rng = Lcg::new(seed);
        let mut trees = Vec::with_capacity(n_trees);
        for _ in 0..n_trees {
            let mut boot = Vec::with_capacity(n);
            for _ in 0..n { boot.push((rng.next() as usize) % n); }
            let mut all_features: Vec<usize> = (0..d).collect();
            for i in (1..d).rev() {
                let j = (rng.next() as usize) % (i + 1);
                all_features.swap(i, j);
            }
            let features: Vec<usize> = all_features[..fcount].to_vec();
            let root = build(x, y, &boot, 0, max_depth, 1, &features, classes);
            trees.push(DecisionTree { root, features });
        }
        Self { trees, classes }
    }
    pub fn predict(&self, point: &[f64]) -> usize {
        let mut votes = vec![0usize; self.classes];
        for t in &self.trees { votes[t.predict(point)] += 1; }
        let mut best = 0;
        for c in 1..self.classes { if votes[c] > votes[best] { best = c; } }
        best
    }
    pub fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 {
        if y.is_empty() { return 0.0; }
        let correct = x.iter().zip(y).filter(|(p, &label)| self.predict(p) == label).count();
        correct as f64 / y.len() as f64
    }
}
