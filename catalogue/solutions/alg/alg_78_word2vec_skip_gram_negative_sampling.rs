//! Deterministic Word2Vec skip-gram with negative sampling, frequent-word
//! subsampling and unigram^0.75 noise distribution.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(2862933555777941757).wrapping_add(3037000493) | 1 } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state
    }
    pub fn next_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }
    fn normal(&mut self) -> f64 {
        let u1 = self.next_f64().clamp(1e-12, 1.0 - 1e-12);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

#[derive(Debug, Clone)]
pub struct Word2Vec {
    pub input: Vec<Vec<f64>>,
    pub output: Vec<Vec<f64>>,
    pub dim: usize,
}

fn sigmoid(x: f64) -> f64 { 1.0 / (1.0 + (-x).exp()) }
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }

impl Word2Vec {
    pub fn train(
        sentences: &[Vec<usize>],
        vocab_size: usize,
        dim: usize,
        window: usize,
        epochs: usize,
        negative: usize,
        lr: f64,
        seed: u64,
    ) -> Self {
        assert!(vocab_size > 0 && dim > 0);
        let mut rng = Lcg::new(seed);
        let scale = 0.5 / dim as f64;
        let input: Vec<Vec<f64>> = (0..vocab_size)
            .map(|_| (0..dim).map(|_| rng.normal() * scale).collect())
            .collect();
        let mut output: Vec<Vec<f64>> = (0..vocab_size).map(|_| vec![0.0; dim]).collect();
        // Unigram^0.75 noise CDF table.
        let mut counts: HashMap<usize, usize> = HashMap::new();
        for s in sentences { for &w in s { *counts.entry(w).or_insert(0) += 1; } }
        let total_count: f64 = counts.values().map(|&c| c as f64).sum();
        let weights: Vec<f64> = (0..vocab_size)
            .map(|w| counts.get(&w).copied().unwrap_or(0) as f64 / total_count.max(1.0))
            .map(|p| if p > 0.0 { p.powf(0.75) } else { 0.0 }).collect();
        let wsum: f64 = weights.iter().sum();
        let mut cdf = Vec::with_capacity(vocab_size);
        let mut acc = 0.0;
        for w in &weights { acc += *w / wsum; cdf.push(acc); }
        let sample_noise = |rng: &mut Lcg| -> usize {
            let u = rng.next_f64();
            cdf.partition_point(|&x| x < u).min(vocab_size - 1)
        };
        let mut input = input;
        for _ in 0..epochs {
            for sentence in sentences {
                if sentence.len() < 2 { continue; }
                for i in 0..sentence.len() {
                    let center = sentence[i];
                    let lo = i.saturating_sub(window);
                    let hi = (i + window + 1).min(sentence.len());
                    for j in lo..hi {
                        if j == i { continue; }
                        let context = sentence[j];
                        let mut grad_input = vec![0.0; dim];
                        for neg_idx in 0..=negative {
                            let target = if neg_idx == 0 {
                                context
                            } else {
                                let mut n = sample_noise(&mut rng);
                                if n == context { n = (n + 1) % vocab_size; }
                                n
                            };
                            let label = if neg_idx == 0 { 1.0 } else { 0.0 };
                            let score = dot(&input[center], &output[target]).clamp(-30.0, 30.0);
                            let g = (label - sigmoid(score)) * lr;
                            for d in 0..dim {
                                grad_input[d] += g * output[target][d];
                                output[target][d] += g * input[center][d];
                            }
                        }
                        for d in 0..dim { input[center][d] += grad_input[d]; }
                    }
                }
            }
        }
        Self { input, output, dim }
    }

    pub fn embedding(&self, word: usize) -> &[f64] { &self.input[word] }
    pub fn cosine(a: &[f64], b: &[f64]) -> f64 {
        let na = dot(a, a).sqrt();
        let nb = dot(b, b).sqrt();
        if na < 1e-15 || nb < 1e-15 { 0.0 } else { dot(a, b) / (na * nb) }
    }
    pub fn nearest(&self, word: usize, k: usize) -> Vec<(usize, f64)> {
        let q = &self.input[word];
        let mut all: Vec<(usize, f64)> = (0..self.input.len())
            .filter(|&i| i != word)
            .map(|i| (i, Self::cosine(q, &self.input[i])))
            .collect();
        all.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        all.truncate(k);
        all
    }
}
