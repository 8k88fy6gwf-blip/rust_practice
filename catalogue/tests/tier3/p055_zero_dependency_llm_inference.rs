#[test]
fn q8_0_quantize_dequantize_preserves_values_within_tolerance() {
    let src: Vec<f32> = (0..32).map(|i| (i as f32 - 16.0) * 0.25).collect();
    let blocks = quantize_q8_0(&src);
    assert_eq!(blocks.len(), 1);
    let recon = dequantize_q8_0(&blocks);
    for (a, b) in src.iter().zip(recon.iter()) {
        assert!((a - b).abs() < 0.05, "expected {a}, got {b}");
    }
}

#[test]
fn rms_norm_unit_scales_vector() {
    let x = [3.0_f32, 4.0];
    let w = [1.0_f32, 2.0];
    let y = rms_norm(&x, &w, 0.0);
    // rms = sqrt((9+16)/2) = sqrt(12.5)
    let rms = 12.5_f32.sqrt();
    assert!((y[0] - 3.0 / rms).abs() < 1e-5);
    assert!((y[1] - 8.0 / rms).abs() < 1e-5);
}

#[test]
fn matvec_q8_0_matches_float_dot_product() {
    let r0: Vec<f32> = (0..32).map(|i| (i % 5) as f32 - 2.0).collect();
    let r1: Vec<f32> = (0..32).map(|i| if i % 2 == 0 { 1.0 } else { -1.0 }).collect();
    let x: Vec<f32> = (0..32).map(|i| i as f32 * 0.1).collect();
    let rows = vec![quantize_q8_0(&r0), quantize_q8_0(&r1)];
    let got = matvec_q8_0(&rows, &x);
    let exp0: f32 = r0.iter().zip(&x).map(|(a, b)| a * b).sum();
    let exp1: f32 = r1.iter().zip(&x).map(|(a, b)| a * b).sum();
    assert!((got[0] - exp0).abs() < 0.5);
    assert!((got[1] - exp1).abs() < 0.5);
}
