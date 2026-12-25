//! Project 111: Real-Time Brain-Computer Interface (BCI) Neural Decoder
//!
//! Pure-`std` Common Average Reference (CAR) spatial filtering, cascaded
//! one-pole bandpass filtering, and refractory threshold spike detection.

use std::f64::consts::TAU;

/// Applies Common Average Referencing by subtracting the instantaneous mean
/// across all channels in `frame`.
pub fn common_average_reference(frame: &[f64]) -> Vec<f64> {
    if frame.is_empty() {
        return Vec::new();
    }
    let mean = frame.iter().sum::<f64>() / frame.len() as f64;
    frame.iter().map(|&x| x - mean).collect()
}

/// Streaming single-channel bandpass filter built from cascaded one-pole
/// high-pass and low-pass IIR stages.
#[derive(Debug, Clone, Copy)]
pub struct BandpassChannel {
    hp_alpha: f64,
    lp_alpha: f64,
    prev_x: f64,
    prev_hp: f64,
    prev_lp: f64,
}

impl BandpassChannel {
    pub fn new(sample_rate_hz: f64, low_cut_hz: f64, high_cut_hz: f64) -> Self {
        let dt = 1.0 / sample_rate_hz;
        let rc_hp = 1.0 / (TAU * low_cut_hz);
        let rc_lp = 1.0 / (TAU * high_cut_hz);
        let hp_alpha = rc_hp / (rc_hp + dt);
        let lp_alpha = dt / (rc_lp + dt);
        Self {
            hp_alpha,
            lp_alpha,
            prev_x: 0.0,
            prev_hp: 0.0,
            prev_lp: 0.0,
        }
    }

    /// Processes a single neural sample and returns the bandpass-filtered value.
    pub fn process(&mut self, x: f64) -> f64 {
        let hp = self.hp_alpha * (self.prev_hp + x - self.prev_x);
        self.prev_x = x;
        self.prev_hp = hp;
        let lp = self.prev_lp + self.lp_alpha * (hp - self.prev_lp);
        self.prev_lp = lp;
        lp
    }
}

/// Applies CAR across a multichannel sample frame followed by per-channel bandpass filtering.
pub fn process_multichannel_frame(filters: &mut [BandpassChannel], raw_frame: &[f64]) -> Vec<f64> {
    assert_eq!(filters.len(), raw_frame.len());
    let car = common_average_reference(raw_frame);
    filters
        .iter_mut()
        .zip(car)
        .map(|(f, s)| f.process(s))
        .collect()
}

/// Detects spike sample indices where `|samples[i]| >= threshold_abs`, enforcing
/// a minimum `refractory_samples` gap after each detected spike.
pub fn detect_spikes(samples: &[f64], threshold_abs: f64, refractory_samples: usize) -> Vec<usize> {
    let mut spikes = Vec::new();
    let mut cooldown = 0usize;
    for (i, &s) in samples.iter().enumerate() {
        if cooldown > 0 {
            cooldown -= 1;
            continue;
        }
        if s.abs() >= threshold_abs {
            spikes.push(i);
            cooldown = refractory_samples;
        }
    }
    spikes
}
