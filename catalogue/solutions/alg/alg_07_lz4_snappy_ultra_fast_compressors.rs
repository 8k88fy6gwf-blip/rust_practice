//! ALG-07: LZ4-Style Ultra-Fast Block Compressor — Reference Solution.

const MIN_MATCH: usize = 4;
const HASH_BITS: usize = 12;
const HASH_SIZE: usize = 1 << HASH_BITS;
const MAX_OFFSET: usize = u16::MAX as usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lz4Error {
    Truncated,
    InvalidOffset,
    OutputOverflow,
}

fn hash4(data: &[u8], pos: usize) -> usize {
    let v = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
    ((v.wrapping_mul(2654435761)) >> (32 - HASH_BITS)) as usize
}

fn write_ext_len(out: &mut Vec<u8>, mut extra: usize) {
    while extra >= 255 {
        out.push(255);
        extra -= 255;
    }
    out.push(extra as u8);
}

fn read_ext_len(input: &[u8], pos: &mut usize, base: usize) -> Result<usize, Lz4Error> {
    let mut len = base;
    if base == 15 {
        loop {
            if *pos >= input.len() {
                return Err(Lz4Error::Truncated);
            }
            let b = input[*pos];
            *pos += 1;
            len = len.checked_add(b as usize).ok_or(Lz4Error::OutputOverflow)?;
            if b < 255 {
                break;
            }
        }
    }
    Ok(len)
}

pub fn lz4_compress(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(input.len() + input.len() / 16 + 8);
    let mut table = vec![u32::MAX; HASH_SIZE];
    let mut anchor = 0usize;
    let mut pos = 0usize;

    while pos + MIN_MATCH <= input.len() {
        let h = hash4(input, pos);
        let candidate = table[h];
        table[h] = pos as u32;

        if candidate != u32::MAX {
            let cand = candidate as usize;
            let offset = pos - cand;
            if offset > 0
                && offset <= MAX_OFFSET
                && input[cand..cand + MIN_MATCH] == input[pos..pos + MIN_MATCH]
            {
                let mut match_len = MIN_MATCH;
                while pos + match_len < input.len()
                    && input[cand + match_len] == input[pos + match_len]
                {
                    match_len += 1;
                }

                let lit_len = pos - anchor;
                let lit_tok = lit_len.min(15) as u8;
                let mat_tok = (match_len - MIN_MATCH).min(15) as u8;
                out.push((lit_tok << 4) | mat_tok);

                if lit_len >= 15 {
                    write_ext_len(&mut out, lit_len - 15);
                }
                out.extend_from_slice(&input[anchor..pos]);

                out.extend_from_slice(&(offset as u16).to_le_bytes());
                if match_len - MIN_MATCH >= 15 {
                    write_ext_len(&mut out, match_len - MIN_MATCH - 15);
                }

                pos += match_len;
                anchor = pos;
                continue;
            }
        }
        pos += 1;
    }

    // Trailing literals sequence (no match offset follows).
    let lit_len = input.len() - anchor;
    if lit_len > 0 {
        let lit_tok = lit_len.min(15) as u8;
        out.push(lit_tok << 4);
        if lit_len >= 15 {
            write_ext_len(&mut out, lit_len - 15);
        }
        out.extend_from_slice(&input[anchor..]);
    }

    out
}

pub fn lz4_decompress(compressed: &[u8], max_output_len: usize) -> Result<Vec<u8>, Lz4Error> {
    if compressed.is_empty() {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    let mut pos = 0usize;

    while pos < compressed.len() {
        let token = compressed[pos];
        pos += 1;

        let lit_len = read_ext_len(compressed, &mut pos, (token >> 4) as usize)?;
        if pos + lit_len > compressed.len() {
            return Err(Lz4Error::Truncated);
        }
        if out.len() + lit_len > max_output_len {
            return Err(Lz4Error::OutputOverflow);
        }
        out.extend_from_slice(&compressed[pos..pos + lit_len]);
        pos += lit_len;

        if pos == compressed.len() {
            // Last sequence contains literals only.
            break;
        }

        if pos + 2 > compressed.len() {
            return Err(Lz4Error::Truncated);
        }
        let offset = u16::from_le_bytes([compressed[pos], compressed[pos + 1]]) as usize;
        pos += 2;
        if offset == 0 || offset > out.len() {
            return Err(Lz4Error::InvalidOffset);
        }

        let match_len = read_ext_len(compressed, &mut pos, (token & 0x0F) as usize)? + MIN_MATCH;
        if out.len() + match_len > max_output_len {
            return Err(Lz4Error::OutputOverflow);
        }

        // Byte-by-byte copy handles overlapping matches (e.g. offset == 1).
        for _ in 0..match_len {
            let b = out[out.len() - offset];
            out.push(b);
        }
    }

    Ok(out)
}
