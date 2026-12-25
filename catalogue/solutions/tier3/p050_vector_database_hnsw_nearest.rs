//! Project 50: Vector Database & HNSW Nearest-Neighbor Index

use std::collections::HashSet;

/// Computes cosine similarity between two equal-length vectors.
/// Returns `0.0` if either vector has zero magnitude.
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "vector dimensions must match");
    let mut dot = 0.0_f32;
    let mut na = 0.0_f32;
    let mut nb = 0.0_f32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    let denom = (na * nb).sqrt();
    if denom == 0.0 {
        0.0
    } else {
        dot / denom
    }
}

/// Computes squared Euclidean (L2) distance between two equal-length vectors.
pub fn l2_distance_sq(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "vector dimensions must match");
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            let d = x - y;
            d * d
        })
        .sum()
}

/// Single navigable graph layer holding embeddings and adjacency lists.
#[derive(Debug, Clone)]
pub struct HnswLayer {
    pub vectors: Vec<Vec<f32>>,
    pub neighbors: Vec<Vec<usize>>,
}

/// Greedy descent maximizing cosine similarity from `entry` to a local optimum.
pub fn greedy_search_layer(layer: &HnswLayer, query: &[f32], entry: usize) -> (usize, f32) {
    let mut current = entry;
    let mut best_sim = cosine_similarity(&layer.vectors[current], query);
    loop {
        let mut improved = false;
        for &nb in &layer.neighbors[current] {
            let sim = cosine_similarity(&layer.vectors[nb], query);
            if sim > best_sim {
                best_sim = sim;
                current = nb;
                improved = true;
            }
        }
        if !improved {
            return (current, best_sim);
        }
    }
}

/// Beam search exploring up to `ef` best candidates and returning top `k`
/// `(node_id, cosine_similarity)` pairs sorted descending by similarity.
pub fn search_top_k(
    layer: &HnswLayer,
    query: &[f32],
    entry: usize,
    ef: usize,
    k: usize,
) -> Vec<(usize, f32)> {
    let ef = ef.max(k).max(1);
    let mut visited = HashSet::new();
    visited.insert(entry);
    let entry_sim = cosine_similarity(&layer.vectors[entry], query);
    let mut candidates = vec![(entry, entry_sim)];
    let mut results = vec![(entry, entry_sim)];

    while let Some((cur_id, cur_sim)) = {
        candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        candidates.pop()
    } {
        results.sort_by(|a, b| b.1.total_cmp(&a.1));
        let worst_res = results.last().unwrap().1;
        if results.len() >= ef && cur_sim < worst_res {
            break;
        }
        for &nb in &layer.neighbors[cur_id] {
            if visited.insert(nb) {
                let sim = cosine_similarity(&layer.vectors[nb], query);
                let worst = results.last().unwrap().1;
                if results.len() < ef || sim > worst {
                    candidates.push((nb, sim));
                    results.push((nb, sim));
                    results.sort_by(|a, b| b.1.total_cmp(&a.1));
                    if results.len() > ef {
                        results.pop();
                    }
                }
            }
        }
    }
    results.sort_by(|a, b| b.1.total_cmp(&a.1));
    results.truncate(k);
    results
}
