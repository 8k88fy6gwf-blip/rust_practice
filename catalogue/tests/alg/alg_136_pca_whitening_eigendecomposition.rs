use super::*;

#[test]
fn pca_finds_principal_direction_and_explains_variance() {
    let data: Vec<Vec<f64>> = (0..50).map(|i| {
        let t = i as f64 / 49.0 * 4.0 - 2.0;
        vec![t, 2.0 * t + 0.01 * ((i % 3) as f64)]
    }).collect();
    let pca = Pca::fit(&data, 1);
    assert_eq!(pca.components.len(), 1);
    let c = &pca.components[0];
    let expected = 1.0 / 5f64.sqrt();
    assert!((c[0].abs() - expected).abs() < 0.02, "component {:?}", c);
    assert!(c[0] * c[1] > 0.0);
    assert!(pca.explained_variance[0] > 0.5);
    let ratio = pca.explained_variance_ratio(pca.explained_variance[0] + 0.01);
    assert!(ratio[0] > 0.95);
}

#[test]
fn transform_and_inverse_reconstruct_with_full_components() {
    let data = vec![vec![1.0, 2.0], vec![2.0, 4.1], vec![3.0, 5.9], vec![4.0, 8.2]];
    let pca = Pca::fit(&data, 2);
    let norms: Vec<f64> = pca.components.iter().map(|c| c.iter().map(|v| v * v).sum::<f64>().sqrt()).collect();
    assert!(norms.iter().all(|&n| (n - 1.0).abs() < 1e-9));
    for row in &data {
        let z = pca.transform(row);
        let rec = pca.inverse_transform(&z);
        for j in 0..2 { assert!((rec[j] - row[j]).abs() < 1e-8); }
    }
    let mean_row = pca.mean.clone();
    let z = pca.transform(&mean_row);
    assert!(z.iter().all(|v| v.abs() < 1e-12));
}

#[test]
fn whitening_standardizes_component_variance() {
    let data: Vec<Vec<f64>> = (0..100).map(|i| {
        let x = i as f64 / 99.0 - 0.5;
        vec![x, 0.5 * x + if i % 2 == 0 { 0.01 } else { -0.01 }]
    }).collect();
    let pca = Pca::fit(&data, 2);
    let whitened: Vec<Vec<f64>> = data.iter().map(|r| pca.whitened_transform(r)).collect();
    for k in 0..2 {
        let mean: f64 = whitened.iter().map(|r| r[k]).sum::<f64>() / whitened.len() as f64;
        let var: f64 = whitened.iter().map(|r| (r[k] - mean).powi(2)).sum::<f64>() / (whitened.len() - 1) as f64;
        assert!((var - 1.0).abs() < 0.02, "component {k} variance {var}");
    }
    assert_eq!(Pca::fit(&data, 10).components.len(), 2);
}
