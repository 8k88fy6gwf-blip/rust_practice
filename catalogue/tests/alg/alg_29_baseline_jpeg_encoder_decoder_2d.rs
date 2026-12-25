#[test]
fn dc_block_concentrates_all_energy_in_zero_zero() {
    let block = [10.0; 64];
    let dct = dct2_8x8(&block);
    assert!((dct[0] - 80.0).abs() < 1e-10);
    for &c in &dct[1..] {
        assert!(c.abs() < 1e-10, "unexpected AC energy: {c}");
    }
}

#[test]
fn dct_idct_round_trip_and_parseval_energy() {
    let mut block = [0.0; 64];
    for i in 0..64 {
        block[i] = ((i * 37) % 256) as f64 - 128.0;
    }
    let coeffs = dct2_8x8(&block);
    let recon = idct2_8x8(&coeffs);

    let spatial_energy: f64 = block.iter().map(|v| v * v).sum();
    let freq_energy: f64 = coeffs.iter().map(|v| v * v).sum();
    assert!((spatial_energy - freq_energy).abs() < 1e-6);

    for i in 0..64 {
        assert!((block[i] - recon[i]).abs() < 1e-9);
    }
}

#[test]
fn zigzag_scan_and_unscan_are_exact_inverses() {
    let mut block = [0.0; 64];
    for i in 0..64 {
        block[i] = i as f64;
    }
    let z = zigzag_scan(&block);
    assert_eq!(&z[..6], &[0.0, 1.0, 8.0, 16.0, 9.0, 2.0]);
    assert_eq!(zigzag_unscan(&z), block);
}
