//! Stage 5 — Reliable delivery: Go-Back-N ARQ and selective-repeat buffering.
//!
//! IP is best-effort; TCP adds sequence numbers, acknowledgements, timers, and
//! retransmission. Go-Back-N retransmits everything from the first unacked frame
//! on timeout (simple but wasteful); selective repeat buffers out-of-order frames
//! and retransmits only the missing ones.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArqStats {
    pub transmissions: usize,
    pub retransmissions: usize,
    pub rounds: usize,
    pub delivered: usize,
}

/// Simulate a Go-Back-N sender over a window of `window` frames.
///
/// `drop_frame(frame, attempt)` is called for each transmission (attempt starts
/// at 1) and returns `true` to drop that frame in flight. Frames after a dropped
/// frame within the window arrive out of order and are discarded by the receiver;
/// on timeout the sender retransmits from the first unacknowledged frame.
pub fn simulate_go_back_n(
    total_frames: usize,
    window: usize,
    drop_frame: &mut dyn FnMut(usize, usize) -> bool,
) -> ArqStats {
    assert!(window > 0, "window must be positive");
    let mut stats = ArqStats::default();
    if total_frames == 0 {
        return stats;
    }
    let mut base = 0usize;
    let mut attempts = vec![0usize; total_frames];
    let mut rounds = 0usize;
    while base < total_frames && rounds < 10_000 {
        rounds += 1;
        stats.rounds += 1;
        let limit = (base + window).min(total_frames);
        let mut delivered = vec![false; limit - base];
        for (offset, frame) in (base..limit).enumerate() {
            attempts[frame] += 1;
            stats.transmissions += 1;
            if attempts[frame] > 1 {
                stats.retransmissions += 1;
            }
            if !drop_frame(frame, attempts[frame]) {
                delivered[offset] = true;
            }
        }
        // Go-Back-N receiver only accepts the frame it expects next.
        let mut advance = 0usize;
        while advance < delivered.len() && delivered[advance] {
            advance += 1;
        }
        base += advance;
        stats.delivered = base;
    }
    stats
}

/// Selective-repeat receiver buffer. Accepts out-of-order frames inside the
/// receive window, buffers them, and returns newly deliverable in-order frames.
#[derive(Debug, Clone)]
pub struct SelectiveRepeatBuffer {
    pub window: usize,
    pub base: usize,
    pub total: usize,
    buffered: BTreeSet<usize>,
}

impl SelectiveRepeatBuffer {
    pub fn new(window: usize, total: usize) -> Self {
        assert!(window > 0);
        Self {
            window,
            base: 0,
            total,
            buffered: BTreeSet::new(),
        }
    }

    pub fn receive(&mut self, seq: usize) -> Vec<usize> {
        if seq < self.base || seq >= self.total || seq >= self.base + self.window {
            return Vec::new();
        }
        if seq == self.base {
            let mut delivered = vec![seq];
            self.base += 1;
            while self.buffered.remove(&self.base) {
                delivered.push(self.base);
                self.base += 1;
            }
            delivered
        } else {
            self.buffered.insert(seq);
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_channel_delivers_everything_without_retransmits() {
        let stats = simulate_go_back_n(5, 2, &mut |_, _| false);
        assert_eq!(stats.delivered, 5);
        assert_eq!(stats.transmissions, 5);
        assert_eq!(stats.retransmissions, 0);
        assert_eq!(stats.rounds, 3); // frames [0,1], [2,3], [4]
        let empty = simulate_go_back_n(0, 4, &mut |_, _| false);
        assert_eq!(empty, ArqStats::default());
    }

    #[test]
    fn dropped_frame_forces_go_back_n_retransmission() {
        // Drop the first frame of the window once: frames after it are discarded
        // out of order and retransmitted on the next round.
        let mut drop = |frame: usize, attempt: usize| frame == 0 && attempt == 1;
        let stats = simulate_go_back_n(4, 3, &mut drop);
        assert_eq!(stats.delivered, 4);
        // Round 1: 0(drop),1,2 -> base stays 0.
        // Round 2: 0,1,2 delivered -> base 3.
        // Round 3: 3.
        assert_eq!(stats.transmissions, 7);
        assert_eq!(stats.retransmissions, 3); // frames 0, 1, 2 retried
        assert_eq!(stats.rounds, 3);

        // Dropping the last frame in a window only retries that frame because
        // earlier frames were already acknowledged and moved the base.
        let mut drop_last = |frame: usize, attempt: usize| frame == 2 && attempt == 1;
        let stats = simulate_go_back_n(6, 3, &mut drop_last);
        assert_eq!(stats.delivered, 6);
        assert_eq!(stats.transmissions, 7);
        assert_eq!(stats.retransmissions, 1); // only frame 2
    }

    #[test]
    fn persistent_loss_retries_until_delivered() {
        // Every first attempt is dropped; second attempts succeed.
        let mut drop = |_frame: usize, attempt: usize| attempt == 1;
        let stats = simulate_go_back_n(4, 2, &mut drop);
        assert_eq!(stats.delivered, 4);
        // Two rounds of first-attempt drops (2 frames each) + two rounds of
        // successful retransmissions (2 frames each) = 8 transmissions.
        assert_eq!(stats.transmissions, 8);
        assert_eq!(stats.retransmissions, 4);
        assert_eq!(stats.rounds, 4);
    }

    #[test]
    fn selective_repeat_buffers_out_of_order_frames() {
        let mut rx = SelectiveRepeatBuffer::new(4, 8);
        assert_eq!(rx.receive(2), Vec::<usize>::new()); // buffered
        assert_eq!(rx.receive(0), vec![0]);
        assert_eq!(rx.receive(1), vec![1, 2]); // releases buffered 2
        assert_eq!(rx.base, 3);
        assert_eq!(rx.receive(1), Vec::<usize>::new()); // duplicate old
        assert_eq!(rx.receive(9), Vec::<usize>::new()); // out of range
        assert_eq!(rx.receive(7), Vec::<usize>::new()); // outside current window [3,7)
        assert_eq!(rx.receive(3), vec![3]);
        assert_eq!(rx.base, 4);
    }
}
