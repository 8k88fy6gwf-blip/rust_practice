//! Starter for CUBIC congestion control and CoDel AQM.

pub const CUBIC_C: f64 = 0.4;
pub fn cubic_k(w_max: f64, beta: f64, c: f64) -> f64 { todo!() }
pub fn cubic_window(w_max: f64, k: f64, elapsed: f64, c: f64) -> f64 { todo!() }

#[derive(Debug, Clone)]
pub struct Cubic {
    pub cwnd: f64, pub ssthresh: f64, pub w_max: f64, pub k: f64,
    pub beta: f64, pub c: f64, pub w_est: f64,
}
impl Cubic {
    pub fn new(cwnd: f64) -> Self { todo!() }
    pub fn tcp_friendly_alpha(&self) -> f64 { todo!() }
    pub fn on_loss(&mut self) { todo!() }
    pub fn on_ack(&mut self, elapsed: f64, acked: f64) -> f64 { todo!() }
    pub fn window_after_loss_sequence(&mut self, elapsed: f64) -> f64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct CoDel {
    pub target: f64, pub interval: f64, pub first_above_time: Option<f64>,
    pub drop_next: f64, pub count: usize, pub dropping: bool,
}
impl CoDel {
    pub fn new(target_ms: f64, interval_ms: f64) -> Self { todo!() }
    pub fn update(&mut self, now_ms: f64, sojourn_ms: f64) -> bool { todo!() }
    pub fn next_drop_interval(&self) -> f64 { todo!() }
}
