#[test]
fn adler32_official_vectors() {
    assert_eq!(adler32(b""), 0x0000_0001);
    assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    assert_eq!(adler32(b"a"), 0x0062_0062);
}

#[test]
fn canonical_codes_match_rfc_1951_example() {
    // RFC 1951 Section 3.2.2 example: A=3, B=3, C=3, D=3, E=3, F=2, G=4, H=4
    let lengths = [3u8, 3, 3, 3, 3, 2, 4, 4];
    let codes = canonical_huffman_codes(&lengths);
    assert_eq!(codes[5], Some((0b00, 2)));   // F
    assert_eq!(codes[0], Some((0b010, 3)));  // A
    assert_eq!(codes[1], Some((0b011, 3)));  // B
    assert_eq!(codes[2], Some((0b100, 3)));  // C
    assert_eq!(codes[3], Some((0b101, 3)));  // D
    assert_eq!(codes[4], Some((0b110, 3)));  // E
    assert_eq!(codes[6], Some((0b1110, 4))); // G
    assert_eq!(codes[7], Some((0b1111, 4))); // H
}

#[test]
fn huffman_lengths_satisfy_kraft_and_prefix_free() {
    let freqs = [45u64, 13, 12, 0, 16, 9, 5];
    let lengths = huffman_code_lengths(&freqs);
    assert_eq!(lengths[3], 0);
    // Most frequent symbol should have shortest code length.
    assert!(lengths[0] <= lengths[6]);

    // Kraft equality sum(2^-l) == 1.
    let kraft: f64 = lengths
        .iter()
        .filter(|&&l| l > 0)
        .map(|&l| 2f64.powi(-(l as i32)))
        .sum();
    assert!((kraft - 1.0).abs() < 1e-12);

    // Canonical codes are strictly prefix-free.
    let codes: Vec<(u32, u8)> = canonical_huffman_codes(&lengths)
        .into_iter()
        .flatten()
        .collect();
    for i in 0..codes.len() {
        for j in 0..codes.len() {
            if i == j {
                continue;
            }
            let (ci, li) = codes[i];
            let (cj, lj) = codes[j];
            if li <= lj {
                assert_ne!(ci, cj >> (lj - li), "prefix collision between {i} and {j}");
            }
        }
    }
}

#[test]
fn single_symbol_and_empty_huffman() {
    assert_eq!(huffman_code_lengths(&[0, 0, 0]), vec![0, 0, 0]);
    let one = huffman_code_lengths(&[0, 7, 0]);
    assert_eq!(one, vec![0, 1, 0]);
    assert_eq!(canonical_huffman_codes(&one), vec![None, Some((0, 1)), None]);
}
