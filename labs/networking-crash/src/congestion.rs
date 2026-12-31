//! Stage 6 — Congestion control: TCP Reno state machine and Jacobson/Karels RTT/RTO.
//!
//! TCP avoids collapsing the network by probing for bandwidth: slow start doubles
//! `cwnd` per RTT, congestion avoidance grows linearly, triple duplicate ACKs
//! trigger fast recovery, and a timeout drops back to slow start. RTO is computed
//! from a smoothed RTT and its variation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenoState {
    SlowStart,
    CongestionAvoidance,
    FastRecovery,
}

/// A single Reno congestion window (units: segments/MSS).
#[derive(Debug, Clone)]
pub struct TcpReno {
    pub cwnd: f64,
    pub ssthresh: f64,
    pub dup_acks: u32,
    pub state: RenoState,
}

impl TcpReno {
    pub fn new(initial_cwnd: f64, ssthresh: f64) -> Self {
        let state = if initial_cwnd < ssthresh {
            RenoState::SlowStart
        } else {
            RenoState::CongestionAvoidance
        };
        Self {
            cwnd: initial_cwnd,
            ssthresh,
            dup_acks: 0,
            state,
        }
    }

    /// A new cumulative ACK arrived covering `segments_acked` segments.
    pub fn on_new_ack(&mut self, segments_acked: f64) {
        assert!(segments_acked > 0.0);
        self.dup_acks = 0;
        match self.state {
            RenoState::SlowStart => {
                self.cwnd += segments_acked;
                if self.cwnd >= self.ssthresh {
                    self.state = RenoState::CongestionAvoidance;
                }
            }
            RenoState::CongestionAvoidance => {
                self.cwnd += segments_acked / self.cwnd.max(1.0);
            }
            RenoState::FastRecovery => {
                // New ACK deflates the inflated window back to ssthresh.
                self.cwnd = self.ssthresh;
                self.state = RenoState::CongestionAvoidance;
            }
        }
    }

    /// Another duplicate ACK for the same sequence number.
    pub fn on_duplicate_ack(&mut self) {
        self.dup_acks += 1;
        if self.state == RenoState::FastRecovery {
            self.cwnd += 1.0;
        } else if self.dup_acks == 3 {
            self.ssthresh = (self.cwnd / 2.0).max(2.0);
            self.cwnd = self.ssthresh + 3.0;
            self.state = RenoState::FastRecovery;
        }
    }

    /// Retransmission timeout: multiplicative decrease and restart in slow start.
    pub fn on_timeout(&mut self) {
        self.ssthresh = (self.cwnd / 2.0).max(2.0);
        self.cwnd = 1.0;
        self.dup_acks = 0;
        self.state = RenoState::SlowStart;
    }
}

/// Jacobson/Karels RTT estimator and retransmission timeout.
#[derive(Debug, Clone)]
pub struct RttEstimator {
    pub srtt: Option<f64>,
    pub rttvar: f64,
    pub rto: f64,
    pub min_rto: f64,
    pub max_rto: f64,
}

impl RttEstimator {
    pub fn new(min_rto: f64, max_rto: f64) -> Self {
        Self {
            srtt: None,
            rttvar: 0.0,
            rto: min_rto,
            min_rto,
            max_rto,
        }
    }

    /// Feed a new RTT sample (milliseconds); returns the updated RTO.
    pub fn sample(&mut self, rtt: f64) -> f64 {
        assert!(rtt > 0.0);
        match self.srtt {
            None => {
                self.srtt = Some(rtt);
                self.rttvar = rtt / 2.0;
            }
            Some(old_srtt) => {
                self.rttvar = 0.75 * self.rttvar + 0.25 * (old_srtt - rtt).abs();
                self.srtt = Some(0.875 * old_srtt + 0.125 * rtt);
            }
        }
        let rto = self.srtt.unwrap() + 4.0 * self.rttvar;
        self.rto = rto.clamp(self.min_rto, self.max_rto);
        self.rto
    }

    /// Exponential backoff on timeout; returns the new RTO.
    pub fn on_timeout(&mut self) -> f64 {
        self.rto = (self.rto * 2.0).min(self.max_rto);
        self.rto
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_start_doubles_per_rtt_then_enters_avoidance() {
        let mut reno = TcpReno::new(1.0, 8.0);
        assert_eq!(reno.state, RenoState::SlowStart);
        // RTT 1: 1 segment sent -> 1 ack -> cwnd 2
        reno.on_new_ack(1.0);
        assert!((reno.cwnd - 2.0).abs() < 1e-12);
        // RTT 2: 2 segments acked -> cwnd 4
        reno.on_new_ack(2.0);
        assert!((reno.cwnd - 4.0).abs() < 1e-12);
        // RTT 3: 4 segments acked -> reaches ssthresh 8 -> congestion avoidance
        reno.on_new_ack(4.0);
        assert!((reno.cwnd - 8.0).abs() < 1e-12);
        assert_eq!(reno.state, RenoState::CongestionAvoidance);
        // In avoidance each ACK adds ~1/cwnd: linear additive increase.
        reno.on_new_ack(1.0);
        assert!((reno.cwnd - 8.125).abs() < 1e-12);
        // A full RTT's worth of 8 single-segment ACKs grows cwnd by roughly one MSS.
        for _ in 0..8 {
            reno.on_new_ack(1.0);
        }
        assert!(reno.cwnd > 8.9 && reno.cwnd < 9.2, "cwnd {}", reno.cwnd);
        assert_eq!(reno.state, RenoState::CongestionAvoidance);
    }

    #[test]
    fn triple_duplicate_ack_enters_fast_recovery_and_halves() {
        let mut reno = TcpReno::new(10.0, 100.0);
        reno.on_duplicate_ack();
        reno.on_duplicate_ack();
        assert_eq!(reno.state, RenoState::SlowStart);
        reno.on_duplicate_ack(); // third duplicate
        assert_eq!(reno.state, RenoState::FastRecovery);
        assert!((reno.ssthresh - 5.0).abs() < 1e-12);
        assert!((reno.cwnd - 8.0).abs() < 1e-12); // ssthresh + 3
        reno.on_duplicate_ack(); // more dup acks inflate
        assert!((reno.cwnd - 9.0).abs() < 1e-12);
        reno.on_new_ack(1.0); // deflate to ssthresh
        assert_eq!(reno.state, RenoState::CongestionAvoidance);
        assert!((reno.cwnd - 5.0).abs() < 1e-12);
    }

    #[test]
    fn timeout_resets_to_slow_start_and_halves_ssthresh() {
        let mut reno = TcpReno::new(16.0, 12.0);
        reno.on_timeout();
        assert_eq!(reno.state, RenoState::SlowStart);
        assert_eq!(reno.cwnd, 1.0);
        // ssthresh = max(16/2, 2) = 8
        assert_eq!(reno.ssthresh, 8.0);
        // Small cwnd still floors ssthresh at 2.
        reno.cwnd = 1.0;
        reno.on_timeout();
        assert_eq!(reno.ssthresh, 2.0);
    }

    #[test]
    fn rtt_estimator_matches_jacobson_karels() {
        let mut est = RttEstimator::new(10.0, 60_000.0);
        // First sample: srtt=100, rttvar=50, rto=100+200=300
        assert_eq!(est.sample(100.0), 300.0);
        assert_eq!(est.srtt, Some(100.0));
        assert_eq!(est.rttvar, 50.0);
        // Second sample 120: rttvar = .75*50 + .25*20 = 42.5, srtt = 102.5
        let rto = est.sample(120.0);
        assert!((est.rttvar - 42.5).abs() < 1e-12);
        assert!((est.srtt.unwrap() - 102.5).abs() < 1e-12);
        assert!((rto - 272.5).abs() < 1e-9);
        // Clamping and backoff respect min/max bounds.
        let mut clamped = RttEstimator::new(100.0, 1000.0);
        assert_eq!(clamped.sample(10.0), 100.0);
        clamped.rto = 800.0;
        assert_eq!(clamped.on_timeout(), 1000.0);
        assert_eq!(clamped.on_timeout(), 1000.0);
    }
}
