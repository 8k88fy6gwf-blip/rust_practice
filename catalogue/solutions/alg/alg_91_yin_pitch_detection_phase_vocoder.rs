//! YIN pitch detection (difference function, CMNDF, threshold, parabolic
//! interpolation) and an STFT phase-vocoder time stretcher.

use std::f64::consts::PI;

pub fn yin_pitch_detection(
    signal: &[f64], sample_rate: f64, threshold: f64, min_freq: f64, max_freq: f64,
) -> Option<f64> {
    if signal.len() < 64 || sample_rate <= 0.0 || min_freq <= 0.0 || max_freq <= min_freq {
        return None;
    }
    let min_lag = (sample_rate / max_freq).floor().max(1.0) as usize;
    let max_lag = ((sample_rate / min_freq).ceil() as usize).min(signal.len() / 2);
    if min_lag >= max_lag { return None; }
    let w = signal.len() - max_lag;
    let mut d = vec![0.0; max_lag + 1];
    for tau in 1..=max_lag {
        let mut sum = 0.0;
        for j in 0..w {
            let diff = signal[j] - signal[j + tau];
            sum += diff * diff;
        }
        d[tau] = sum;
    }
    let mut cmnd = vec![1.0; max_lag + 1];
    let mut running = 0.0;
    for tau in 1..=max_lag {
        running += d[tau];
        if running > 0.0 { cmnd[tau] = d[tau] * tau as f64 / running; }
    }
    let mut chosen: Option<usize> = None;
    let mut tau = min_lag;
    while tau <= max_lag {
        if cmnd[tau] < threshold {
            while tau + 1 <= max_lag && cmnd[tau + 1] < cmnd[tau] { tau += 1; }
            chosen = Some(tau);
            break;
        }
        tau += 1;
    }
    if chosen.is_none() {
        let mut best_tau = min_lag;
        let mut best_val = cmnd[min_lag];
        for t in min_lag + 1..=max_lag {
            if cmnd[t] < best_val { best_val = cmnd[t]; best_tau = t; }
        }
        if best_val > 0.6 { return None; }
        chosen = Some(best_tau);
    }
    let tau = chosen?;
    let mut refined = tau as f64;
    if tau > 1 && tau < max_lag {
        let s0 = cmnd[tau - 1];
        let s1 = cmnd[tau];
        let s2 = cmnd[tau + 1];
        let denom = 2.0 * (2.0 * s1 - s0 - s2);
        if denom.abs() > 1e-12 { refined += (s2 - s0) / denom; }
    }
    if refined <= 0.0 { return None; }
    Some(sample_rate / refined)
}

#[derive(Debug, Clone, Copy, Default)]
struct C { re: f64, im: f64 }
impl C {
    fn new(re: f64, im: f64) -> Self { Self { re, im } }
    fn add(self, o: C) -> C { C::new(self.re + o.re, self.im + o.im) }
    fn sub(self, o: C) -> C { C::new(self.re - o.re, self.im - o.im) }
    fn mul(self, o: C) -> C { C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re) }
    fn scale(self, s: f64) -> C { C::new(self.re * s, self.im * s) }
    fn abs(self) -> f64 { self.re.hypot(self.im) }
    fn arg(self) -> f64 { self.im.atan2(self.re) }
    fn exp_i(theta: f64) -> C { C::new(theta.cos(), theta.sin()) }
}

fn fft(a: &mut [C], inverse: bool) {
    let n = a.len();
    assert!(n.is_power_of_two());
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { a.swap(i, j); }
    }
    let mut len = 2usize;
    while len <= n {
        let angle = 2.0 * PI / len as f64 * if inverse { 1.0 } else { -1.0 };
        let wlen = C::exp_i(angle);
        for start in (0..n).step_by(len) {
            let mut w = C::new(1.0, 0.0);
            for k in 0..len / 2 {
                let u = a[start + k];
                let v = a[start + k + len / 2].mul(w);
                a[start + k] = u.add(v);
                a[start + k + len / 2] = u.sub(v);
                w = w.mul(wlen);
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv = 1.0 / n as f64;
        for x in a.iter_mut() { *x = x.scale(inv); }
    }
}

fn wrap_phase(p: f64) -> f64 {
    let two_pi = 2.0 * PI;
    let mut x = p;
    while x > PI { x -= two_pi; }
    while x < -PI { x += two_pi; }
    x
}

/// Time-stretch by `stretch` using fixed synthesis hop Hs=256 and Hann
/// analysis/synthesis windows. Output length is approximately
/// `round(input.len() * stretch)`.
pub fn phase_vocoder_time_stretch(signal: &[f64], stretch: f64) -> Vec<f64> {
    assert!(stretch > 0.0 && signal.len() > 1);
    const N: usize = 1024;
    const HS: usize = 256;
    let target_len = ((signal.len() as f64) * stretch).round() as usize;
    let window: Vec<f64> = (0..N).map(|n| 0.5 - 0.5 * (2.0 * PI * (n as f64 + 0.5) / N as f64).cos()).collect();
    let mut out = vec![0.0; target_len + N];
    let mut norm = vec![0.0; target_len + N];
    let frames = (target_len + HS - 1) / HS + 1;
    let mut prev_phase = vec![0.0; N];
    let mut syn_phase = vec![0.0; N];
    let mut prev_p = 0usize;
    for m in 0..frames {
        let p = ((m as f64) * HS as f64 / stretch).round() as usize;
        let mut frame = vec![C::default(); N];
        for n in 0..N {
            let input_idx = p + n;
            let sample = if input_idx < signal.len() { signal[input_idx] } else { 0.0 };
            frame[n] = C::new(sample * window[n], 0.0);
        }
        fft(&mut frame, false);
        let mags: Vec<f64> = frame.iter().map(|c| c.abs()).collect();
        let phases: Vec<f64> = frame.iter().map(|c| c.arg()).collect();
        if m == 0 {
            syn_phase.copy_from_slice(&phases);
        } else {
            let hop = p.saturating_sub(prev_p).max(1);
            for k in 0..N {
                let signed_bin = if k <= N / 2 { k as f64 } else { k as f64 - N as f64 };
                let omega = 2.0 * PI * signed_bin / N as f64;
                let expected = omega * hop as f64;
                let dev = wrap_phase(phases[k] - prev_phase[k] - expected);
                let true_advance = expected + dev;
                syn_phase[k] += true_advance * (HS as f64 / hop as f64);
            }
        }
        prev_phase.copy_from_slice(&phases);
        prev_p = p;
        let mut spec: Vec<C> = (0..N).map(|k| C::exp_i(syn_phase[k]).scale(mags[k])).collect();
        fft(&mut spec, true);
        let base = m * HS;
        for n in 0..N {
            if base + n < out.len() {
                out[base + n] += spec[n].re * window[n];
                norm[base + n] += window[n] * window[n];
            }
        }
    }
    let mut result = vec![0.0; target_len];
    for i in 0..target_len {
        if norm[i] > 1e-9 { result[i] = out[i] / norm[i]; } else if i < signal.len() { result[i] = signal[i]; }
    }
    result
}

pub fn sine_wave(freq: f64, sample_rate: f64, len: usize) -> Vec<f64> {
    (0..len).map(|i| (2.0 * PI * freq * i as f64 / sample_rate).sin()).collect()
}
