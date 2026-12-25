//! ALG-28: Smith-Waterman & FM-Index Sequence Aligner.
//!
//! Pure-`std` Smith-Waterman local sequence alignment with linear gap penalty,
//! match/mismatch scoring, and full traceback returning aligned strings.

/// Scoring scheme for Smith-Waterman local alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scoring {
    pub match_score: i32,
    pub mismatch_penalty: i32,
    pub gap_penalty: i32,
}

impl Default for Scoring {
    fn default() -> Self {
        Self {
            match_score: 2,
            mismatch_penalty: -1,
            gap_penalty: -2,
        }
    }
}

/// Optimal local alignment between substrings of query `a` and target `b`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalAlignment {
    pub score: i32,
    pub aligned_a: String,
    pub aligned_b: String,
    pub a_start: usize,
    pub a_end: usize,
    pub b_start: usize,
    pub b_end: usize,
}

/// Compute the optimal local alignment between ASCII/byte sequences `a` and `b`.
pub fn smith_waterman(a: &[u8], b: &[u8], scoring: Scoring) -> LocalAlignment {
    let _ = (a, b, scoring);
    todo!()
}
