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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Stop,
    Diag,
    Up,
    Left,
}

/// Compute the optimal local alignment between ASCII/byte sequences `a` and `b`.
pub fn smith_waterman(a: &[u8], b: &[u8], scoring: Scoring) -> LocalAlignment {
    let n = a.len();
    let m = b.len();
    let cols = m + 1;
    let mut dp = vec![0i32; (n + 1) * cols];
    let mut bt = vec![Dir::Stop; (n + 1) * cols];

    let mut best_score = 0i32;
    let mut best_i = 0usize;
    let mut best_j = 0usize;

    for i in 1..=n {
        for j in 1..=m {
            let sub = if a[i - 1] == b[j - 1] {
                scoring.match_score
            } else {
                scoring.mismatch_penalty
            };
            let diag = dp[(i - 1) * cols + (j - 1)] + sub;
            let up = dp[(i - 1) * cols + j] + scoring.gap_penalty;
            let left = dp[i * cols + (j - 1)] + scoring.gap_penalty;

            let mut score = 0;
            let mut dir = Dir::Stop;
            if diag > score {
                score = diag;
                dir = Dir::Diag;
            }
            if up > score {
                score = up;
                dir = Dir::Up;
            }
            if left > score {
                score = left;
                dir = Dir::Left;
            }

            let idx = i * cols + j;
            dp[idx] = score;
            bt[idx] = dir;

            if score > best_score {
                best_score = score;
                best_i = i;
                best_j = j;
            }
        }
    }

    let mut i = best_i;
    let mut j = best_j;
    let mut rev_a = Vec::new();
    let mut rev_b = Vec::new();

    while i > 0 || j > 0 {
        let idx = i * cols + j;
        if dp[idx] == 0 {
            break;
        }
        match bt[idx] {
            Dir::Diag => {
                rev_a.push(a[i - 1]);
                rev_b.push(b[j - 1]);
                i -= 1;
                j -= 1;
            }
            Dir::Up => {
                rev_a.push(a[i - 1]);
                rev_b.push(b'-');
                i -= 1;
            }
            Dir::Left => {
                rev_a.push(b'-');
                rev_b.push(b[j - 1]);
                j -= 1;
            }
            Dir::Stop => break,
        }
    }

    rev_a.reverse();
    rev_b.reverse();

    LocalAlignment {
        score: best_score,
        aligned_a: String::from_utf8(rev_a).unwrap_or_default(),
        aligned_b: String::from_utf8(rev_b).unwrap_or_default(),
        a_start: i,
        a_end: best_i,
        b_start: j,
        b_end: best_j,
    }
}
