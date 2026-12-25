//! Project 09 — Huffman & LZ77 Compression Utility (LZ77 Core) — Reference Solution

/// A single token in an LZ77 compressed stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LzToken {
    /// Emits a single literal byte.
    Literal(u8),
    /// Copies `len` bytes starting `dist` bytes behind the current output cursor.
    /// `len` may exceed `dist` (run-length style overlapping copy).
    Match { dist: usize, len: usize },
}

const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;

/// Compresses `input` using a sliding window of `window_size` bytes and minimum
/// match length of 3 bytes.
pub fn lz77_compress(input: &[u8], window_size: usize) -> Vec<LzToken> {
    let mut tokens = Vec::new();
    let mut pos = 0;

    while pos < input.len() {
        let win_start = pos.saturating_sub(window_size);
        let max_len = (input.len() - pos).min(MAX_MATCH);
        let mut best_len = 0;
        let mut best_dist = 0;

        if max_len >= MIN_MATCH {
            for cand in win_start..pos {
                let mut len = 0;
                while len < max_len && input[cand + len] == input[pos + len] {
                    len += 1;
                }
                if len >= MIN_MATCH && len > best_len {
                    best_len = len;
                    best_dist = pos - cand;
                    if best_len == max_len {
                        break;
                    }
                }
            }
        }

        if best_len >= MIN_MATCH {
            tokens.push(LzToken::Match {
                dist: best_dist,
                len: best_len,
            });
            pos += best_len;
        } else {
            tokens.push(LzToken::Literal(input[pos]));
            pos += 1;
        }
    }

    tokens
}

/// Decompresses an LZ77 token stream, returning `Err` on invalid back-references.
pub fn lz77_decompress(tokens: &[LzToken]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for &tok in tokens {
        match tok {
            LzToken::Literal(b) => out.push(b),
            LzToken::Match { dist, len } => {
                if dist == 0 || dist > out.len() {
                    return Err(format!(
                        "invalid back-reference distance {dist} at output length {}",
                        out.len()
                    ));
                }
                for _ in 0..len {
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            }
        }
    }
    Ok(out)
}
