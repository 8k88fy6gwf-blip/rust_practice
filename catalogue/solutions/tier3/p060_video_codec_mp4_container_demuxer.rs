//! Project 60: Video Codec & MP4 Container Demuxer

use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// Computes the orthonormal 8-point 1D DCT-II of `input`.
pub fn dct_1d_8(input: &[f64; 8]) -> [f64; 8] {
    let mut out = [0.0_f64; 8];
    for (k, slot) in out.iter_mut().enumerate() {
        let scale = if k == 0 { 0.5 * FRAC_1_SQRT_2 } else { 0.5 };
        let mut sum = 0.0_f64;
        for (n, &x) in input.iter().enumerate() {
            let angle = PI * ((2 * n + 1) * k) as f64 / 16.0;
            sum += x * angle.cos();
        }
        *slot = scale * sum;
    }
    out
}

/// Computes the orthonormal 8-point 1D inverse DCT (DCT-III) of `coeffs`.
pub fn idct_1d_8(coeffs: &[f64; 8]) -> [f64; 8] {
    let mut out = [0.0_f64; 8];
    for (n, slot) in out.iter_mut().enumerate() {
        let mut sum = 0.0_f64;
        for (k, &c) in coeffs.iter().enumerate() {
            let scale = if k == 0 { 0.5 * FRAC_1_SQRT_2 } else { 0.5 };
            let angle = PI * ((2 * n + 1) * k) as f64 / 16.0;
            sum += scale * c * angle.cos();
        }
        *slot = sum;
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mp4Box<'a> {
    pub box_type: [u8; 4],
    pub payload: &'a [u8],
}

/// Parses sequential ISO BMFF (MP4) boxes supporting 32-bit size, 64-bit largesize (`size == 1`),
/// and extend-to-EOF (`size == 0`).
pub fn parse_mp4_boxes(data: &[u8]) -> Result<Vec<Mp4Box<'_>>, &'static str> {
    let mut pos = 0_usize;
    let mut boxes = Vec::new();
    while pos < data.len() {
        if pos + 8 > data.len() {
            return Err("truncated MP4 box header");
        }
        let size32 = u32::from_be_bytes(data[pos..pos + 4].try_into().unwrap()) as u64;
        let box_type: [u8; 4] = data[pos + 4..pos + 8].try_into().unwrap();
        let (header_len, total_size) = if size32 == 0 {
            (8_usize, (data.len() - pos) as u64)
        } else if size32 == 1 {
            if pos + 16 > data.len() {
                return Err("truncated MP4 64-bit largesize");
            }
            let large = u64::from_be_bytes(data[pos + 8..pos + 16].try_into().unwrap());
            (16_usize, large)
        } else {
            (8_usize, size32)
        };
        if total_size < header_len as u64 {
            return Err("invalid MP4 box size");
        }
        let end = pos
            .checked_add(usize::try_from(total_size).map_err(|_| "MP4 box size overflow")?)
            .ok_or("MP4 box offset overflow")?;
        if end > data.len() {
            return Err("truncated MP4 box payload");
        }
        boxes.push(Mp4Box {
            box_type,
            payload: &data[pos + header_len..end],
        });
        pos = end;
    }
    Ok(boxes)
}
