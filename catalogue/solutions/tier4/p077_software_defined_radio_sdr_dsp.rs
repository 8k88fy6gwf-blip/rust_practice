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
    sample.i.hypot(sample.q)
}

/// Computes sample magnitude in decibels (`20 * log10(mag)`), returning `-inf` for zero.
pub fn power_db(sample: Iq) -> f32 {
    let mag = magnitude(sample);
    if mag == 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * mag.log10()
    }
}

/// Computes instantaneous phase difference `arg(curr * conj(prev))` in `(-pi, pi]`.
pub fn fm_demod_sample(prev: Iq, curr: Iq) -> f32 {
    // curr * conj(prev) = (ci + j*cq) * (pi - j*pq)
    let real = curr.i * prev.i + curr.q * prev.q;
    let imag = curr.q * prev.i - curr.i * prev.q;
    imag.atan2(real)
}

/// Demodulates a slice of complex IQ samples into `samples.len().saturating_sub(1)`
/// instantaneous frequency (phase delta) values.
pub fn fm_demod(samples: &[Iq]) -> Vec<f32> {
    samples
        .windows(2)
        .map(|w| fm_demod_sample(w[0], w[1]))
        .collect()
}

/// Computes a simple causal moving-average FIR filter over `signal`.
pub fn moving_average(signal: &[f32], window: usize) -> Vec<f32> {
    if signal.is_empty() || window == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(signal.len());
    let mut sum = 0.0f32;
    for (i, &x) in signal.iter().enumerate() {
        sum += x;
        if i >= window {
            sum -= signal[i - window];
        }
        let denom = (i + 1).min(window) as f32;
        out.push(sum / denom);
    }
    out
}

/// Computes exact DFT bin magnitudes for a small complex IQ buffer.
pub fn dft_magnitudes(samples: &[Iq]) -> Vec<f32> {
    let n = samples.len();
    if n == 0 {
        return Vec::new();
    }
    let tau = std::f32::consts::TAU;
    let mut mags = Vec::with_capacity(n);
    for k in 0..n {
        let mut re = 0.0f32;
        let mut im = 0.0f32;
        for (t, s) in samples.iter().enumerate() {
            let angle = -tau * (k * t) as f32 / n as f32;
            let (sin, cos) = angle.sin_cos();
            re += s.i * cos - s.q * sin;
            im += s.i * sin + s.q * cos;
        }
        mags.push(re.hypot(im));
    }
    mags
}
