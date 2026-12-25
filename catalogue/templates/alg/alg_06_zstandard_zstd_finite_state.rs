//! ALG-06: Finite State Entropy / rANS Entropy Coding.
//!
//! Pure-`std` 32-bit range Asymmetric Numeral Systems (rANS) byte encoder and
//! decoder using a normalized 12-bit (`M = 4096`) frequency table and exact
//! LIFO byte renormalization.

/// Encoded rANS stream together with the compact symbol frequency model needed
/// to reconstruct the original bytes losslessly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RansEncoded {
    /// Sparse list of `(symbol, normalized_freq)` entries summing to `4096`.
    pub freqs: Vec<(u8, u16)>,
    /// Final encoder state.
    pub state: u32,
    /// Renormalized output bytes emitted in reverse decode order.
    pub bytes: Vec<u8>,
    /// Original uncompressed byte length.
    pub len: usize,
}

/// Errors encountered during rANS decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RansError {
    InvalidFrequencyTable,
    UnexpectedEndOfStream,
}

/// Encode `input` bytes using 32-bit rANS with normalized frequencies (`M = 4096`).
pub fn rans_encode(input: &[u8]) -> RansEncoded {
    let _ = input;
    todo!()
}

/// Decode a `RansEncoded` payload back into the exact original bytes.
pub fn rans_decode(encoded: &RansEncoded) -> Result<Vec<u8>, RansError> {
    let _ = encoded;
    todo!()
}
