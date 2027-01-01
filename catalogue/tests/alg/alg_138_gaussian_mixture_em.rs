use super::*;

fn dataset() -> Vec<Vec<f64>> {
    let mut data = Vec::new();
    for i in 0..40 {
        let a = (i % 8) as f64 * 0.06 - 0.21;
        let b = (i / 8) as f64 * 0.06 - 0.15;
        data.push(vec![a, b]);
        data.push(vec![5.0 + a, 5.0 + b]);
    }
    data
}

#[test]
fn em_recovers_two_cluster_centers_and_labels() {
    let data = dataset();
    let gmm = GaussianMixture::fit(&data, 2, 100, 7);
    assert_eq!(gmm.n_components(), 2);
    assert!((gmm.weights.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    let mut order: Vec<usize> = vec![0, 1];
    order.sort_by(|&a, &b| gmm.means[a][0].partial_cmp(&gmm.means[b][0]).unwrap());
    let left = &gmm.means[order[0]];
    let right = &gmm.means[order[1]];
    assert!((left[0] - 0.0).abs() < 0.4 && (left[1] - 0.0).abs() < 0.4, "left {:?}", left);
    assert!((right[0] - 5.0).abs() < 0.4 && (right[1] - 5.0).abs() < 0.4, "right {:?}", right);
    assert!((gmm.weights[0] - gmm.weights[1]).abs() < 0.12);
    let mut correct = 0;
    for (i, row) in data.iter().enumerate() {
        let expected = if i % 2 == 0 { order[0] } else { order[1] };
        if gmm.predict(row) == expected { correct += 1; }
    }
    assert!(correct >= 76, "correct {correct}/80");
}

#[test]
fn responsibilities_and_likelihood_are_valid_and_deterministic() {
    let data = dataset();
    let a = GaussianMixture::fit(&data, 2, 30, 3);
    let b = GaussianMixture::fit(&data, 2, 30, 3);
    assert_eq!(a.weights, b.weights);
    assert_eq!(a.means, b.means);
    let r = a.responsibilities(&[0.0, 0.0]);
    assert_eq!(r.len(), 2);
    assert!((r.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let ll = a.log_likelihood(&data);
    assert!(ll.is_finite());
    let single = GaussianMixture::fit(&data, 1, 20, 1);
    assert!(a.log_likelihood(&data) >= single.log_likelihood(&data) - 1e-6);
}

#[test]
fn single_component_matches_sample_moments() {
    let data = vec![vec![1.0], vec![2.0], vec![3.0], vec![4.0]];
    let gmm = GaussianMixture::fit(&data, 1, 50, 1);
    assert!((gmm.means[0][0] - 2.5).abs() < 1e-6);
    assert!((gmm.variances[0][0] - 1.25).abs() < 1e-5);
    assert_eq!(gmm.weights, vec![1.0]);
    assert_eq!(gmm.predict(&[100.0]), 0);
}
