#[test]
fn degree_distribution_is_bounded_and_deterministic() {
    let mut rng = Lcg::new(42);
    let mut counts = [0usize; 11];
    for _ in 0..500 {
        let d = sample_degree(10, &mut rng, 0.05, 0.05);
        assert!((1..=10).contains(&d));
        counts[d] += 1;
    }
    let mut total = 0;
    for &c in &counts[1..] { assert!(c > 0); total += c; }
    assert_eq!(total, 500);
    let mut r1 = Lcg::new(7);
    let mut r2 = Lcg::new(7);
    for _ in 0..20 { assert_eq!(sample_degree(12, &mut r1, 0.05, 0.05), sample_degree(12, &mut r2, 0.05, 0.05)); }
}

#[test]
fn encodes_and_recovers_with_overhead() {
    let data = b"fountain codes recover lossless data from any sufficient set of symbols!".to_vec();
    let block_len = 8;
    let (symbols, k) = lt_encode(&data, block_len, 120, 1234);
    assert_eq!(k, (data.len() + block_len - 1) / block_len);
    assert_eq!(symbols.len(), 120);
    let decoded = lt_decode(&symbols, k, block_len).expect("decode with plenty of symbols");
    assert_eq!(&decoded[..data.len()], &data[..]);
    let overhead = decode_overhead(&data, block_len, 999, 100).expect("overhead within budget");
    assert!(overhead < 2 * k, "overhead {overhead} too high for k={k}");
}

#[test]
fn insufficient_symbols_fail_cleanly() {
    let data = vec![0xABu8; 64];
    let block_len = 8;
    let k = (data.len() + block_len - 1) / block_len;
    let (symbols, k) = lt_encode(&data, block_len, k - 1, 77);
    assert_eq!(lt_decode(&symbols, k, block_len), None);
    assert_eq!(lt_decode(&[], k, block_len), None);
}
