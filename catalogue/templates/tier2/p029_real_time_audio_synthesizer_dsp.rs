//! Project 29: Real-Time Audio Synthesizer & DSP Pipeline
//!
//! Implement a zero-allocation ADSR envelope generator, a phase-accumulator
//! oscillator, and a buffer rendering function for real-time audio output.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdsrParams {
    pub attack_s: f32,
    pub decay_s: f32,
    pub sustain_level: f32,
    pub release_s: f32,
}

#[derive(Debug, Clone)]
pub struct Adsr {
    sample_rate: f32,
    params: AdsrParams,
    stage: EnvStage,
    level: f32,
}

impl Adsr {
    pub fn new(sample_rate: f32, params: AdsrParams) -> Self {
        todo!()
    }

    pub fn stage(&self) -> EnvStage {
        todo!()
    }

    pub fn is_active(&self) -> bool {
        todo!()
    }

    pub fn note_on(&mut self) {
        todo!()
    }

    pub fn note_off(&mut self) {
        todo!()
    }

    pub fn next_sample(&mut self) -> f32 {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    Sine,
    Square,
    Saw,
}

#[derive(Debug, Clone)]
pub struct Oscillator {
    sample_rate: f32,
    freq_hz: f32,
    phase: f32,
    wave: Waveform,
}

impl Oscillator {
    pub fn new(sample_rate: f32, freq_hz: f32, wave: Waveform) -> Self {
        todo!()
    }

    pub fn set_freq(&mut self, freq_hz: f32) {
        todo!()
    }

    pub fn next_sample(&mut self) -> f32 {
        todo!()
    }
}

/// Fill `buf` in place with `osc * env` samples without allocating.
pub fn render_note(buf: &mut [f32], osc: &mut Oscillator, env: &mut Adsr) {
    todo!()
}
