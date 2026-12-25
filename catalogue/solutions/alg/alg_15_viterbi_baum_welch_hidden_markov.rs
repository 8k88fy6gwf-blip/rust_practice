//! ALG-15: Viterbi Hidden Markov Model Log-Space Decoder — Reference Solution.

pub fn log_sum_exp(values: &[f64]) -> f64 {
    let max_v = values
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    if !max_v.is_finite() {
        return max_v;
    }
    let sum: f64 = values.iter().map(|&v| (v - max_v).exp()).sum();
    max_v + sum.ln()
}

#[derive(Debug, Clone)]
pub struct Hmm {
    pub start_log: Vec<f64>,
    pub trans_log: Vec<Vec<f64>>,
    pub emit_log: Vec<Vec<f64>>,
}

impl Hmm {
    pub fn viterbi(&self, observations: &[usize]) -> (Vec<usize>, f64) {
        let n_states = self.start_log.len();
        if observations.is_empty() || n_states == 0 {
            return (Vec::new(), 0.0);
        }

        let t_len = observations.len();
        let mut prev_dp = vec![f64::NEG_INFINITY; n_states];
        let mut curr_dp = vec![f64::NEG_INFINITY; n_states];
        let mut backptr = vec![vec![0usize; n_states]; t_len];

        let obs0 = observations[0];
        for s in 0..n_states {
            prev_dp[s] = self.start_log[s] + self.emit_log[s][obs0];
        }

        for (t, &obs) in observations.iter().enumerate().skip(1) {
            for s in 0..n_states {
                let mut best_score = f64::NEG_INFINITY;
                let mut best_prev = 0usize;
                for ps in 0..n_states {
                    let score = prev_dp[ps] + self.trans_log[ps][s];
                    if score > best_score {
                        best_score = score;
                        best_prev = ps;
                    }
                }
                curr_dp[s] = best_score + self.emit_log[s][obs];
                backptr[t][s] = best_prev;
            }
            std::mem::swap(&mut prev_dp, &mut curr_dp);
        }

        let mut best_last = 0usize;
        let mut best_prob = f64::NEG_INFINITY;
        for (s, &p) in prev_dp.iter().enumerate() {
            if p > best_prob {
                best_prob = p;
                best_last = s;
            }
        }

        let mut path = vec![0usize; t_len];
        path[t_len - 1] = best_last;
        for t in (1..t_len).rev() {
            path[t - 1] = backptr[t][path[t]];
        }
        (path, best_prob)
    }

    pub fn forward_log_prob(&self, observations: &[usize]) -> f64 {
        let n_states = self.start_log.len();
        if observations.is_empty() || n_states == 0 {
            return 0.0;
        }

        let mut alpha: Vec<f64> = (0..n_states)
            .map(|s| self.start_log[s] + self.emit_log[s][observations[0]])
            .collect();
        let mut next = vec![0.0; n_states];
        let mut terms = vec![0.0; n_states];

        for &obs in &observations[1..] {
            for s in 0..n_states {
                for ps in 0..n_states {
                    terms[ps] = alpha[ps] + self.trans_log[ps][s];
                }
                next[s] = log_sum_exp(&terms) + self.emit_log[s][obs];
            }
            std::mem::swap(&mut alpha, &mut next);
        }
        log_sum_exp(&alpha)
    }
}
