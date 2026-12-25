//! Project 57: Userspace VPN Tunnel (WireGuard-Style)
//!
//! Sliding 64-bit replay-window validator preventing packet replays and
//! rejecting stale sequence numbers while accepting out-of-order delivery.

#[derive(Debug, Clone, Copy, Default)]
pub struct ReplayWindow {
    max_seq: u64,
    bitmap: u64,
    initialized: bool,
}

impl ReplayWindow {
    pub fn new() -> Self {
        todo!("initialize empty 64-bit replay window")
    }

    /// Returns `true` if `seq` is fresh and records it; `false` if duplicate or too old.
    pub fn check_and_record(&mut self, seq: u64) -> bool {
        let _ = seq;
        todo!("validate against 64-bit sliding bitmap and update window")
    }

    pub fn max_seq(&self) -> u64 {
        todo!("return highest seen sequence number")
    }
}
