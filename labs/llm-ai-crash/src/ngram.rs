//! Stage 4 — Probabilistic language models: bigrams, perplexity and sampling.
//!
//! Before neural LMs, language modeling was counting. A bigram model estimates
//! `P(w_t | w_{t-1})` with add-one (Laplace) smoothing, and perplexity turns the
//! average negative log-likelihood into the intuitive "branching factor".

#[derive(Debug, Clone)]
pub struct BigramLm {
    /// Token 0 is always `<unk>`, token 1 is `<s>` (beginning of sentence).
    pub vocab: Vec<String>,
    /// Agent counts `counts[prev][next]`, already smoothed with +1.
    counts: Vec<Vec<f64>>,
    row_totals: Vec<f64>,
}

impl BigramLm {
    /// Fit on whitespace-tokenized sentences. `<unk>` and `<s>` are reserved.
    pub fn fit(sentences: &[&str]) -> Self {
        let mut vocab = vec!["<unk>".to_string(), "<s>".to_string()];
        for sentence in sentences {
            for word in sentence.split_whitespace() {
                if !vocab.iter().any(|v| v == word) {
                    vocab.push(word.to_string());
                }
            }
        }
        let v = vocab.len();
        let mut counts = vec![vec![1.0; v]; v]; // Laplace add-one smoothing
        for sentence in sentences {
            let mut prev = 1usize; // <s>
            for word in sentence.split_whitespace() {
                let next = vocab.iter().position(|x| x == word).unwrap_or(0);
                counts[prev][next] += 1.0;
                prev = next;
            }
        }
        let row_totals: Vec<f64> = counts.iter().map(|row| row.iter().sum()).collect();
        Self {
            vocab,
            counts,
            row_totals,
        }
    }

    pub fn token_id(&self, word: &str) -> usize {
        self.vocab
            .iter()
            .position(|v| v == word)
            .unwrap_or(0)
    }

    pub fn tokenize(&self, text: &str) -> Vec<usize> {
        text.split_whitespace()
            .map(|w| self.token_id(w))
            .collect()
    }

    /// Smoothed conditional probability `P(next | prev)`.
    pub fn prob(&self, prev: usize, next: usize) -> f64 {
        if prev >= self.vocab.len() || next >= self.vocab.len() {
            return 0.0;
        }
        self.counts[prev][next] / self.row_totals[prev]
    }

    pub fn log_prob(&self, prev: usize, next: usize) -> f64 {
        self.prob(prev, next).ln()
    }

    /// Perplexity over a whitespace-tokenized text. Sequence starts from `<s>`;
    /// unknown tokens map to `<unk>` (which is smoothed, so perplexity is finite).
    pub fn perplexity(&self, text: &str) -> Option<f64> {
        let ids = self.tokenize(text);
        if ids.is_empty() {
            return None;
        }
        let mut prev = 1usize;
        let mut nll = 0.0;
        for &next in &ids {
            nll -= self.log_prob(prev, next);
            prev = next;
        }
        Some((nll / ids.len() as f64).exp())
    }

    /// Sample `next` with temperature (`<= 0` = greedy argmax). `uniform` must
    /// return a deterministic value in `[0, 1)`; passing a closure keeps tests
    /// reproducible without a dependency.
    pub fn sample(&self, prev: usize, temperature: f64, uniform: &mut dyn FnMut() -> f64) -> usize {
        if prev >= self.vocab.len() {
            return 0;
        }
        let row = &self.counts[prev];
        if temperature <= 0.0 {
            let mut best = 0usize;
            for i in 1..row.len() {
                if row[i] > row[best] {
                    best = i;
                }
            }
            return best;
        }
        let inv_t = 1.0 / temperature;
        let weights: Vec<f64> = row.iter().map(|&c| c.powf(inv_t)).collect();
        let total: f64 = weights.iter().sum();
        let target = uniform() * total;
        let mut acc = 0.0;
        for (i, w) in weights.iter().enumerate() {
            acc += w;
            if target < acc {
                return i;
            }
        }
        weights.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: &[&str] = &[
        "the cat sat on the mat",
        "the cat ate the fish",
        "the dog sat on the mat",
    ];

    #[test]
    fn conditional_distributions_are_normalized() {
        let lm = BigramLm::fit(CORPUS);
        for prev in 0..lm.vocab.len() {
            let row_sum: f64 = (0..lm.vocab.len()).map(|n| lm.prob(prev, n)).sum();
            assert!((row_sum - 1.0).abs() < 1e-9, "row {prev} sums to {row_sum}");
        }
    }

    #[test]
    fn bigram_prefers_observed_transitions() {
        let lm = BigramLm::fit(CORPUS);
        let the = lm.token_id("the");
        let cat = lm.token_id("cat");
        let dog = lm.token_id("dog");
        let fish = lm.token_id("fish");
        assert!(lm.prob(the, cat) > lm.prob(the, dog));
        assert!(lm.prob(the, cat) > lm.prob(cat, fish));
        assert!(lm.prob(the, lm.token_id("zebra")) > 0.0); // smoothing keeps unseen finite
    }

    #[test]
    fn perplexity_is_finite_and_rewards_in_domain_text() {
        let lm = BigramLm::fit(CORPUS);
        let good = lm.perplexity("the cat sat on the mat").unwrap();
        let odd = lm.perplexity("zebra quantum xylophone").unwrap();
        assert!(good.is_finite() && good > 1.0);
        assert!(odd.is_finite() && odd > good);
        assert!(lm.perplexity("   ").is_none());
    }

    #[test]
    fn greedy_and_temperature_sampling_behave_as_expected() {
        let lm = BigramLm::fit(CORPUS);
        let the = lm.token_id("the");
        let cat = lm.token_id("cat");
        // "the" is followed by "cat" twice and "dog" once, so greedy picks cat.
        let greedy = lm.sample(the, 0.0, &mut || 0.0);
        assert_eq!(greedy, cat);
        // Deterministic uniform 0.0 always returns the first positive-prob index.
        let first = lm.sample(the, 1.0, &mut || 0.0);
        assert!(first < lm.vocab.len());
        // High temperature flattens but still returns a valid token.
        let high = lm.sample(the, 10.0, &mut || 0.999_999);
        assert!(high < lm.vocab.len());
        // Out-of-range prev degrades to <unk>.
        assert_eq!(lm.sample(999, 1.0, &mut || 0.5), 0);
    }
}
