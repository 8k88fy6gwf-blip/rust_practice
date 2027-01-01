//! Starter for spectral clustering and Laplacian eigenmaps.

pub fn rbf_affinity(points: &[Vec<f64>], gamma: f64) -> Vec<Vec<f64>> { todo!() }
pub fn knn_affinity(points: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> { todo!() }
pub fn normalized_laplacian(w: &[Vec<f64>]) -> Vec<Vec<f64>> { todo!() }
pub fn spectral_embedding(affinity: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> { todo!() }
pub fn kmeans(data: &[Vec<f64>], k: usize, seed: u64, iters: usize) -> Vec<usize> { todo!() }
pub fn spectral_clustering(points: &[Vec<f64>], k: usize, gamma: f64, seed: u64) -> Vec<usize> { todo!() }
