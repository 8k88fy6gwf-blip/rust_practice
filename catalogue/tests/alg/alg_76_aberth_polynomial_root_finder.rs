fn close(a: f64, b: f64, tol: f64) -> bool { (a - b).abs() < tol }

#[test]
fn cubic_with_known_real_roots() {
    // (z-1)(z-2)(z-3) = z^3 - 6z^2 + 11z - 6
    let coeffs = [-6.0, 11.0, -6.0, 1.0];
    let mut roots = find_roots(&coeffs);
    roots.sort_by(|a, b| a.re.partial_cmp(&b.re).unwrap());
    assert_eq!(roots.len(), 3);
    for (r, expected) in roots.iter().zip([1.0, 2.0, 3.0]) {
        assert!(close(r.re, expected, 1e-7) && close(r.im, 0.0, 1e-7), "root {:?}", r);
    }
    assert!(roots.iter().all(|r| eval_poly(&coeffs.map(|x| super::Complex::new(x, 0.0)), *r).abs() < 1e-6));
}

#[test]
fn complex_conjugate_roots_and_quartic() {
    // z^2 + 1
    let r = find_roots(&[1.0, 0.0, 1.0]);
    assert_eq!(r.len(), 2);
    assert!(r.iter().any(|z| close(z.re, 0.0, 1e-8) && close(z.im, 1.0, 1e-8)));
    assert!(r.iter().any(|z| close(z.re, 0.0, 1e-8) && close(z.im, -1.0, 1e-8)));
    // (z^2+1)(z^2-4) = z^4 - 3z^2 - 4
    let q = find_roots(&[-4.0, 0.0, -3.0, 0.0, 1.0]);
    assert_eq!(q.len(), 4);
    let c: Vec<super::Complex> = [-4.0, 0.0, -3.0, 0.0, 1.0].iter().map(|&x| super::Complex::new(x, 0.0)).collect();
    for z in &q { assert!(eval_poly(&c, *z).abs() < 1e-5, "residual at {:?}", z); }
}

#[test]
fn linear_and_leading_zero_handling() {
    let r = find_roots(&[2.0, -4.0]);
    assert_eq!(r.len(), 1);
    assert!(close(r[0].re, 0.5, 1e-10) && close(r[0].im, 0.0, 1e-10));
    let r2 = find_roots(&[1.0, 1.0, 0.0, 0.0]);
    assert_eq!(r2.len(), 1);
    assert!(close(r2[0].re, -1.0, 1e-10));
    assert!(find_roots(&[5.0]).is_empty());
}
