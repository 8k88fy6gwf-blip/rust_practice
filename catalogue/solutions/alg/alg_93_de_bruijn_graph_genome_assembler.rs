//! K-mer counting, de Bruijn graph spectrum construction and unitig/contig
//! extraction via graph compaction for genome assembly.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub fn kmer_counts(sequence: &str, k: usize) -> BTreeMap<String, usize> {
    assert!(k >= 1);
    let bytes = sequence.as_bytes();
    let mut counts = BTreeMap::new();
    if bytes.len() < k { return counts; }
    for i in 0..=bytes.len() - k {
        let kmer = std::str::from_utf8(&bytes[i..i + k]).unwrap().to_string();
        *counts.entry(kmer).or_insert(0) += 1;
    }
    counts
}

pub fn de_bruijn_graph(sequence: &str, k: usize) -> BTreeMap<String, Vec<String>> {
    assert!(k >= 2);
    let bytes = sequence.as_bytes();
    let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    if bytes.len() < k { return BTreeMap::new(); }
    for i in 0..=bytes.len() - k {
        let kmer = std::str::from_utf8(&bytes[i..i + k]).unwrap();
        let u = kmer[..k - 1].to_string();
        let v = kmer[1..].to_string();
        adj.entry(u).or_default().insert(v);
    }
    adj.into_iter().map(|(u, set)| (u, set.into_iter().collect())).collect()
}

pub fn assemble_contigs(sequence: &str, k: usize) -> Vec<String> {
    assert!(k >= 2);
    let bytes = sequence.as_bytes();
    if bytes.len() < k { return Vec::new(); }
    let mut edge_counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for i in 0..=bytes.len() - k {
        let kmer = std::str::from_utf8(&bytes[i..i + k]).unwrap();
        let u = kmer[..k - 1].to_string();
        let v = kmer[1..].to_string();
        *edge_counts.entry((u, v)).or_insert(0) += 1;
    }
    let mut out_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut in_deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut out_deg: BTreeMap<String, usize> = BTreeMap::new();
    for ((u, v), _) in &edge_counts {
        out_adj.entry(u.clone()).or_default().insert(v.clone());
        *out_deg.entry(u.clone()).or_insert(0) += 1;
        *in_deg.entry(v.clone()).or_insert(0) += 1;
    }
    let mut used: HashSet<(String, String)> = HashSet::new();
    let mut contigs: Vec<String> = Vec::new();
    let walk = |start: &str, used: &mut HashSet<(String, String)>, out_adj: &BTreeMap<String, BTreeSet<String>>,
                in_deg: &BTreeMap<String, usize>, out_deg: &BTreeMap<String, usize>| -> Option<String> {
        let mut contig = start.to_string();
        let mut current = start.to_string();
        loop {
            let neighbors = match out_adj.get(&current) { Some(n) => n, None => break };
            if neighbors.len() != 1 { break; }
            let next = neighbors.iter().next().unwrap().clone();
            if used.contains(&(current.clone(), next.clone())) { break; }
            used.insert((current.clone(), next.clone()));
            contig.push(next.chars().last().unwrap());
            current = next;
            let indeg = in_deg.get(&current).copied().unwrap_or(0);
            let outdeg = out_deg.get(&current).copied().unwrap_or(0);
            if !(indeg == 1 && outdeg == 1) { break; }
        }
        if contig.len() >= k { Some(contig) } else { None }
    };
    // Start from unitig boundaries (nodes that are not simple 1-in/1-out).
    let mut boundary: Vec<String> = out_adj.keys()
        .filter(|u| out_deg.get(*u).copied().unwrap_or(0) > 0)
        .filter(|u| !(in_deg.get(*u).copied().unwrap_or(0) == 1 && out_deg.get(*u).copied().unwrap_or(0) == 1))
        .cloned().collect();
    boundary.sort();
    for start in boundary {
        while let Some(_) = out_adj.get(&start) {
            if let Some(neighbor) = out_adj.get(&start).and_then(|n| n.iter().next()) {
                if used.contains(&(start.clone(), neighbor.clone())) { break; }
            } else { break; }
            if let Some(c) = walk(&start, &mut used, &out_adj, &in_deg, &out_deg) {
                contigs.push(c);
            } else { break; }
        }
    }
    // Remaining edges form isolated cycles: walk from the smallest unused edge.
    loop {
        let next_edge = edge_counts.keys().find(|(u, v)| !used.contains(&(u.clone(), v.clone()))).cloned();
        let (u, v) = match next_edge { Some(e) => e, None => break };
        let mut cycle = u.clone();
        let mut current = u.clone();
        loop {
            let neighbors = match out_adj.get(&current) { Some(n) => n, None => break };
            let mut next_opt = None;
            for n in neighbors {
                if !used.contains(&(current.clone(), n.clone())) { next_opt = Some(n.clone()); break; }
            }
            let next = match next_opt { Some(n) => n, None => break };
            used.insert((current.clone(), next.clone()));
            cycle.push(next.chars().last().unwrap());
            current = next;
            if current == u { break; }
        }
        if cycle.len() >= k { contigs.push(cycle); }
    }
    contigs.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
    contigs
}

pub fn kmer_coverage(contigs: &[String], k: usize) -> usize {
    let mut set = HashSet::new();
    for c in contigs {
        for kmer in kmer_counts(c, k).keys() { set.insert(kmer.clone()); }
    }
    set.len()
}

pub fn spectrum_edge_count(sequence: &str, k: usize) -> usize {
    let mut edges = HashSet::new();
    let bytes = sequence.as_bytes();
    if bytes.len() < k || k < 2 { return 0; }
    for i in 0..=bytes.len() - k {
        edges.insert(std::str::from_utf8(&bytes[i..i + k]).unwrap().to_string());
    }
    edges.len()
}

pub fn unused_placeholder() -> HashMap<String, usize> { HashMap::new() }
