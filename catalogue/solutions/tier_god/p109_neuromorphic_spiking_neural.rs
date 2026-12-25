//! Project 109: Neuromorphic Spiking Neural Network (SNN) & Event-Camera Runtime
//!
//! Pure-`std` Leaky Integrate-and-Fire (LIF) neuron integration, pair-based
//! Spike-Timing-Dependent Plasticity (STDP), and sparse event propagation.

/// Biophysical parameters for a Leaky Integrate-and-Fire neuron.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifParams {
    pub tau_m: f32,
    pub v_rest: f32,
    pub v_reset: f32,
    pub v_thresh: f32,
    pub r_mem: f32,
}

/// Stateful LIF membrane model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifNeuron {
    pub v: f32,
    pub params: LifParams,
}

impl LifNeuron {
    pub fn new(params: LifParams) -> Self {
        Self {
            v: params.v_rest,
            params,
        }
    }

    /// Advances the membrane potential by `dt` under input current `i_in`.
    /// Returns `true` and resets to `v_reset` when firing threshold is crossed.
    pub fn step(&mut self, i_in: f32, dt: f32) -> bool {
        let p = self.params;
        let dv = (-(self.v - p.v_rest) + p.r_mem * i_in) / p.tau_m;
        self.v += dv * dt;
        if self.v >= p.v_thresh {
            self.v = p.v_reset;
            true
        } else {
            false
        }
    }
}

/// Parameters controlling asymmetric pair-based STDP weight updates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StdpParams {
    pub a_plus: f32,
    pub a_minus: f32,
    pub tau_plus: f32,
    pub tau_minus: f32,
    pub w_min: f32,
    pub w_max: f32,
}

/// Computes the STDP weight delta for `dt_ms = t_post - t_pre`.
pub fn stdp_delta(params: &StdpParams, dt_ms: f32) -> f32 {
    if dt_ms > 0.0 {
        params.a_plus * (-dt_ms / params.tau_plus).exp()
    } else if dt_ms < 0.0 {
        -params.a_minus * (dt_ms / params.tau_minus).exp()
    } else {
        0.0
    }
}

/// Applies STDP and clamps the updated weight to `[w_min, w_max]`.
pub fn apply_stdp(params: &StdpParams, weight: f32, dt_ms: f32) -> f32 {
    (weight + stdp_delta(params, dt_ms)).clamp(params.w_min, params.w_max)
}

/// Propagates input spike events through a dense row-major synaptic weight matrix
/// `weights[pre][post]`, returning downstream neuron indices whose accumulated
/// current reaches or exceeds `threshold`.
pub fn propagate_spikes(pre_spikes: &[usize], weights: &[Vec<f32>], threshold: f32) -> Vec<usize> {
    let num_post = weights.first().map_or(0, Vec::len);
    let mut acc = vec![0.0f32; num_post];
    for &pre in pre_spikes {
        if let Some(row) = weights.get(pre) {
            for (post, &w) in row.iter().enumerate() {
                acc[post] += w;
            }
        }
    }
    acc.into_iter()
        .enumerate()
        .filter_map(|(idx, cur)| if cur >= threshold { Some(idx) } else { None })
        .collect()
}
