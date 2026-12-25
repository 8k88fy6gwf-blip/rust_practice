//! ALG-15: Viterbi Hidden Markov Model Log-Space Decoder.
//!
//! Pure-`std` Hidden Markov Model inference using log-space probability math
//! (and numerically stable `log_sum_exp`) to eliminate floating-point underflow
//! on long observation sequences.

/// Compute `ln(sum(exp(x_i)))` without overflow or underflow.
pub fn log_sum_exp(values: &[f64]) -> f64 {
    let _ = values;
    todo!()
}

/// Hidden Markov Model parameterized in natural-log probability space.
#[derive(Debug, Clone)]
pub struct Hmm {
    /// Log initial state probabilities `[num_states]`.
    pub start_log: Vec<f64>,
    /// Log transition matrix `[from][to]`.
    pub trans_log: Vec<Vec<f64>>,
    /// Log emission matrix `[state][observation]`.
    pub emit_log: Vec<Vec<f64>>,
}

impl Hmm {
    /// Return the most likely hidden state sequence and its joint
    /// log-probability for `observations` using the Viterbi algorithm.
    pub fn viterbi(&self, observations: &[usize]) -> (Vec<usize>, f64) {
        let _ = observations;
        todo!()
    }

    /// Compute the total observation sequence log-likelihood `ln P(obs)` via
    /// the log-space Forward algorithm.
    pub fn forward_log_prob(&self, observations: &[usize]) -> f64 {
        let _ = observations;
        todo!()
    }
}
