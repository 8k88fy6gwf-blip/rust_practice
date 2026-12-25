//! Project 114: DNA Data Storage Codec & Error-Correcting Synthesis Pipeline
//!
//! Pure-`std` rotating ternary (Goldman-style) DNA encoder/decoder guaranteeing
//! zero homopolymer runs (max run length == 1), GC-content analysis, and
//! majority-vote consensus strand reconstruction.

const BASES: [u8; 4] = [b'A', b'C', b'G', b'T'];

fn base_to_idx(b: u8) -> Result<usize, String> {
    match b {
        b'A' => Ok(0),
        b'C' => Ok(1),
        b'G' => Ok(2),
        b'T' => Ok(3),
        other => Err(format!("invalid nucleotide byte: {other}")),
    }
}

/// Encodes arbitrary bytes into a homopolymer-free DNA string (`A`/`C`/`G`/`T`)
/// using 6 rotating base-3 symbols per byte.
pub fn encode_dna(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 6);
    let mut prev = 0usize; // virtual starting base 'A'
    for &byte in bytes {
        let mut val = byte as usize;
        let mut trits = [0usize; 6];
        for t in trits.iter_mut().rev() {
            *t = val % 3;
            val /= 3;
        }
        for t in trits {
            let next = (prev + 1 + t) % 4;
            out.push(BASES[next] as char);
            prev = next;
        }
    }
    out
}

/// Decodes a DNA string produced by `encode_dna` back into the original bytes.
pub fn decode_dna(dna: &str) -> Result<Vec<u8>, String> {
    let raw = dna.as_bytes();
    if raw.len() % 6 != 0 {
        return Err("DNA length must be a multiple of 6".into());
    }
    let mut prev = 0usize;
    let mut out = Vec::with_capacity(raw.len() / 6);
    for chunk in raw.chunks_exact(6) {
        let mut val = 0usize;
        for &b in chunk {
            let cur = base_to_idx(b)?;
            if cur == prev {
                return Err("homopolymer violation encountered during decode".into());
            }
            let trit = (cur + 4 - prev - 1) % 4;
            if trit >= 3 {
                return Err("invalid rotating trit".into());
            }
            val = val * 3 + trit;
            prev = cur;
        }
        if val > 255 {
            return Err(format!("decoded symbol {val} exceeds u8 range"));
        }
        out.push(val as u8);
    }
    Ok(out)
}

/// Returns the fraction of `G` and `C` bases in `[0.0, 1.0]`.
pub fn gc_fraction(dna: &str) -> f64 {
    if dna.is_empty() {
        return 0.0;
    }
    let gc = dna.bytes().filter(|&b| b == b'G' || b == b'C').count();
    gc as f64 / dna.len() as f64
}

/// Returns the length of the longest consecutive identical-base run.
pub fn max_homopolymer(dna: &str) -> usize {
    let mut best = 0usize;
    let mut cur = 0usize;
    let mut prev: Option<u8> = None;
    for b in dna.bytes() {
        if prev == Some(b) {
            cur += 1;
        } else {
            cur = 1;
            prev = Some(b);
        }
        best = best.max(cur);
    }
    best
}

/// Reconstructs a consensus DNA strand via column-wise majority voting.
pub fn consensus_strand(reads: &[&str]) -> Option<String> {
    let len = reads.first()?.len();
    if reads.iter().any(|r| r.len() != len) {
        return None;
    }
    let mut out = String::with_capacity(len);
    for col in 0..len {
        let mut counts = [0usize; 4];
        for r in reads {
            let idx = base_to_idx(r.as_bytes()[col]).ok()?;
            counts[idx] += 1;
        }
        let best = counts
            .iter()
            .enumerate()
            .max_by_key(|&(_, &c)| c)
            .map(|(i, _)| BASES[i] as char)?;
        out.push(best);
    }
    Some(out)
}
