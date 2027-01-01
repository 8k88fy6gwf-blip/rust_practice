//! Starter for YIN pitch detection and a phase-vocoder time stretcher.

pub fn yin_pitch_detection(signal: &[f64], sample_rate: f64, threshold: f64, min_freq: f64, max_freq: f64) -> Option<f64> { todo!() }
pub fn phase_vocoder_time_stretch(signal: &[f64], stretch: f64) -> Vec<f64> { todo!() }
pub fn sine_wave(freq: f64, sample_rate: f64, len: usize) -> Vec<f64> { todo!() }
