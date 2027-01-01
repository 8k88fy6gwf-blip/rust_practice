use super::*;

#[test]
fn logistic_regression_separates_linear_data() {
    let mut x = Vec::new();
    let mut y = Vec::new();
    for i in 0..40 {
        let a = i as f64 * 0.1 - 2.0;
        x.push(vec![a, a + 0.5]);
        y.push(if a > 0.0 { 1 } else { 0 });
    }
    let model = LogisticRegression::fit(&x, &y, 0.5, 400, 1e-4);
    assert!(model.accuracy(&x, &y) > 0.97);
    let p = model.predict_proba(&[3.0, 3.0]);
    assert!(p > 0.9 && p <= 1.0);
    let q = model.predict_proba(&[-3.0, -3.0]);
    assert!(q < 0.1 && q >= 0.0);
}

#[test]
fn softmax_classifies_three_centers() {
    let centers = [[-3.0, 0.0], [0.0, 3.0], [3.0, 0.0]];
    let mut x = Vec::new();
    let mut y = Vec::new();
    for (c, center) in centers.iter().enumerate() {
        for i in 0..15 {
            let off = (i as f64 - 7.0) * 0.03;
            x.push(vec![center[0] + off, center[1] - off]);
            y.push(c);
        }
    }
    let model = SoftmaxRegression::fit(&x, &y, 3, 0.5, 400, 1e-4);
    assert!(model.accuracy(&x, &y) > 0.95);
    let probs = model.predict_proba(&[3.1, -0.1]);
    assert!((probs.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert_eq!(model.predict(&[3.1, -0.1]), 2);
    assert_eq!(softmax(&[1000.0, 1000.0]).iter().map(|v| *v - 0.5).map(f64::abs).fold(0.0, f64::max) < 1e-12, true);
}

#[test]
fn metrics_auc_log_loss_and_confusion() {
    assert_eq!(roc_auc(&[0, 0, 1, 1], &[0.1, 0.4, 0.35, 0.8]), 0.75);
    assert_eq!(roc_auc(&[0, 1], &[0.9, 0.1]), 0.0);
    assert_eq!(roc_auc(&[0, 1], &[0.5, 0.5]), 0.5);
    assert!((log_loss(&[1, 0], &[0.5, 0.5]) - 2.0f64.ln()).abs() < 1e-12);
    assert!(log_loss(&[1], &[1.0]).abs() < 1e-9);
    let cm = confusion_matrix(&[0, 0, 1, 1, 1], &[0, 1, 1, 1, 0], 2);
    assert_eq!(cm, vec![vec![1, 1], vec![1, 2]]);
    assert!((accuracy(&[0, 1, 1], &[0, 1, 0]) - 2.0 / 3.0).abs() < 1e-12);
}
