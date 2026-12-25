//! ALG-09: Burrows-Wheeler Transform & Move-To-Front — Reference Solution.

pub fn bwt_encode(input: &[u8]) -> (Vec<u8>, usize) {
    let n = input.len();
    if n == 0 {
        return (Vec::new(), 0);
    }

    let mut rotations: Vec<usize> = (0..n).collect();
    rotations.sort_by(|&a, &b| {
        for k in 0..n {
            let ca = input[(a + k) % n];
            let cb = input[(b + k) % n];
            if ca != cb {
                return ca.cmp(&cb);
            }
        }
        std::cmp::Ordering::Equal
    });

    let mut last_col = Vec::with_capacity(n);
    let mut primary_idx = 0;
    for (row, &start) in rotations.iter().enumerate() {
        if start == 0 {
            primary_idx = row;
        }
        last_col.push(input[(start + n - 1) % n]);
    }
    (last_col, primary_idx)
}

pub fn bwt_decode(last_col: &[u8], primary_idx: usize) -> Vec<u8> {
    let n = last_col.len();
    if n == 0 {
        return Vec::new();
    }

    let mut counts = [0usize; 256];
    for &b in last_col {
        counts[b as usize] += 1;
    }

    let mut starts = [0usize; 256];
    let mut total = 0usize;
    for s in 0..256 {
        starts[s] = total;
        total += counts[s];
    }

    // Build LF-mapping: row i in last_col maps to its matching row in first_col.
    let mut seen = [0usize; 256];
    let mut lf = vec![0usize; n];
    for (i, &b) in last_col.iter().enumerate() {
        let s = b as usize;
        lf[i] = starts[s] + seen[s];
        seen[s] += 1;
    }

    let mut out = vec![0u8; n];
    let mut idx = primary_idx;
    for pos in (0..n).rev() {
        out[pos] = last_col[idx];
        idx = lf[idx];
    }
    out
}

pub fn mtf_encode(input: &[u8]) -> Vec<u8> {
    let mut alphabet: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut out = Vec::with_capacity(input.len());

    for &b in input {
        let pos = alphabet.iter().position(|&c| c == b).unwrap();
        out.push(pos as u8);
        alphabet[..=pos].rotate_right(1);
    }
    out
}

pub fn mtf_decode(encoded: &[u8]) -> Vec<u8> {
    let mut alphabet: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut out = Vec::with_capacity(encoded.len());

    for &idx in encoded {
        let pos = idx as usize;
        let b = alphabet[pos];
        out.push(b);
        alphabet[..=pos].rotate_right(1);
    }
    out
}
