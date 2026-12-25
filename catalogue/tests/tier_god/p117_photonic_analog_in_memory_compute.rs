#[test]
fn symmetric_quantization_round_trip_bounds_error() {
    let p = QuantParams { bits: 8, max_abs: 1.0 };
    assert_eq!(p.qmax(), 127);
    let q = quantize_scalar(0.33, &p);
    let rec = dequantize_scalar(q, &p);
    assert!((rec - 0.33).abs() <= p.scale());
    assert_eq!(quantize_scalar(5.0, &p), 127);
    assert_eq!(quantize_scalar(-5.0, &p), -127);
}

#[test]
fn higher_bit_precision_improves_snr() {
    let mat = vec![
        vec![0.8, -0.3, 0.5, 0.1],
        vec![-0.4, 0.9, -0.2, 0.6],
    ];
    let x = [0.7, -0.5, 0.2, 0.9];
    let ref_out: Vec<f64> = mat
        .iter()
        .map(|row| row.iter().zip(x.iter()).map(|(a, b)| a * b).sum())
        .collect();
    let low = analog_matvec(&mat, &x, 4, 4, &[0.0, 0.0]);
    let high = analog_matvec(&mat, &x, 8, 8, &[0.0, 0.0]);
    let s_low = evaluate_error(&ref_out, &low);
    let s_high = evaluate_error(&ref_out, &high);
    assert!(s_high.rmse < s_low.rmse);
    assert!(s_high.snr_db > s_low.snr_db);
}

#[test]
fn evaluate_error_handles_exact_match() {
    let stats = evaluate_error(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]);
    assert_eq!(stats.max_error, 0.0);
    assert_eq!(stats.rmse, 0.0);
    assert!(stats.snr_db.is_infinite());
}
