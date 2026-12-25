//! Project 119: Real-Time Nanopore Basecaller & Pan-Genome Graph Aligner
//!
//! Pure-`std` Burrows-Wheeler Transform (BWT), LF-mapping inversion, and
//! FM-index backward search over the DNA alphabet `{'$', 'A', 'C', 'G', 'T'}`.

/// Builds the Burrows-Wheeler Transform of a DNA string (appending `$` if absent).
pub fn build_bwt(text: &str) -> Result<String, String> {
    let _ = text;
    todo!("validate DNA alphabet, build suffix array, and extract BWT")
}

/// Inverts a BWT string containing a unique `$` sentinel via LF-mapping.
pub fn invert_bwt(bwt: &str) -> Result<String, String> {
    let _ = bwt;
    todo!("invert BWT using LF-mapping and strip trailing sentinel")
}

/// Compressed FM-index supporting exact DNA backward search, count, and locate.
pub struct FmIndex {
    bwt: Vec<u8>,
    c_table: [usize; 5],
    occ: Vec<[usize; 5]>,
    sa: Vec<usize>,
}

impl FmIndex {
    /// Constructs an FM-index over `text` (valid DNA chars `A/C/G/T`, optional trailing `$`).
    pub fn new(text: &str) -> Result<Self, String> {
        let _ = text;
        todo!("build suffix array, BWT, C-table, and Occ prefix table")
    }

    /// Returns the half-open suffix-array range `[lo, hi)` matching `pattern`.
    pub fn backward_search(&self, pattern: &str) -> (usize, usize) {
        let _ = pattern;
        todo!("run FM-index backward search over pattern bytes in reverse")
    }

    /// Returns the number of exact occurrences of `pattern` in the indexed sequence.
    pub fn count(&self, pattern: &str) -> usize {
        let _ = pattern;
        todo!("return hi - lo from backward_search")
    }

    /// Returns all sorted 0-based starting offsets where `pattern` occurs.
    pub fn locate(&self, pattern: &str) -> Vec<usize> {
        let _ = pattern;
        todo!("collect and sort suffix-array positions in [lo, hi)")
    }
}
