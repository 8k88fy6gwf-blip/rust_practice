//! Project 77: Software-Defined Radio (SDR) DSP Receiver
//!
//! Pure-`std` complex IQ sample magnitude, power (dBFS), polar-discriminator
//! FM phase-difference demodulation, moving-average FIR filter, and DFT spectrum.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Iq {
    pub i: f32,
    pub q: f32,
}

/// Computes the Euclidean magnitude `sqrt(i^2 + q^2)` of an IQ sample.
pub fn magnitude(sample: Iq) -> f32 {
    let _ = sample;
    todo!("compute IQ magnitude")
}

/// Computes sample magnitude in decibels (`20 * log10(mag)`), returning `-inf` for zero.
pub fn power_db(sample: Iq) -> f32 {
    let _ = sample;
    todo!("compute 20 * log10(magnitude)")
}

/// Computes instantaneous phase difference `arg(curr * conj(prev))` in `(-pi, pi]`.
pub fn fm_demod_sample(prev: Iq, curr: Iq) -> f32 {
    let _ = (prev, curr);
    todo!("multiply curr by conj(prev) and take atan2")
}

/// Demodulates a slice of complex IQ samples into `samples.len().saturating_sub(1)`
/// instantaneous frequency (phase delta) values.
pub fn fm_demod(samples: &[Iq]) -> Vec<f32> {
    let _ = samples;
    todo!("apply fm_demod_sample across adjacent pairs")
}

/// Computes a simple causal moving-average FIR filter over `signal`.
pub fn moving_average(signal: &[f32], window: usize) -> Vec<f32> {
    let _ = (signal, window);
    todo!("average trailing window samples at each index")
}

/// Computes exact DFT bin magnitudes for a small complex IQ buffer.
pub fn dft_magnitudes(samples: &[Iq]) -> Vec<f32> {
    let _ = samples;
    todo!("evaluate discrete Fourier transform magnitudes")
}
