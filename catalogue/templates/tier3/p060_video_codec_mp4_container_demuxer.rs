//! Project 60: Video Codec & MP4 Container Demuxer
//!
//! Orthonormal 8-point 1D DCT-II / IDCT-III transforms and an ISO BMFF (MP4)
//! top-level box header parser.

/// Computes the orthonormal 8-point 1D DCT-II of `input`.
pub fn dct_1d_8(input: &[f64; 8]) -> [f64; 8] {
    let _ = input;
    todo!("implement orthonormal 8-point DCT-II")
}

/// Computes the orthonormal 8-point 1D inverse DCT (DCT-III) of `coeffs`.
pub fn idct_1d_8(coeffs: &[f64; 8]) -> [f64; 8] {
    let _ = coeffs;
    todo!("implement orthonormal 8-point IDCT-III")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mp4Box<'a> {
    pub box_type: [u8; 4],
    pub payload: &'a [u8],
}

/// Parses sequential ISO BMFF (MP4) boxes supporting 32-bit size, 64-bit largesize (`size == 1`),
/// and extend-to-EOF (`size == 0`).
pub fn parse_mp4_boxes(data: &[u8]) -> Result<Vec<Mp4Box<'_>>, &'static str> {
    let _ = data;
    todo!("parse MP4 box headers and payloads")
}
