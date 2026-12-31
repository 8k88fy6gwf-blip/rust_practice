//! Stage 9 — Research frontier: QUIC packet numbers, BBR congestion control,
//! and rendezvous hashing for large-scale load balancers.

/// Keep the low `pn_len` bytes (1..=4) of a full packet number.
pub fn encode_packet_number(full: u64, pn_len: usize) -> Option<u64> {
    if !(1..=4).contains(&pn_len) {
        return None;
    }
    let bits = pn_len * 8;
    Some(full & ((1u64 << bits) - 1))
}

/// Reconstruct a full QUIC packet number (RFC 9000 Appendix A) from a truncated
/// packet number and the largest packet number acknowledged so far.
pub fn decode_packet_number(
    largest_acked: u64,
    truncated: u64,
    pn_len: usize,
) -> Option<u64> {
    if !(1..=4).contains(&pn_len) {
        return None;
    }
    let bits = pn_len * 8;
    let pn_win: u64 = 1u64 << bits;
    let pn_hwin = pn_win / 2;
    let pn_mask = pn_win - 1;
    let expected = largest_acked.checked_add(1)?;
    let mut candidate = (expected & !pn_mask) | (truncated & pn_mask);
    if candidate
        .checked_add(pn_hwin)
        .map_or(false, |v| v <= expected)
        && candidate < (1u64 << 62) - pn_win
    {
        candidate += pn_win;
    } else if candidate > expected.saturating_add(pn_hwin) && candidate >= pn_win {
        candidate -= pn_win;
    }
    Some(candidate)
}

/// BBR-style max-bandwidth filter: highest delivery-rate sample within the
/// trailing `window` time interval ending at `now`.
pub fn bbr_max_bandwidth(samples: &[(f64, f64)], now: f64, window: f64) -> f64 {
    samples
        .iter()
        .filter(|(t, _)| *t <= now && *t >= now - window)
        .map(|(_, rate)| *rate)
        .fold(0.0, f64::max)
}

/// BBR pacing rate = pacing_gain × bottleneck bandwidth.
pub fn bbr_pacing_rate(btl_bw: f64, pacing_gain: f64) -> f64 {
    btl_bw * pacing_gain
}

/// BBR congestion window in bytes = cwnd_gain × bandwidth-delay product.
pub fn bbr_cwnd_bytes(btl_bw: f64, rt_prop: f64, cwnd_gain: f64) -> f64 {
    btl_bw * rt_prop * cwnd_gain
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Rendezvous (HRW) hashing: deterministically pick the node with the highest
/// score `hash(key, node)`. Adding a node only moves the keys that now prefer it.
pub fn rendezvous_pick(key: u64, nodes: &[u64]) -> Option<u64> {
    nodes
        .iter()
        .copied()
        .max_by_key(|&node| splitmix64(key ^ node.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quic_packet_numbers_round_trip() {
        for pn_len in 1..=4usize {
            let full = 0x1_2345u64;
            let truncated = encode_packet_number(full, pn_len).unwrap();
            let largest = full - 1;
            let decoded = decode_packet_number(largest, truncated, pn_len).unwrap();
            assert_eq!(decoded, full, "pn_len {pn_len}");
        }
        assert_eq!(encode_packet_number(42, 0), None);
        assert_eq!(encode_packet_number(42, 5), None);
        assert_eq!(decode_packet_number(0, 0, 0), None);
        assert_eq!(decode_packet_number(0, 0, 5), None);

        // Reconstruction around a 16-bit window boundary.
        let full = 0x1_0005u64;
        let trunc = encode_packet_number(full, 2).unwrap();
        assert_eq!(trunc, 5);
        assert_eq!(decode_packet_number(full - 10, trunc, 2), Some(full));
        assert_eq!(decode_packet_number(65_535, trunc, 2), Some(full));
        // A truncated value that would land far above the expected range is
        // folded down by one window (expected = 0x10001, candidate 0x100ff -> 0xffff).
        let old = decode_packet_number(0x1_0000, 0xffff, 1).unwrap();
        assert_eq!(old, 0xffff);
    }

    #[test]
    fn bbr_filters_bandwidth_and_computes_pacing_and_cwnd() {
        let samples = [(0.0, 10.0), (5.0, 30.0), (9.0, 20.0)];
        // Window [5, 10] includes t=5 and t=9.
        assert_eq!(bbr_max_bandwidth(&samples, 10.0, 5.0), 30.0);
        // Window [2, 10] includes all three.
        assert_eq!(bbr_max_bandwidth(&samples, 10.0, 8.0), 30.0);
        // Short window [7, 10] only sees t=9.
        assert_eq!(bbr_max_bandwidth(&samples, 10.0, 3.0), 20.0);
        // No recent samples -> zero.
        assert_eq!(bbr_max_bandwidth(&samples, 20.0, 5.0), 0.0);

        // 100 Mbps = 12.5 MB/s, 100 ms RTT.
        let btl_bw = 12_500_000.0;
        let rt_prop = 0.1;
        assert_eq!(bbr_pacing_rate(btl_bw, 1.25), 15_625_000.0);
        assert_eq!(bbr_cwnd_bytes(btl_bw, rt_prop, 2.0), 2_500_000.0);
    }

    #[test]
    fn rendezvous_hashing_is_deterministic_and_minimizes_movement() {
        assert_eq!(rendezvous_pick(7, &[]), None);
        let nodes = [1u64, 2, 3, 4];
        for key in 0..1000 {
            let pick = rendezvous_pick(key, &nodes).unwrap();
            assert!(nodes.contains(&pick));
            assert_eq!(rendezvous_pick(key, &nodes), Some(pick));
        }

        // Every node receives a non-trivial share of keys.
        for node in nodes {
            let count = (0..1000)
                .filter(|&key| rendezvous_pick(key, &nodes) == Some(node))
                .count();
            assert!(count > 100, "node {node} got only {count} keys");
        }

        // Adding a fifth node only remaps a minority of keys (~20%).
        let mut with_new = nodes.to_vec();
        with_new.push(5);
        let moved = (0..1000)
            .filter(|&key| rendezvous_pick(key, &nodes) != rendezvous_pick(key, &with_new))
            .count();
        assert!(moved > 100 && moved < 400, "unexpected remap count {moved}");
    }
}
