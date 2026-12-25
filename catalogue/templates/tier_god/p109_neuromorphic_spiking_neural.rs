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
        let _ = params;
        todo!("initialize membrane potential to v_rest")
    }

    /// Advances the membrane potential by `dt` under input current `i_in`.
    /// Returns `true` and resets to `v_reset` when firing threshold is crossed.
    pub fn step(&mut self, i_in: f32, dt: f32) -> bool {
        let _ = (i_in, dt);
        todo!("Euler step LIF membrane differential equation")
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
    let _ = (params, dt_ms);
    todo!("compute LTP for dt > 0 and LTD for dt < 0")
}

/// Applies STDP and clamps the updated weight to `[w_min, w_max]`.
pub fn apply_stdp(params: &StdpParams, weight: f32, dt_ms: f32) -> f32 {
    let _ = (params, weight, dt_ms);
    todo!("update and clamp synaptic weight")
}

/// Propagates input spike events through a dense row-major synaptic weight matrix
/// `weights[pre][post]`, returning downstream neuron indices whose accumulated
/// current reaches or exceeds `threshold`.
pub fn propagate_spikes(pre_spikes: &[usize], weights: &[Vec<f32>], threshold: f32) -> Vec<usize> {
    let _ = (pre_spikes, weights, threshold);
    todo!("accumulate sparse pre-synaptic spikes and emit firing post neurons")
}
