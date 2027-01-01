#[test]
fn kernels_and_cholesky_properties() {
    let a = [0.0, 0.0];
    let b = [1.0, 0.0];
    assert!((rbf_kernel(&a, &b, 1.0) - (-0.5f64).exp()).abs() < 1e-12);
    assert!((matern32_kernel(&a, &a, 1.0) - 1.0).abs() < 1e-12);
    assert!(matern32_kernel(&a, &b, 1.0) > 0.0 && matern32_kernel(&a, &b, 1.0) < 1.0);
    let non_pd = vec![vec![1.0, 2.0], vec![2.0, 1.0]];
    assert!(cholesky(&non_pd).is_none());
    let pd = vec![vec![4.0, 1.0], vec![1.0, 3.0]];
    let l = cholesky(&pd).unwrap();
    let bvec = [1.0, 2.0];
    let x = cholesky_solve(&l, &bvec);
    let ax = [pd[0][0] * x[0] + pd[0][1] * x[1], pd[1][0] * x[0] + pd[1][1] * x[1]];
    assert!((ax[0] - 1.0).abs() < 1e-10 && (ax[1] - 2.0).abs() < 1e-10);
}

#[test]
fn gp_regression_interpolates_and_uncertainty_shrinks_near_data() {
    let xs: Vec<Vec<f64>> = (0..8).map(|i| vec![i as f64 * 0.5]).collect();
    let ys: Vec<f64> = xs.iter().map(|p| (p[0] * 1.3).sin()).collect();
    let gp = GaussianProcess::fit(&xs, &ys, Kernel::Rbf(0.7), 1e-4).unwrap();
    for (x, &y) in xs.iter().zip(&ys) {
        let (mean, var) = gp.predict(x);
        assert!((mean - y).abs() < 0.02, "fit mean {mean} vs {y}");
        assert!(var < 1e-2, "near-point variance {var}");
    }
    let (_, var_far) = gp.predict(&[10.0]);
    assert!(var_far > 0.5, "far variance {var_far}");
    let lml = gp.log_marginal_likelihood(&ys);
    assert!(lml.is_finite() && lml < 0.0);
    let (mean_mid, _) = gp.predict(&[1.75]);
    assert!(mean_mid > -1.5 && mean_mid < 1.5);
}

#[test]
fn kernel_ridge_denoises_and_fits_smooth_function() {
    let xs: Vec<Vec<f64>> = (0..20).map(|i| vec![i as f64 * 0.25]).collect();
    let ys: Vec<f64> = xs.iter().map(|p| (p[0] * 0.8).cos()).collect();
    let kr = KernelRidge::fit(&xs, &ys, Kernel::Matern32(0.8), 0.01).unwrap();
    let err: f64 = xs.iter().zip(&ys).map(|(x, y)| (kr.predict(x) - y).abs()).sum::<f64>() / ys.len() as f64;
    assert!(err < 0.05, "mean abs err {err}");
    assert!(kr.predict(&[2.5]).is_finite());
    assert!(KernelRidge::fit(&xs[..1], &ys[..1], Kernel::Rbf(1.0), 0.1).is_some());
}
