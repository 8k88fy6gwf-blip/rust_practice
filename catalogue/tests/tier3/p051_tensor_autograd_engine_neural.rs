#[test]
fn matmul_computes_expected_product() {
    let a = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let b = Matrix::new(3, 2, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    let c = matmul(&a, &b);
    assert_eq!(c.rows, 2);
    assert_eq!(c.cols, 2);
    assert_eq!(c.data, vec![58.0, 64.0, 139.0, 154.0]);
}

#[test]
fn tape_backward_add_mul_matches_analytic_gradients() {
    // f(x, y) = (x * y) + (x * x) = x*y + x^2
    // df/dx = y + 2x, df/dy = x
    let mut tape = Tape::new();
    let x = tape.var(3.0);
    let y = tape.var(4.0);
    let xy = tape.mul(x, y);
    let xx = tape.mul(x, x);
    let f = tape.add(xy, xx);
    assert!((tape.value(f) - 21.0).abs() < 1e-12);
    let grads = tape.backward(f);
    assert!((grads[x] - 10.0).abs() < 1e-12);
    assert!((grads[y] - 3.0).abs() < 1e-12);
}

#[test]
fn tape_relu_gates_negative_gradient() {
    let mut tape = Tape::new();
    let a = tape.var(-2.0);
    let b = tape.var(5.0);
    let ra = tape.relu(a);
    let rb = tape.relu(b);
    let s = tape.add(ra, rb);
    assert_eq!(tape.value(s), 5.0);
    let grads = tape.backward(s);
    assert_eq!(grads[a], 0.0);
    assert_eq!(grads[b], 1.0);
}
