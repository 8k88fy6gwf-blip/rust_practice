fn eval_expr(a: f64, b: f64, c: f64) -> f64 {
    let mut t = Tape::new();
    let va = t.leaf(a);
    let vb = t.leaf(b);
    let vc = t.leaf(c);
    let prod = t.mul(va, vb);
    let sum = t.add(prod, vc);
    let th = t.tanh(sum);
    let diff = t.sub(va, vb);
    let r = t.relu(diff);
    let out = t.add(th, r);
    t.value(out)
}

#[test]
fn autograd_matches_finite_differences() {
    let (a, b, c) = (1.2, -0.5, 0.3);
    let mut t = Tape::new();
    let va = t.leaf(a);
    let vb = t.leaf(b);
    let vc = t.leaf(c);
    let prod = t.mul(va, vb);
    let sum = t.add(prod, vc);
    let th = t.tanh(sum);
    let diff = t.sub(va, vb);
    let r = t.relu(diff);
    let out = t.add(th, r);
    let grads = t.backward(out);

    let h = 1e-6;
    let da = (eval_expr(a + h, b, c) - eval_expr(a - h, b, c)) / (2.0 * h);
    let db = (eval_expr(a, b + h, c) - eval_expr(a, b - h, c)) / (2.0 * h);
    let dc = (eval_expr(a, b, c + h) - eval_expr(a, b, c - h)) / (2.0 * h);

    assert!((grads[va.0] - da).abs() < 1e-7);
    assert!((grads[vb.0] - db).abs() < 1e-7);
    assert!((grads[vc.0] - dc).abs() < 1e-7);
}

#[test]
fn fanout_accumulates_gradients_correctly() {
    // f(x) = x * x + x => f'(3) = 7
    let mut t = Tape::new();
    let x = t.leaf(3.0);
    let x2 = t.mul(x, x);
    let y = t.add(x2, x);
    let grads = t.backward(y);
    assert!((t.value(y) - 12.0).abs() < 1e-12);
    assert!((grads[x.0] - 7.0).abs() < 1e-12);
}

#[test]
fn adamw_exact_first_step_with_decoupled_decay() {
    let mut opt = AdamW::new(1, 0.1, 0.9, 0.999, 1e-8, 0.01);
    let mut params = [2.0];
    let grads = [1.0];
    opt.step(&mut params, &grads);
    // Decayed: 2.0 - 0.1 * 0.01 * 2.0 = 1.998
    // Bias-corrected m_hat = 1.0, v_hat = 1.0 => step = -0.1 * 1 / (1 + 1e-8)
    let expected = 1.998 - 0.1 / (1.0 + 1e-8);
    assert!((params[0] - expected).abs() < 1e-10);
}

#[test]
fn adamw_converges_on_quadratic_bowl() {
    let mut opt = AdamW::new(2, 0.1, 0.9, 0.999, 1e-8, 0.0);
    let mut params = [5.0, -4.0];
    for _ in 0..200 {
        let mut t = Tape::new();
        let x = t.leaf(params[0]);
        let y = t.leaf(params[1]);
        let tx = t.leaf(1.0);
        let ty = t.leaf(-2.0);
        let dx = t.sub(x, tx);
        let dy = t.sub(y, ty);
        let dx2 = t.mul(dx, dx);
        let dy2 = t.mul(dy, dy);
        let loss = t.add(dx2, dy2);
        let g = t.backward(loss);
        opt.step(&mut params, &[g[x.0], g[y.0]]);
    }
    assert!((params[0] - 1.0).abs() < 1e-2);
    assert!((params[1] + 2.0).abs() < 1e-2);
}
