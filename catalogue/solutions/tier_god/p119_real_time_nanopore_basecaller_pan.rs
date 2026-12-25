//! Project 119: Real-Time Nanopore Basecaller & Pan-Genome Graph Aligner
//!
//! Pure-`std` Burrows-Wheeler Transform (BWT), LF-mapping inversion, and
//! FM-index backward search over the DNA alphabet `{'$', 'A', 'C', 'G', 'T'}`.

fn sym_rank(b: u8) -> Result<usize, String> {
    match b {
        b'$' => Ok(0),
        b'A' => Ok(1),
        b'C' => Ok(2),
        b'G' => Ok(3),
        b'T' => Ok(4),
        other => Err(format!("invalid DNA symbol byte: {other}")),
    }
}

fn prepare_text(text: &str) -> Result<Vec<u8>, String> {
    let mut s = text.as_bytes().to_vec();
    if !s.ends_with(b"$") {
        s.push(b'$');
    }
    let sentinel_count = s.iter().filter(|&&b| b == b'$').count();
    if sentinel_count != 1 {
        return Err("sentinel '$' must appear at most once at end".into());
    }
    for &b in &s {
        let _ = sym_rank(b)?;
    }
    Ok(s)
}

fn build_sa(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut sa: Vec<usize> = (0..n).collect();
    sa.sort_by(|&a, &b| s[a..].cmp(&s[b..]));
    sa
}

/// Builds the Burrows-Wheeler Transform of a DNA string (appending `$` if absent).
pub fn build_bwt(text: &str) -> Result<String, String> {
    let s = prepare_text(text)?;
    let n = s.len();
    let sa = build_sa(&s);
    let mut bwt = String::with_capacity(n);
    for idx in sa {
        let prev = if idx == 0 { n - 1 } else { idx - 1 };
        bwt.push(s[prev] as char);
    }
    Ok(bwt)
}

fn build_tables(bwt: &[u8]) -> Result<([usize; 5], Vec<[usize; 5]>), String> {
    let mut counts = [0usize; 5];
    let mut occ = Vec::with_capacity(bwt.len() + 1);
    occ.push(counts);
    for &b in bwt {
        let r = sym_rank(b)?;
        counts[r] += 1;
        occ.push(counts);
    }
    let mut c_table = [0usize; 5];
    let mut sum = 0usize;
    for i in 0..5 {
        c_table[i] = sum;
        sum += counts[i];
    }
    Ok((c_table, occ))
}

/// Inverts a BWT string containing a unique `$` sentinel via LF-mapping.
pub fn invert_bwt(bwt: &str) -> Result<String, String> {
    let bytes = bwt.as_bytes();
    if bytes.iter().filter(|&&b| b == b'$').count() != 1 {
        return Err("BWT must contain exactly one '$' sentinel".to_string());
    }
    let (c_table, occ) = build_tables(bytes)?;
    let mut row = 0usize; // F[0] == '$', so L[0] is the last symbol before '$'
    let mut out = Vec::with_capacity(bytes.len().saturating_sub(1));
    for _ in 0..bytes.len() {
        let ch = bytes[row];
        if ch == b'$' {
            break;
        }
        out.push(ch);
        let r = sym_rank(ch)?;
        row = c_table[r] + occ[row][r];
    }
    out.reverse();
    String::from_utf8(out).map_err(|e| e.to_string())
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
        let s = prepare_text(text)?;
        let n = s.len();
        let sa = build_sa(&s);
        let bwt: Vec<u8> = sa
            .iter()
            .map(|&idx| s[if idx == 0 { n - 1 } else { idx - 1 }])
            .collect();
        let (c_table, occ) = build_tables(&bwt)?;
        Ok(Self {
            bwt,
            c_table,
            occ,
            sa,
        })
    }

    /// Returns the half-open suffix-array range `[lo, hi)` matching `pattern`.
    pub fn backward_search(&self, pattern: &str) -> (usize, usize) {
        let mut lo = 0usize;
        let mut hi = self.bwt.len();
        for &b in pattern.as_bytes().iter().rev() {
            let Ok(r) = sym_rank(b) else {
                return (0, 0);
            };
            lo = self.c_table[r] + self.occ[lo][r];
            hi = self.c_table[r] + self.occ[hi][r];
            if lo >= hi {
                return (0, 0);
            }
        }
        (lo, hi)
    }

    /// Returns the number of exact occurrences of `pattern` in the indexed sequence.
    pub fn count(&self, pattern: &str) -> usize {
        let (lo, hi) = self.backward_search(pattern);
        hi - lo
    }

    /// Returns all sorted 0-based starting offsets where `pattern` occurs.
    pub fn locate(&self, pattern: &str) -> Vec<usize> {
        let (lo, hi) = self.backward_search(pattern);
        let mut pos: Vec<usize> = self.sa[lo..hi].to_vec();
        pos.sort_unstable();
        pos
    }
}
