//! Project 29: Real-Time Audio Synthesizer & DSP Pipeline

use std::f32::consts::TAU;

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
        Self {
            sample_rate,
            params,
            stage: EnvStage::Idle,
            level: 0.0,
        }
    }

    pub fn stage(&self) -> EnvStage {
        self.stage
    }

    pub fn is_active(&self) -> bool {
        self.stage != EnvStage::Idle
    }

    pub fn note_on(&mut self) {
        self.stage = EnvStage::Attack;
        self.level = 0.0;
    }

    pub fn note_off(&mut self) {
        if self.stage != EnvStage::Idle {
            self.stage = EnvStage::Release;
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        let sus = self.params.sustain_level.clamp(0.0, 1.0);
        match self.stage {
            EnvStage::Idle => 0.0,
            EnvStage::Attack => {
                let step = if self.params.attack_s <= 0.0 {
                    1.0
                } else {
                    1.0 / (self.params.attack_s * self.sample_rate)
                };
                self.level += step;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = EnvStage::Decay;
                }
                self.level
            }
            EnvStage::Decay => {
                let step = if self.params.decay_s <= 0.0 {
                    1.0
                } else {
                    (1.0 - sus) / (self.params.decay_s * self.sample_rate)
                };
                self.level -= step;
                if self.level <= sus {
                    self.level = sus;
                    self.stage = EnvStage::Sustain;
                }
                self.level
            }
            EnvStage::Sustain => {
                self.level = sus;
                self.level
            }
            EnvStage::Release => {
                let step = if self.params.release_s <= 0.0 {
                    1.0
                } else {
                    sus.max(self.level) / (self.params.release_s * self.sample_rate)
                };
                self.level -= step;
                if self.level <= 0.0 {
                    self.level = 0.0;
                    self.stage = EnvStage::Idle;
                }
                self.level
            }
        }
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
        Self {
            sample_rate,
            freq_hz,
            phase: 0.0,
            wave,
        }
    }

    pub fn set_freq(&mut self, freq_hz: f32) {
        self.freq_hz = freq_hz;
    }

    pub fn next_sample(&mut self) -> f32 {
        let out = match self.wave {
            Waveform::Sine => (self.phase * TAU).sin(),
            Waveform::Square => {
                if self.phase < 0.5 { 1.0 } else { -1.0 }
            }
            Waveform::Saw => 2.0 * self.phase - 1.0,
        };
        self.phase = (self.phase + self.freq_hz / self.sample_rate) % 1.0;
        out
    }
}

pub fn render_note(buf: &mut [f32], osc: &mut Oscillator, env: &mut Adsr) {
    for sample in buf.iter_mut() {
        *sample = osc.next_sample() * env.next_sample();
    }
}
