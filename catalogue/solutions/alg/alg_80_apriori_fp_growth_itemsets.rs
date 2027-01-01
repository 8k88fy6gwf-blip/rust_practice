//! Apriori candidate generation/pruning, FP-Growth with an FP-tree and
//! conditional pattern bases, and association-rule confidence/lift metrics.

use std::collections::{HashMap, HashSet};

fn support_count(itemset: &[u32], transactions: &[Vec<u32>]) -> usize {
    transactions.iter().filter(|tx| itemset.iter().all(|item| tx.contains(item))).count()
}

fn min_count(min_support: f64, n: usize) -> usize {
    ((min_support * n as f64).ceil() as usize).max(1)
}

fn sort_itemsets(mut v: Vec<(Vec<u32>, usize)>) -> Vec<(Vec<u32>, usize)> {
    v.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
    v
}

pub fn apriori(transactions: &[Vec<u32>], min_support: f64) -> Vec<(Vec<u32>, usize)> {
    if transactions.is_empty() { return Vec::new(); }
    let threshold = min_count(min_support, transactions.len());
    let mut uniq: Vec<u32> = transactions.iter().flatten().copied().collect::<HashSet<_>>().into_iter().collect();
    uniq.sort_unstable();
    let mut current: Vec<Vec<u32>> = Vec::new();
    let mut all: Vec<(Vec<u32>, usize)> = Vec::new();
    for item in uniq {
        let set = vec![item];
        let c = support_count(&set, transactions);
        if c >= threshold { current.push(set.clone()); all.push((set, c)); }
    }
    let mut k = 1usize;
    while !current.is_empty() {
        let mut candidates: HashSet<Vec<u32>> = HashSet::new();
        for i in 0..current.len() {
            for j in i + 1..current.len() {
                if current[i][..k - 1] == current[j][..k - 1] {
                    let mut cand = current[i].clone();
                    cand.push(*current[j].last().unwrap());
                    cand.sort_unstable();
                    candidates.insert(cand);
                }
            }
        }
        let mut next = Vec::new();
        for cand in candidates {
            let c = support_count(&cand, transactions);
            if c >= threshold {
                all.push((cand.clone(), c));
                next.push(cand);
            }
        }
        next.sort();
        current = next;
        k += 1;
    }
    sort_itemsets(all)
}

#[derive(Debug, Clone)]
struct FpNode { item: u32, count: usize, parent: usize, children: Vec<usize> }

fn build_fp_tree(weighted: &[(Vec<u32>, usize)], min: usize) -> (Vec<FpNode>, HashMap<u32, Vec<usize>>) {
    let mut freq: HashMap<u32, usize> = HashMap::new();
    for (pattern, weight) in weighted {
        for &item in pattern { *freq.entry(item).or_insert(0) += *weight; }
    }
    let nodes = vec![FpNode { item: u32::MAX, count: 0, parent: 0, children: Vec::new() }];
    let mut header: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut nodes = nodes;
    for (pattern, weight) in weighted {
        let mut items: Vec<u32> = pattern.iter().copied()
            .filter(|i| freq.get(i).copied().unwrap_or(0) >= min)
            .collect();
        items.sort_by(|a, b| freq[b].cmp(&freq[a]).then(a.cmp(b)));
        items.dedup();
        let mut cur = 0usize;
        for item in items {
            let existing = nodes[cur].children.iter().copied().find(|&c| nodes[c].item == item);
            if let Some(child) = existing {
                cur = child;
            } else {
                let idx = nodes.len();
                nodes.push(FpNode { item, count: 0, parent: cur, children: Vec::new() });
                nodes[cur].children.push(idx);
                header.entry(item).or_default().push(idx);
                cur = idx;
            }
            nodes[cur].count += *weight;
        }
    }
    (nodes, header)
}

fn mine_fp(
    nodes: &[FpNode], header: &HashMap<u32, Vec<usize>>, prefix: &[u32], min: usize,
    out: &mut Vec<(Vec<u32>, usize)>,
) {
    let mut items: Vec<u32> = header.keys().copied().collect();
    items.sort_unstable();
    for item in items {
        let ids = &header[&item];
        let support: usize = ids.iter().map(|&i| nodes[i].count).sum();
        if support < min { continue; }
        let mut next_prefix = prefix.to_vec();
        next_prefix.push(item);
        let mut key = next_prefix.clone();
        key.sort_unstable();
        out.push((key, support));
        let mut projected: HashMap<Vec<u32>, usize> = HashMap::new();
        for &nid in ids {
            let mut path = Vec::new();
            let mut p = nodes[nid].parent;
            while p != 0 {
                path.push(nodes[p].item);
                p = nodes[p].parent;
            }
            if !path.is_empty() { *projected.entry(path).or_insert(0) += nodes[nid].count; }
        }
        if !projected.is_empty() {
            let weighted: Vec<(Vec<u32>, usize)> = projected.into_iter().collect();
            let (cnodes, cheader) = build_fp_tree(&weighted, min);
            mine_fp(&cnodes, &cheader, &next_prefix, min, out);
        }
    }
}

pub fn fp_growth(transactions: &[Vec<u32>], min_support: f64) -> Vec<(Vec<u32>, usize)> {
    if transactions.is_empty() { return Vec::new(); }
    let min = min_count(min_support, transactions.len());
    let weighted: Vec<(Vec<u32>, usize)> = transactions.iter().cloned().map(|t| (t, 1)).collect();
    let (nodes, header) = build_fp_tree(&weighted, min);
    let mut out = Vec::new();
    mine_fp(&nodes, &header, &[], min, &mut out);
    out.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
    out.dedup_by(|a, b| a.0 == b.0);
    sort_itemsets(out)
}

pub fn rule_confidence_lift(
    antecedent: &[u32], consequent: &[u32], transactions: &[Vec<u32>],
) -> Option<(f64, f64)> {
    let n = transactions.len() as f64;
    if n == 0.0 { return None; }
    let a = support_count(antecedent, transactions) as f64;
    let b = support_count(consequent, transactions) as f64;
    let mut union = antecedent.to_vec();
    for &item in consequent { if !union.contains(&item) { union.push(item); } }
    let ab = support_count(&union, transactions) as f64;
    if a == 0.0 || b == 0.0 { return None; }
    let confidence = ab / a;
    let lift = confidence / (b / n);
    Some((confidence, lift))
}
