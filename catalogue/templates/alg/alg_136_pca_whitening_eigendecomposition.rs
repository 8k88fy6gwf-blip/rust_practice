//! Starter for PCA and whitening.

#[derive(Debug, Clone)]
pub struct Pca { pub mean: Vec<f64>, pub components: Vec<Vec<f64>>, pub explained_variance: Vec<f64> }
impl Pca {
    pub fn fit(x: &[Vec<f64>], n_components: usize) -> Self { todo!() }
    pub fn transform(&self, row: &[f64]) -> Vec<f64> { todo!() }
    pub fn whitened_transform(&self, row: &[f64]) -> Vec<f64> { todo!() }
    pub fn inverse_transform(&self, z: &[f64]) -> Vec<f64> { todo!() }
    pub fn explained_variance_ratio(&self, total_variance: f64) -> Vec<f64> { todo!() }
}
