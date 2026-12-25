//! ALG-09: Burrows-Wheeler Transform & Move-To-Front (bzip2 Core).
//!
//! Reversible block-sorting transform using cyclic rotation sorting for forward
//! BWT, O(n) LF-mapping for inverse BWT, and Move-To-Front byte coding.

/// Compute the forward Burrows-Wheeler Transform of `input`.
///
/// Returns `(last_column, primary_index)` where `primary_index` is the row of
/// the original unrotated string in the sorted rotation matrix.
pub fn bwt_encode(input: &[u8]) -> (Vec<u8>, usize) {
    let _ = input;
    todo!()
}

/// Invert the Burrows-Wheeler Transform in O(n) time via LF-mapping.
pub fn bwt_decode(last_col: &[u8], primary_idx: usize) -> Vec<u8> {
    let _ = (last_col, primary_idx);
    todo!()
}

/// Move-To-Front encode `input` over the 256-symbol byte alphabet.
pub fn mtf_encode(input: &[u8]) -> Vec<u8> {
    let _ = input;
    todo!()
}

/// Move-To-Front decode `encoded` back into the original byte slice.
pub fn mtf_decode(encoded: &[u8]) -> Vec<u8> {
    let _ = encoded;
    todo!()
}
