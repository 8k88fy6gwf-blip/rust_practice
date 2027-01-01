//! CUBIC congestion-control window growth with TCP-friendly estimate and
//! CoDel controlled-delay active queue management.

pub const CUBIC_C: f64 = 0.4;

pub fn cubic_k(w_max: f64, beta: f64, c: f64) -> f64 {
    ((w_max * (1.0 - beta)) / c).max(0.0).cbrt()
}

pub fn cubic_window(w_max: f64, k: f64, elapsed: f64, c: f64) -> f64 {
    (c * (elapsed - k).powi(3) + w_max).max(2.0)
}

#[derive(Debug, Clone)]
pub struct Cubic {
    pub cwnd: f64,
    pub ssthresh: f64,
    pub w_max: f64,
    pub k: f64,
    pub beta: f64,
    pub c: f64,
    pub w_est: f64,
}

impl Cubic {
    pub fn new(cwnd: f64) -> Self {
        let cwnd = cwnd.max(2.0);
        Self { cwnd, ssthresh: f64::INFINITY, w_max: cwnd, k: 0.0, beta: 0.7, c: CUBIC_C, w_est: cwnd }
    }
    pub fn tcp_friendly_alpha(&self) -> f64 {
        3.0 * (1.0 - self.beta) / (1.0 + self.beta)
    }
    pub fn on_loss(&mut self) {
        self.w_max = self.cwnd.max(2.0);
        self.ssthresh = (self.cwnd * self.beta).max(2.0);
        self.cwnd = self.ssthresh;
        self.w_est = self.cwnd;
        self.k = cubic_k(self.w_max, self.beta, self.c);
    }
    /// Update on an ACK at `elapsed` seconds since the last loss epoch.
    pub fn on_ack(&mut self, elapsed: f64, acked: f64) -> f64 {
        let alpha = self.tcp_friendly_alpha();
        self.w_est = (self.w_est + alpha * acked / self.cwnd.max(1.0)).max(2.0);
        let w_cubic = cubic_window(self.w_max, self.k, elapsed, self.c);
        self.cwnd = w_cubic.max(self.w_est).max(2.0);
        self.cwnd
    }
    pub fn window_after_loss_sequence(&mut self, elapsed: f64) -> f64 {
        cubic_window(self.w_max, self.k, elapsed, self.c)
    }
}

#[derive(Debug, Clone)]
pub struct CoDel {
    pub target: f64,
    pub interval: f64,
    pub first_above_time: Option<f64>,
    pub drop_next: f64,
    pub count: usize,
    pub dropping: bool,
}

impl CoDel {
    pub fn new(target_ms: f64, interval_ms: f64) -> Self {
        Self { target: target_ms, interval: interval_ms, first_above_time: None, drop_next: 0.0, count: 0, dropping: false }
    }
    /// Update with packet sojourn time; returns true if the packet should be dropped.
    pub fn update(&mut self, now_ms: f64, sojourn_ms: f64) -> bool {
        if sojourn_ms < self.target {
            self.first_above_time = None;
            self.dropping = false;
            self.count = 0;
            return false;
        }
        if self.first_above_time.is_none() {
            self.first_above_time = Some(now_ms + self.interval);
        }
        if now_ms >= self.first_above_time.unwrap() {
            if !self.dropping {
                self.dropping = true;
                self.drop_next = now_ms;
            }
            if now_ms >= self.drop_next {
                self.count += 1;
                self.drop_next = now_ms + self.interval / (self.count as f64).sqrt();
                return true;
            }
        }
        false
    }
    pub fn next_drop_interval(&self) -> f64 {
        if self.count == 0 { f64::INFINITY } else { self.interval / (self.count as f64).sqrt() }
    }
}
