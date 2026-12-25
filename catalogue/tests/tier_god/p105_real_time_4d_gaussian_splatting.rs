#[test]
fn depth_ordering_determines_front_to_back_blend() {
    let back = Splat2D { x: 0.0, y: 0.0, sigma: 2.0, depth: 5.0, color: [0.0, 0.0, 1.0], opacity: 0.5 };
    let front = Splat2D { x: 0.0, y: 0.0, sigma: 2.0, depth: 1.0, color: [1.0, 0.0, 0.0], opacity: 0.5 };
    let (rgb, t) = composite_pixel(&[back, front], 0.0, 0.0, [0.0, 1.0, 0.0]);
    assert!((rgb[0] - 0.5).abs() < 1e-5);
    assert!((rgb[2] - 0.25).abs() < 1e-5);
    assert!((rgb[1] - 0.25).abs() < 1e-5);
    assert!((t - 0.25).abs() < 1e-5);
}

#[test]
fn alpha_decays_with_gaussian_distance() {
    let s = Splat2D { x: 0.0, y: 0.0, sigma: 1.0, depth: 1.0, color: [1.0; 3], opacity: 0.8 };
    let center = eval_alpha(&s, 0.0, 0.0);
    let edge = eval_alpha(&s, 2.0, 0.0);
    assert!((center - 0.8).abs() < 1e-6);
    assert!(edge < center * 0.2);
}

#[test]
fn analytical_color_grad_matches_finite_difference() {
    let splats = vec![
        Splat2D { x: 1.0, y: 1.0, sigma: 1.5, depth: 2.0, color: [0.2, 0.4, 0.6], opacity: 0.6 },
        Splat2D { x: 1.0, y: 1.0, sigma: 1.5, depth: 0.5, color: [0.9, 0.1, 0.3], opacity: 0.5 },
    ];
    let grads = color_grad(&splats, 1.2, 0.8, [1.0, 0.5, -0.2]);
    let eps = 1e-3;
    for i in 0..splats.len() {
        let mut p = splats.clone();
        p[i].color[0] += eps;
        let (r1, _) = composite_pixel(&p, 1.2, 0.8, [0.0; 3]);
        p[i].color[0] -= 2.0 * eps;
        let (r2, _) = composite_pixel(&p, 1.2, 0.8, [0.0; 3]);
        let fd = (r1[0] - r2[0]) / (2.0 * eps);
        assert!((grads[i][0] - fd).abs() < 1e-3);
    }
}

#[test]
fn render_tile_produces_expected_dimensions() {
    let s = Splat2D { x: 2.5, y: 2.5, sigma: 1.0, depth: 1.0, color: [1.0, 0.0, 0.0], opacity: 0.9 };
    let img = render_tile(&[s], 5, 5, [0.0; 3]);
    assert_eq!(img.len(), 25);
    assert!(img[12][0] > img[0][0]);
}
