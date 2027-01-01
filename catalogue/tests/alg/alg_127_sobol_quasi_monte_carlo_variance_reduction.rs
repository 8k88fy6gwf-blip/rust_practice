#[test]
fn sobol_points_are_stratified_and_integrate_smooth_functions() {
    let pts = sobol_sequence(1024);
    assert_eq!(pts.len(), 1024);
    assert!(pts.iter().all(|&(x, y)| (0.0..1.0).contains(&x) && (0.0..1.0).contains(&y)));
    let (first_x, first_y) = pts[1];
    assert!((first_x - 0.5).abs() < 1e-12 && (first_y - 0.5).abs() < 1e-12);
    let (x2, y2) = pts[2];
    assert!((x2 - 0.75).abs() < 1e-12 && (y2 - 0.25).abs() < 1e-12);
    let xy = sobol_integrate(|x, y| x * y, 1024);
    assert!((xy - 0.25).abs() < 2e-3, "integral xy {xy}");
    let sum_sq = sobol_integrate(|x, y| x * x + y * y, 1024);
    assert!((sum_sq - 2.0 / 3.0).abs() < 3e-3, "integral sq {sum_sq}");
}

#[test]
fn antithetic_sampling_reduces_variance_for_linear_function() {
    let (plain, plain_se) = plain_mc_integrate(|x| x, 4096, 7);
    let (anti, anti_se) = antithetic_integrate(|x| x, 4096, 7);
    assert!((plain - 0.5).abs() < 0.05);
    assert!((anti - 0.5).abs() < 1e-12);
    assert!(anti_se < plain_se * 0.01 && plain_se > 0.0, "anti_se {anti_se}, plain {plain_se}");
    let (q, _) = antithetic_integrate(|x| x * x * x, 2048, 11);
    assert!((q - 0.25).abs() < 0.01);
}

#[test]
fn control_variates_reduce_error_with_correlated_helper() {
    let h: Vec<f64> = (1..=200).map(|i| i as f64 / 200.0).collect();
    let known_h_mean = 0.5;
    let g: Vec<f64> = h.iter().enumerate().map(|(i, &v)| v * v + ((i % 7) as f64 - 3.0) * 0.02).collect();
    let g_mean = g.iter().sum::<f64>() / g.len() as f64;
    let adjusted = control_variate_estimate(&g, &h, known_h_mean).unwrap();
    let true_mean = 1.0 / 3.0;
    assert!((adjusted - true_mean).abs() < (g_mean - true_mean).abs(), "adjusted {adjusted} raw {g_mean}");
    assert!(control_variate_estimate(&[1.0], &[1.0], 0.0).is_some());
    assert!(control_variate_estimate(&[], &[], 0.0).is_none());
    assert!(control_variate_estimate(&[1.0], &[1.0, 2.0], 0.0).is_none());
}
