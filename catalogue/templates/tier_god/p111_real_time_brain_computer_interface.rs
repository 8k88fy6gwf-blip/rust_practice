//! Project 111: Real-Time Brain-Computer Interface (BCI) Neural Decoder
//!
//! Pure-`std` Common Average Reference (CAR) spatial filtering, cascaded
//! one-pole bandpass filtering, and refractory threshold spike detection.

/// Applies Common Average Referencing by subtracting the instantaneous mean
/// across all channels in `frame`.
pub fn common_average_reference(frame: &[f64]) -> Vec<f64> {
    let _ = frame;
    todo!("subtract frame mean from each channel")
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
        let _ = (sample_rate_hz, low_cut_hz, high_cut_hz);
        todo!("compute one-pole HPF and LPF coefficients")
    }

    /// Processes a single neural sample and returns the bandpass-filtered value.
    pub fn process(&mut self, x: f64) -> f64 {
        let _ = x;
        todo!("apply high-pass then low-pass filter recurrence")
    }
}

/// Applies CAR across a multichannel sample frame followed by per-channel bandpass filtering.
pub fn process_multichannel_frame(filters: &mut [BandpassChannel], raw_frame: &[f64]) -> Vec<f64> {
    let _ = (filters, raw_frame);
    todo!("CAR-filter frame then step each channel filter")
}

/// Detects spike sample indices where `|samples[i]| >= threshold_abs`, enforcing
/// a minimum `refractory_samples` gap after each detected spike.
pub fn detect_spikes(samples: &[f64], threshold_abs: f64, refractory_samples: usize) -> Vec<usize> {
    let _ = (samples, threshold_abs, refractory_samples);
    todo!("scan samples with threshold and refractory window")
}
