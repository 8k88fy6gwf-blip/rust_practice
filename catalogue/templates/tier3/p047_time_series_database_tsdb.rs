//! Project 47: Time-Series Database (TSDB)
//!
//! Gorilla-style delta-of-delta bit-packed timestamp encoder and decoder.

/// Compresses a sequence of timestamps using Gorilla delta-of-delta bit-packing.
pub fn encode_timestamps_gorilla(timestamps: &[i64]) -> Vec<u8> {
    let _ = timestamps;
    todo!("bit-pack timestamps using delta-of-delta buckets")
}

/// Decompresses `count` timestamps previously encoded with `encode_timestamps_gorilla`.
pub fn decode_timestamps_gorilla(bytes: &[u8], count: usize) -> Result<Vec<i64>, &'static str> {
    let _ = (bytes, count);
    todo!("decode Gorilla delta-of-delta bitstream")
}
