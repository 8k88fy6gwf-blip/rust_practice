//! Project 20 — Knuth-Plass Line Breaker & Minimal PDF Writer
//!
//! Dynamic programming raggedness-minimizing line breaker (Knuth-Plass style,
//! cube-of-slack badness excluding the final line) plus a minimal valid
//! PDF 1.4 emitter with accurate byte-offset `xref` table.

/// Breaks `words` into lines of at most `max_width` characters, minimizing the
/// sum of `(max_width - line_len)^3` across all non-final lines.
///
/// A word longer than `max_width` occupies its own line.
pub fn knuth_plass_wrap(words: &[&str], max_width: usize) -> Vec<String> {
    todo!("DP from end to start picking the optimal break index for each word")
}

/// Emits a minimal valid single-page PDF 1.4 containing `lines` in Helvetica
/// with accurate 10-digit byte offsets in the `xref` table.
pub fn build_minimal_pdf(lines: &[String]) -> Vec<u8> {
    todo!("emit PDF header, 5 objects (Catalog/Pages/Page/Font/Content), xref, and trailer")
}
